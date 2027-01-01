"""Given native fixture results, prove the ctypes API preserves core bits and faults."""

import ast
import ctypes as ct
import inspect
import os
import re
import struct
import subprocess
import sys
from itertools import chain
from pathlib import Path

import pyrmathfluidfittings as ff
import pytest
from pyrmathfluidfittings import _errors, _native

ROOT = Path(__file__).resolve().parents[2]
NAMES = re.findall(r'\d+, c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text())
ROWS = [
    line.split("\t")
    for line in Path(os.environ["RICEMATH_FLUID_FITTINGS_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t")
]
LISTED = [
    line.split("\t", 1)[0]
    for line in (ROOT / "docs/withdrawn.txt").read_text(encoding="utf-8").splitlines()
]
WITHDRAWN = {name for name in LISTED if "[" not in name}
WITHDRAWN_METERS = {name.split("[", 1)[0] for name in LISTED if "[" in name}


def is_withdrawn(row: list[str]) -> bool:
    """Tell whether docs/withdrawn.txt names the function of a replay row, for its meter."""
    name = NAMES[int(row[2])]
    if name in WITHDRAWN:
        return True
    if name in WITHDRAWN_METERS and row[4] != "-":
        return struct.unpack(">d", bytes.fromhex(row[4].split(",")[0]))[0] in (3.0, 4.0, 5.0)
    return False


CASES = [row for row in ROWS if hasattr(ff, NAMES[int(row[2])]) and not is_withdrawn(row)]


@pytest.mark.parametrize("row", CASES)
def test_core_bits_and_faults(row: list[str]) -> None:
    """Given Rust hex bits, when called through ctypes, then results and faults match."""
    _, kind, number, _, args, result, status, field = row
    name = NAMES[int(number)] + ("_f32" if kind == "f32" else "")
    values = (
        [] if args == "-" else [struct.unpack(">d", bytes.fromhex(v))[0] for v in args.split(",")]
    )
    function = getattr(ff, name)
    if int(status):
        with pytest.raises(ff.FluidFittingsError) as caught:
            function(*values)
        fault = caught.value
        assert (fault.status, fault.name, fault.position) == (
            int(status),
            "" if field == "-" else field,
            (int(status) >> 8) - 1 if int(status) >= 256 else None,
        )
        native = getattr(_native.LIB, "rm_fluidfittings_" + name)
        detail, out = _native.Detail(), native.argtypes[-2]._type_()
        raw = [
            int(v) if t is ct.c_int32 else v for v, t in zip(values, native.argtypes, strict=False)
        ]
        assert native(*raw, ct.byref(out), ct.byref(detail)) == fault.status
        assert fault.reason == detail.reason.decode()
        assert isinstance(fault, ff.InvalidInputError if fault.kind == 1 else ff.NoValueError)
    else:
        # Bits are from one run of the Rust core, including f32 widened to f64.
        expected = struct.unpack(">d", bytes.fromhex(result))[0]
        fmt = "<f" if kind == "f32" else "<d"
        assert struct.pack(fmt, function(*values)) == struct.pack(fmt, expected)


def test_surface_and_version() -> None:
    """Given the package, then every public name and signature has a matching stub."""
    tree = ast.parse((ROOT / "python/pyrmathfluidfittings/__init__.pyi").read_text())
    exports = [
        ast.literal_eval(node.value)
        for node in tree.body
        if (
            isinstance(node, ast.Assign)
            and any(
                isinstance(target, ast.Name) and target.id == "__all__" for target in node.targets
            )
        )
        or (
            isinstance(node, ast.AugAssign)
            and isinstance(node.op, ast.Add)
            and isinstance(node.target, ast.Name)
            and node.target.id == "__all__"
        )
    ]
    assert set(chain.from_iterable(exports)) == set(ff.__all__)
    definitions = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    names = {node.name for node in tree.body if isinstance(node, ast.ClassDef)} | definitions.keys()
    names |= {
        node.target.id
        for node in tree.body
        if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
    }
    names |= {
        alias.asname or alias.name
        for node in tree.body
        if isinstance(node, ast.ImportFrom) and node.level == 1 and node.module == "_forms"
        for alias in node.names
    }
    assert set(ff.__all__) <= names
    for name, node in definitions.items():
        expected = [a.arg for a in node.args.args]
        function = getattr(ff, name)
        assert list(inspect.signature(function).parameters) == expected
        assert function.__name__ == function.__qualname__ == name
        assert (
            function.__doc__ == f"Call {name}({', '.join(expected)}); SI units, angles in degrees."
        )
        assert function.__signature__ == inspect.signature(function)
        assert function.__annotations__ == {**dict.fromkeys(expected, float), "return": float}
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    assert version is not None
    assert ff.__version__ == version[1]
    assert len(definitions) == 76
    for name, node in definitions.items():
        kind = "f32" if name.endswith("_f32") else "f64"
        base = name.removesuffix("_f32")
        if base in WITHDRAWN:
            continue
        valid = [r for r in CASES if r[1] == kind and NAMES[int(r[2])] == base]
        assert sum(r[6] == "0" for r in valid) >= (2 if node.args.args else 1)


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when importing, then the loader names both search places."""
    missing = str(tmp_path / "missing.so")
    run = subprocess.run(
        [sys.executable, "-c", "import pyrmathfluidfittings"],
        env=os.environ | {"RICEMATH_FLUID_FITTINGS_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
    assert missing in run.stderr
    assert str(ROOT / "target/release") in run.stderr


def test_native_prototypes() -> None:
    """Given the loaded library, then each export has its declared C ABI types."""
    for name, result, args in _native.PROTOTYPES:
        function = getattr(_native.LIB, name)
        assert function.restype is result
        assert function.argtypes == args


@pytest.mark.parametrize("kind", range(1, 7))
def test_error_kinds_and_optional_numbers(kind: int) -> None:
    """Given marked detail fields, when checked, then only those numbers are copied."""
    detail = _native.Detail(set=5, expected=12, found=99, index=3)
    detail.field, detail.reason = b"d", b"test reason"
    status = kind + 512
    with pytest.raises(ff.FluidFittingsError) as caught:
        _errors.check(status, detail)
    error = caught.value
    assert (error.status, error.kind, error.position) == (status, kind, 1)
    assert (error.name, error.reason, error.expected, error.index) == ("d", "test reason", 12, 3)
    assert not hasattr(error, "found")
    assert not hasattr(error, "found_value")
    assert error.kind_name == _native.LIB.rm_fluidfittings_error_kind_name(status).decode()
    if kind == 1:
        assert isinstance(error, ValueError)
    if kind in {2, 3}:
        assert isinstance(error, ArithmeticError)
