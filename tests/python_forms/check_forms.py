"""Call each number form of the Python package once and compare; usage: check_forms.py MODE.

MODE is `coverage`, `forms` or `edges`. The examples come from docs/number-forms.tsv.
"""

import importlib
import re
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import partial
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
ff = importlib.import_module("pyrmathfluidfittings")

HEADER = (ROOT / "capi/include/ricemath_fluidfittings.h").read_text()
README = (ROOT / "python/README.md").read_text()
LINES = (ROOT / "docs/number-forms.tsv").read_text().splitlines()
ROWS = [
    dict(zip(LINES[0].split("\t"), [*line.split("\t"), ""] * 2, strict=False)) for line in LINES[1:]
]


def code(text: str) -> int:
    """Return the C code of `Meter::VenturiNozzle` or `Taps::Corner`."""
    kind, variant = text.split("::")
    macro = f"RM_FLUIDFITTINGS_{kind.upper()}_" + re.sub(r"(?<!^)(?=[A-Z])", "_", variant).upper()
    found = re.search(rf"#define {macro} (\d+)", HEADER)
    assert found is not None, macro
    return int(found.group(1))


def example(row: dict[str, str]) -> list[float | int] | None:
    """Return the scalar example of a row, or None when it is not a scalar call."""
    text = row["example"]
    if "&" in text or text in {"", "()"}:
        return None
    items = [x.strip() for x in text.split(",")]
    return [code(i) if "::" in i else float(i.replace("_f64", "").replace("_", "")) for i in items]


def selectors(row: dict[str, str]) -> set[int]:
    """Return the positions of the selector arguments."""
    return {i for i, x in enumerate(row["example"].split(",")) if "::" in x}


def coverage() -> list[str]:
    """Each form of the list is here, or the page says why not."""
    bad = []
    for row in ROWS:
        name = row["function"]
        wanted = {
            "": row["f64"],
            "_f32": row["f32"],
            "_ratio": row["ratio"],
            "_i64": row["integer"],
        }
        for suffix, state in wanted.items():
            said = name in README and (row["reason"] or name) in README
            if state != "-" and not hasattr(ff, name + suffix) and not said:
                bad.append(f"{name}{suffix}: missing and the page has no reason")
        if "-" in (row["ratio"], row["integer"]) and name not in README:
            bad.append(f"{name}: has no such form and the page does not name it")
    return bad


def same(a: float, b: float) -> bool:
    """Compare two results to 12 digits."""
    return abs(a - b) <= 1e-12 * max(abs(a), abs(b), 1e-300)


def outcome(call: Callable[[], float]) -> float | str:
    # float | str:
    """Return the result or the error class name."""
    try:
        return call()
    except ff.FluidFittingsError as error:
        return type(error).__name__


def integer_note(name: str, args: list[float], skip: set[int]) -> str:
    """Compare the integer form with the plain one; return a finding or an empty text."""
    whole = [a if i in skip else max(1, round(a)) for i, a in enumerate(args)]
    floats = [a if i in skip else float(a) for i, a in enumerate(whole)]
    wanted = outcome(partial(getattr(ff, name), *floats))
    result = outcome(partial(getattr(ff, name + "_i64"), *whole))
    if isinstance(wanted, float) and isinstance(result, float) and same(wanted, result):
        return ""
    return "" if wanted == result else f"{name}_i64: {result} is not {wanted}"


def forms() -> list[str]:
    """One call of each form with the example; compare with the plain function."""
    bad = []
    for row in ROWS:
        args, name = example(row), row["function"]
        if args is None or row["f64"] == "-":
            continue
        skip = selectors(row)
        plain = outcome(partial(getattr(ff, name), *args))
        if isinstance(plain, str):
            continue  # a withdrawn function: no value to compare
        got = {}
        if row["f32"] != "-":
            got["_f32"] = (getattr(ff, name + "_f32")(*args), 1e-5)
        if row["ratio"] != "-":
            exact = [a if i in skip else Fraction(repr(a)) for i, a in enumerate(args)]
            got["_ratio"] = (getattr(ff, name + "_ratio")(*exact), 1e-12)
        if row["integer"] != "-":
            note = integer_note(name, args, skip)
            if note:
                bad.append(note)
        for suffix, (value, tolerance) in got.items():
            if abs(value - plain) > tolerance * max(abs(plain), 1e-300):
                bad.append(f"{name}{suffix}: {value} is not {plain}")
    return bad


def raises(kind: type[BaseException], call: Callable[[], object]) -> bool:
    """Tell whether the call raises the error."""
    try:
        call()
    except kind:
        return True
    return False


BOOLS = (bool(1), 1, 2)


def edges() -> list[str]:
    """2^53 + 1, a denominator of 0, a value above the range of f32, and a bool."""
    big = (1 << 53) + 1
    checks = {
        "i64 2^53+1": raises(ff.InvalidInputError, lambda: ff.change_k_basis_i64(1, big, 2)),
        "float beside 2^53+1": raises(ValueError, lambda: ff.change_k_basis_ratio(1.0, big, 2.0)),
        "exact 2^53+1": ff.change_k_basis_ratio(1, big, 1) > 0.0,
        "denominator 0": raises(
            ff.InvalidInputError, lambda: ff.change_k_basis_ratio(1, (1, 0), 2)
        ),
        "above f32": raises(ff.FluidFittingsError, lambda: ff.change_k_basis_f32(1, 1e39, 2)),
        "bool": raises(TypeError, lambda: ff.change_k_basis_ratio(*BOOLS)),
        "float only": ff.change_k_basis_ratio(1.0, 0.1, 0.2) == ff.change_k_basis(1.0, 0.1, 0.2),
    }
    return [name for name, ok in checks.items() if not ok]


if __name__ == "__main__":
    problems = {"coverage": coverage, "forms": forms, "edges": edges}[sys.argv[1]]()
    print("\n".join(problems))
    sys.exit(1 if problems else 0)
