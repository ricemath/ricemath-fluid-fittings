"""Given the Rust core results, prove the part 2 functions return its bits and its faults."""

import ctypes as ct
import os
import re
import struct
from itertools import chain
from pathlib import Path

import pyrmathfluidfittings as ff
import pytest
from pyrmathfluidfittings import _native

ROOT = Path(__file__).resolve().parents[2]
NAMES = re.findall(r'\d+, c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text())
MODULES = {
    "expansion": ["expansion_sudden"],
    "nozzle": [
        "isa_1932_nozzle_coefficient",
        "long_radius_nozzle_coefficient",
        "venturi_nozzle_coefficient",
        "nozzle_expansibility",
    ],
    "orifice": [
        "orifice_coefficient",
        "orifice_expansibility",
        "orifice_pressure_loss",
        "orifice_loss_coefficient",
        "orifice_quarter_circle_coefficient",
        "orifice_coefficient_from_loss",
    ],
    "flow": ["mass_flow", "differential_pressure"],
    "valve": ["cv_to_kv", "kv_to_cv", "k_to_kv", "kv_to_k", "k_to_cv", "cv_to_k"],
}
FUNCTIONS = list(chain.from_iterable(MODULES.values()))
# Each row is one run of the Rust core: hex f64 bits, f32 results widened to f64.
ROWS = [
    line.split("\t")
    for line in Path(os.environ["RICEMATH_FLUID_FITTINGS_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t")
]


WITHDRAWN = {
    line.split("\t", 1)[0]
    for line in (ROOT / "docs/withdrawn.txt").read_text().splitlines()
    if "[" not in line
}
FUNCTIONS = [name for name in FUNCTIONS if name not in WITHDRAWN]


def rows(name: str, kind: str, *, fault: bool) -> list[list[str]]:
    """Return the result rows of one function, kind and outcome."""
    chosen = [
        r for r in ROWS if NAMES[int(r[2])] == name and r[1] == kind and (r[6] != "0") == fault
    ]
    if name in ("mass_flow", "differential_pressure"):
        chosen = [r for r in chosen if values(r[4])[0] not in (3.0, 4.0, 5.0)]
    return chosen


def values(text: str) -> list[float]:
    """Decode the comma separated hex arguments of a row."""
    return [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]


@pytest.mark.parametrize("kind", ["f64", "f32"])
@pytest.mark.parametrize("name", FUNCTIONS)
def test_valid_inputs_return_core_bits(name: str, kind: str) -> None:
    """Given two valid inputs, when called, then the result has the bits of the Rust core."""
    valid = rows(name, kind, fault=False)
    assert len(valid) >= 2
    fmt = "<f" if kind == "f32" else "<d"
    function = getattr(ff, name + ("_f32" if kind == "f32" else ""))
    for row in valid[:2]:
        expected = struct.unpack(">d", bytes.fromhex(row[5]))[0]
        assert struct.pack(fmt, function(*values(row[4]))) == struct.pack(fmt, expected)


@pytest.mark.parametrize("module", MODULES)
def test_error_case_per_module(module: str) -> None:
    """Given an invalid input, when called, then the error holds the C status, name and reason."""
    fault_rows = [
        (n, r) for n in MODULES[module] if n not in WITHDRAWN for r in rows(n, "f64", fault=True)
    ]
    if not fault_rows:
        pytest.skip(f"every function of {module} with a fault row is withdrawn")
    name, row = fault_rows[0]
    status = int(row[6])
    with pytest.raises(ff.FluidFittingsError) as caught:
        getattr(ff, name)(*values(row[4]))
    error = caught.value
    assert isinstance(error, ff.InvalidInputError if status & 255 == 1 else ff.FluidFittingsError)
    assert error.status == status
    assert error.name == ("" if row[7] == "-" else row[7])
    assert error.position == ((status >> 8) - 1 if status >= 256 else None)
    native = getattr(_native.LIB, "rm_fluidfittings_" + name)
    detail, out = _native.Detail(), ct.c_double()
    pairs = zip(values(row[4]), native.argtypes, strict=False)
    raw = [int(v) if t is ct.c_int32 else v for v, t in pairs]
    assert native(*raw, ct.byref(out), ct.byref(detail)) == status
    assert error.reason == detail.reason.decode()
