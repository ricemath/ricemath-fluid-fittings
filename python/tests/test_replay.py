"""Replay every native fixture result through the public Python package."""

import os
import re
import struct
import sys
from collections.abc import Callable
from dataclasses import dataclass, replace
from pathlib import Path

import pyrmathfluidfittings as ff
import pytest

# ABI order from wasm/src/lib.rs; selector positions are zero based.
FUNCTIONS: dict[str, tuple[Callable[..., float], tuple[int, ...]]] = {
    "cv_to_kv": (ff.cv_to_kv, ()),
    "kv_to_cv": (ff.kv_to_cv, ()),
    "k_to_kv": (ff.k_to_kv, ()),
    "kv_to_k": (ff.kv_to_k, ()),
    "k_to_cv": (ff.k_to_cv, ()),
    "cv_to_k": (ff.cv_to_k, ()),
    "change_k_basis": (ff.change_k_basis, ()),
    "pressure_drop": (ff.pressure_drop, ()),
    "k_from_pressure_drop": (ff.k_from_pressure_drop, ()),
    "expansion_sudden": (ff.expansion_sudden, ()),
    "entrance_sharp": (ff.entrance_sharp, ()),
    "exit_normal": (ff.exit_normal, ()),
    "entrance_rounded": (ff.entrance_rounded, ()),
    "entrance_angled": (ff.entrance_angled, ()),
    "entrance_beveled": (ff.entrance_beveled, ()),
    "entrance_distance": (ff.entrance_distance, ()),
    "contraction_sudden": (ff.contraction_sudden, ()),
    "contraction_rounded": (ff.contraction_rounded, ()),
    "contraction_conical": (ff.contraction_conical, ()),
    "diffuser_conical": (ff.diffuser_conical, ()),
    "bend_rounded": (ff.bend_rounded, ()),
    "bend_miter": (ff.bend_miter, ()),
    "orifice_expansibility": (ff.orifice_expansibility, ()),
    "orifice_pressure_loss": (ff.orifice_pressure_loss, ()),
    "orifice_loss_coefficient": (ff.orifice_loss_coefficient, ()),
    "isa_1932_nozzle_coefficient": (ff.isa_1932_nozzle_coefficient, ()),
    "long_radius_nozzle_coefficient": (ff.long_radius_nozzle_coefficient, ()),
    "venturi_nozzle_coefficient": (ff.venturi_nozzle_coefficient, ()),
    "nozzle_expansibility": (ff.nozzle_expansibility, ()),
    "orifice_coefficient": (ff.orifice_coefficient, (3,)),
    "mass_flow": (ff.mass_flow, (0,)),
    "differential_pressure": (ff.differential_pressure, (0,)),
    "contraction_beveled": (ff.contraction_beveled, ()),
    "diffuser_curved": (ff.diffuser_curved, ()),
    "diffuser_pipe_reducer": (ff.diffuser_pipe_reducer, ()),
    "entrance_beveled_orifice": (ff.entrance_beveled_orifice, ()),
    "orifice_quarter_circle_coefficient": (ff.orifice_quarter_circle_coefficient, ()),
    "orifice_coefficient_from_loss": (ff.orifice_coefficient_from_loss, ()),
}
FUNCTION_NAMES = tuple(FUNCTIONS)
RESULTS_ENV = "RICEMATH_FLUID_FITTINGS_RESULTS"
WITHDRAWN_FILE = Path(__file__).resolve().parents[2] / "docs/withdrawn.txt"
WITHDRAWN_METERS = (3.0, 4.0, 5.0)


def withdrawn_names() -> tuple[set[str], set[str]]:
    """Return the withdrawn function names and the names withdrawn for some meters only."""
    whole: set[str] = set()
    by_meter: set[str] = set()
    for line in WITHDRAWN_FILE.read_text(encoding="utf-8").splitlines():
        name = line.split("\t", 1)[0].strip()
        if "[" in name:
            by_meter.add(name.split("[", 1)[0])
        elif name:
            whole.add(name)
    return whole, by_meter


def is_withdrawn(row: "ReplayRow") -> bool:
    """Tell whether docs/withdrawn.txt names the function of this row, for its meter."""
    whole, by_meter = withdrawn_names()
    if row.name in whole:
        return True
    return row.name in by_meter and bool(row.arguments) and row.arguments[0] in WITHDRAWN_METERS


@dataclass(frozen=True)
class ReplayRow:
    """One native call, with f32 outputs already widened to f64 by Rust."""

    precision: str
    name: str
    case: str
    arguments: tuple[float, ...]
    results: str
    status: int
    detail: str


