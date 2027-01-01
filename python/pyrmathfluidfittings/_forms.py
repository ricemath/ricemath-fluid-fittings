"""The ratio form and the integer form of the scalar functions, built from a generated table.

`name_ratio` takes `int`, `fractions.Fraction` or `float` arguments (a pair `(num, den)` is also
taken as a ratio, so a denominator of 0 reaches the library). `name_i64` takes `int` only.
"""

import ctypes as ct
import importlib
from collections.abc import Callable, Sequence
from fractions import Fraction

from ._forms_table import INTEGER, RATIO

SELECTORS = {"meter", "taps"}
EXACT_LIMIT = 1 << 53
INT64 = 1 << 63


class Ratio(ct.Structure):
    """The C struct `rm_ratio`: num / den of two 64-bit integers."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _is_f32(value: object) -> bool:
    """Tell a numpy.float32 without an import of numpy."""
    kind = type(value)
    return kind.__module__ == "numpy" and kind.__name__ == "float32"


def _refuse_bool(values: list[object]) -> None:
    """Refuse a bool: it is not a number here."""
    if any(isinstance(v, bool) for v in values):
        msg = "a bool is not a number argument"
        raise TypeError(msg)


def _pair(value: object) -> tuple[int, int]:
    """Return num and den of an int, a Fraction or a pair; an out of range part is an error."""
    if isinstance(value, tuple):
        num, den = value
    elif isinstance(value, Fraction):
        num, den = value.numerator, value.denominator
    elif isinstance(value, int):
        num, den = value, 1
    else:
        msg = f"not a ratio: {value!r}"
        raise TypeError(msg)
    if not (-INT64 <= num < INT64 and -INT64 <= den < INT64):
        msg = f"{value!r} does not fit in 64 bits"
        raise ValueError(msg)
    return num, den


def _exact_float(value: int) -> float:
    """Return an int as a float; an int that a float cannot hold is an error."""
    if abs(value) > EXACT_LIMIT:
        msg = f"{value} is above 2**53 and a float cannot hold it"
        raise ValueError(msg)
    return float(value)


def _run(native: Callable[..., int], converted: Sequence[object]) -> float:
    """Call a native function with an output and a detail and check the status."""
    pyo3 = vars(importlib.import_module(".", __package__))["_pyo3"]
    native_types = importlib.import_module("._native", __package__)
    out, detail = ct.c_double(), native_types.Detail()
    status = native(*converted, ct.byref(out), ct.byref(detail))
    if pyo3 is not None:
        if status:
            pyo3.raise_status(status, detail.field.decode(), detail.reason.decode())
    else:
        importlib.import_module("._errors", __package__).check(status, detail)
    return out.value


def _bind(
    name: str, suffix: str, names: list[str], kind: type[ct.Structure] | type
) -> Callable[..., int]:
    """Set the prototype of a native function and return it."""
    native_types = importlib.import_module("._native", __package__)
    native = getattr(native_types.LIB, f"rm_fluidfittings_{name}_{suffix}")
    native.restype = ct.c_int32
    types = [ct.c_int32 if n in SELECTORS else kind for n in names]
    native.argtypes = [*types, ct.POINTER(ct.c_double), ct.POINTER(native_types.Detail)]
    return native


def _ratio(name: str, arguments: str) -> Callable[..., float]:
    """Build `name_ratio`."""
    names = arguments.split()

    def function(*args: object) -> float:
        public = vars(importlib.import_module(".", __package__))
        plain, single = public[name], public[name + "_f32"]
        if len(args) != len(names):
            msg = f"{name}_ratio takes {len(names)} arguments, {len(args)} given"
            raise TypeError(msg)
        _refuse_bool(list(args))
        reals = [a for a, n in zip(args, names, strict=True) if n not in SELECTORS]
        if reals and all(_is_f32(a) for a in reals):
            return single(*args)
        if any(isinstance(a, float) for a in reals):
            return plain(
                *[
                    a if n in SELECTORS else _exact_float_or_float(a)
                    for a, n in zip(args, names, strict=True)
                ]
            )
        converted: list[int | Ratio] = [
            _selector(a) if n in SELECTORS else Ratio(*_pair(a))
            for a, n in zip(args, names, strict=True)
        ]
        return _run(_bind(name, "ratio", names, Ratio), converted)

    return _named(function, f"{name}_ratio", names, "int | Fraction | float")


def _selector(value: object) -> int:
    """Return a selector argument as an int."""
    return int(value) if isinstance(value, (int, float, Fraction)) else 0


def _exact_float_or_float(value: object) -> float:
    """Return a float argument as it is and an int argument checked."""
    if isinstance(value, float):
        return value
    if isinstance(value, Fraction):
        return float(value)
    return _exact_float(_pair(value)[0]) if isinstance(value, int) else float(value)  # type: ignore[arg-type]


def _integer(name: str, arguments: str) -> Callable[..., float]:
    """Build `name_i64`."""
    names = arguments.split()

    def function(*args: int) -> float:
        if len(args) != len(names):
            msg = f"{name}_i64 takes {len(names)} arguments, {len(args)} given"
            raise TypeError(msg)
        _refuse_bool(list(args))
        if not all(isinstance(a, int) for a in args):
            msg = f"{name}_i64 takes int arguments only"
            raise TypeError(msg)
        if any(not -INT64 <= a < INT64 for a in args):
            msg = "an argument does not fit in 64 bits"
            raise ValueError(msg)
        return _run(_bind(name, "i64", names, ct.c_int64), list(args))

    return _named(function, f"{name}_i64", names, "int")


def _named(
    function: Callable[..., float], name: str, names: list[str], kind: str
) -> Callable[..., float]:
    """Give a generated function its name and a documentation line."""
    function.__name__ = name
    function.__doc__ = f"Call {name}({', '.join(names)}); the argument type is {kind}."
    return function


EXPORTS_FORMS = {
    **{f"{n}_ratio": _ratio(n, a) for n, a in RATIO.items()},
    **{f"{n}_i64": _integer(n, a) for n, a in INTEGER.items()},
}
globals().update(EXPORTS_FORMS)