def decode_line(line: str) -> ReplayRow:
    """Decode an R line without rounding its f64 argument bit patterns."""
    fields = line.split("\t")
    assert len(fields) == 8, f"Malformed replay line: {line!r}"
    assert fields[0] == "R", f"Malformed replay line: {line!r}"
    _, precision, number, case, arguments, results, status, detail = fields
    assert precision in {"f64", "f32"}, f"Unknown precision: {precision}"
    index = int(number)
    assert 0 <= index < len(FUNCTION_NAMES), f"Unmapped function number: {number}"
    values = (
        ()
        if arguments == "-"
        else tuple(struct.unpack(">d", bytes.fromhex(bits))[0] for bits in arguments.split(","))
    )
    return ReplayRow(precision, FUNCTION_NAMES[index], case, values, results, int(status), detail)


def read_rows() -> tuple[list[ReplayRow], int]:
    """Load the required native replay file and its declared END count."""
    path = os.environ.get(RESULTS_ENV)
    assert path, f"{RESULTS_ENV} must name the Rust fixture_results.tsv file"
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    assert lines, "Empty replay file: missing END <count>"
    end = re.fullmatch(r"END (\d+)", lines[-1])
    assert end is not None, f"Missing END <count>: {lines[-1]!r}"
    return [decode_line(line) for line in lines[:-1]], int(end[1])


def compare_call(row: ReplayRow) -> str | None:
    """Call one public function; return a diagnostic only when its outcome differs."""
    function, integer_positions = FUNCTIONS[row.name]
    if row.precision == "f32":
        function = getattr(ff, row.name + "_f32")
    arguments = [
        int(value) if position in integer_positions else value
        for position, value in enumerate(row.arguments)
    ]
    try:
        result = function(*arguments)
        values = result if isinstance(result, (tuple, list)) else (result,)
        actual = (0, ",".join(struct.pack(">d", value).hex() for value in values), "-")
    except ff.FluidFittingsError as error:
        actual = (error.status, "-", error.name or "-")
    expected = (row.status, row.results, row.detail)
    if actual != expected:
        return f"{row.case} {row.precision} {row.name}: Rust {expected!r}; Python {actual!r}"
    return None


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when replayed, then every status, result bit and field matches."""
    rows, _ = read_rows()
    differences = 0
    first_ten = []
    for row in rows:
        if is_withdrawn(row):
            continue
        difference = compare_call(row)
        if difference is not None:
            differences += 1
            if len(first_ten) < 10:
                first_ten.append(difference)
    assert differences == 0, f"{differences} replay differences:\n" + "\n".join(first_ten)


def test_every_function_covered() -> None:
    """Given the file, when counted, then all ABI functions and both precisions are covered."""
    rows, declared = read_rows()
    assert len(rows) == declared, f"Read {len(rows)} R lines, but END declares {declared}"
    assert declared > 0, "Replay file has no R lines"
    source = Path(__file__).resolve().parents[2] / "wasm/src/lib.rs"
    native_names = re.findall(r"(\d+), c\"(\w+)\"", source.read_text(encoding="utf-8"))
    assert native_names, "Native function table is missing"
    assert [(int(number), name) for number, name in native_names] == list(enumerate(FUNCTIONS))
    whole, _ = withdrawn_names()
    assert {(row.precision, row.name) for row in rows if not is_withdrawn(row)} == {
        (precision, name) for precision in ("f64", "f32") for name in FUNCTIONS if name not in whole
    }


def test_missing_results_fails(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when loading rows, then failure names the variable."""
    monkeypatch.delenv(RESULTS_ENV, raising=False)
    with pytest.raises(AssertionError, match=RESULTS_ENV):
        read_rows()


@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_comparison_detects_differences(precision: str) -> None:
    """Given changed native expectations, when compared, then bits, status and field fail."""
    rows, _ = read_rows()
    kept = [row for row in rows if not is_withdrawn(row)]
    success = next(row for row in kept if row.precision == precision and row.status == 0)
    fault = next(row for row in kept if row.precision == precision and row.detail != "-")
    assert compare_call(success) is None
    assert compare_call(fault) is None
    # Mutate generated expectations rather than adding handwritten fixture values.
    altered_bits = f"{int(success.results, 16) ^ 1:016x}"
    assert compare_call(replace(success, results=altered_bits)) is not None
    assert compare_call(replace(fault, status=fault.status + 1)) is not None
    assert compare_call(replace(fault, detail=fault.detail + "_changed")) is not None


def test_replay_layer() -> None:
    """Given PYRMATHFLUIDFITTINGS_LAYER, when imported, then the replay runs through that layer."""
    layer = os.environ.get("PYRMATHFLUIDFITTINGS_LAYER", "ctypes")
    assert layer in {"ctypes", "pyo3"}, f"Unknown layer: {layer}"
    if layer == "pyo3":
        native = sys.modules["pyrmathfluidfittings._native_pyo3"]
        assert Path(native.__file__).suffix in {".so", ".pyd"}, native.__file__
        assert ff.expansion_sudden.__module__ == "pyrmathfluidfittings._native_pyo3"
        assert ff.expansion_sudden_f32.__module__ == "pyrmathfluidfittings._native_pyo3"
    else:
        assert ff.expansion_sudden.__module__ == "pyrmathfluidfittings._functions"
