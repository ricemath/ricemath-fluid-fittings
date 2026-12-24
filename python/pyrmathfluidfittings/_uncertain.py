"""Uncertain scalar arguments, tried only after the plain call meets a non-number.

Gradients, warnings and unavailable outputs come from the C ``_propagate`` functions; the result
is ``value + sum(g[i] * (x[i] - x[i].nominal))`` built with the operators of the caller's objects.
"""

import ctypes as ct
import math
import warnings
from collections.abc import Callable
from numbers import Real

from ._errors import InvalidInputError, NoValueError, check
from ._native import LIB, Detail

SELECTORS = {"meter", "taps"}
NOTE_NEAR_LIMIT, NOTE_UNAVAILABLE = 1, 2


class NearLimitWarning(UserWarning):
    """An input interval, or a seam near an input, limits the propagated deviation."""


def split(value: object) -> tuple[float, float, bool] | None:
    """Return (nominal, std_dev, uncertain) for a number or an object with both attributes."""
    if isinstance(value, Real) and not isinstance(value, bool):
        return float(value), 0.0, False
    nominal, std_dev = getattr(value, "nominal", None), getattr(value, "std_dev", None)
    if (
        isinstance(nominal, Real)
        and isinstance(std_dev, Real)
        and not isinstance(nominal, bool)
        and not isinstance(std_dev, bool)
    ):
        return float(nominal), float(std_dev), True
    return None


def fail(kind: type, field: str, reason: str) -> Exception:
    """Build a binding error that names the affected input or output."""
    detail = Detail()
    detail.field, detail.reason = field.encode()[:31], reason.encode()[:127]
    return kind(1 if kind is InvalidInputError else 2, detail)


def correlation(items: list[object]) -> "ct.Array[ct.c_double] | None":
    """Build the row-major matrix: 1 for the same object, covariance when the objects supply it."""
    n = len(items)
    matrix = (ct.c_double * (n * n))()
    needed = False
    for i in range(n):
        for j in range(n):
            r = 1.0 if i == j or items[i] is items[j] else 0.0
            if r == 0.0 and callable(getattr(items[i], "correlation", None)):
                try:
                    r = float(items[i].correlation(items[j]))
                except (TypeError, ValueError):
                    r = 0.0
            needed = needed or (i != j and r != 0.0)
            matrix[i * n + j] = r
    return matrix if needed else None


def call(
    name: str, parameters: list[str], values: list[object], plain: Callable[..., float]
) -> object:
    """Propagate uncertain arguments; return None for an argument that is no number."""
    parts = [split(v) for v in values]
    if any(p is None for p in parts) or not any(p[2] for p in parts):  # type: ignore[index]
        return None
    base = name.removesuffix("_f32")
    native = getattr(LIB, "rm_fluidfittings_" + base + "_propagate")
    real = [i for i, p in enumerate(parameters) if p not in SELECTORS]
    n = len(real)
    dbl = ct.POINTER(ct.c_double)
    selector_types = [ct.c_int32 for p in parameters if p in SELECTORS]
    tail = [dbl, dbl, dbl, ct.POINTER(ct.c_int32), dbl, ct.POINTER(Detail)]
    taps_last = parameters[-1] in SELECTORS
    native.restype = ct.c_int32
    native.argtypes = (
        [dbl, dbl, *selector_types, *tail] if taps_last else [*selector_types, dbl, dbl, *tail]
    )
    for i in real:
        nominal, std_dev, _ = parts[i]  # type: ignore[misc]
        if not (std_dev >= 0.0 and math.isfinite(std_dev)):
            raise fail(InvalidInputError, parameters[i], "std_dev is negative, infinite or NaN")
        if not math.isfinite(nominal):
            raise fail(InvalidInputError, parameters[i], "nominal is not finite")
    nominals = [p[0] for p in parts]  # type: ignore[index]
    selectors = [int(nominals[i]) for i, p in enumerate(parameters) if p in SELECTORS]
    xs = (ct.c_double * n)(*[nominals[i] for i in real])
    us = (ct.c_double * n)(*[parts[i][1] for i in real])  # type: ignore[index]
    corr = correlation([values[i] for i in real])
    out, std, note = ct.c_double(), ct.c_double(), ct.c_int32()
    grad, detail = (ct.c_double * n)(), Detail()
    lead = [xs, us, *selectors] if taps_last else [*selectors, xs, us]
    status = native(
        *lead, corr, ct.byref(out), ct.byref(std), ct.byref(note), grad, ct.byref(detail)
    )
    check(status, detail)
    kind, position = note.value & 255, (note.value >> 8) - 1
    if kind == NOTE_UNAVAILABLE:
        raise fail(
            NoValueError, name, "output unavailable: a seam is too close to the nominal point"
        )
    if kind == NOTE_NEAR_LIMIT:
        who = parameters[real[position]] if 0 <= position < n else "an input"
        warnings.warn(f"{name}: input {who} is near a limit", NearLimitWarning, stacklevel=3)
    result = plain(*nominals)  # the plain path gives the exact nominal bits, also for _f32
    for slot, i in enumerate(real):
        if parts[i][2]:  # type: ignore[index]
            result += grad[slot] * (values[i] - parts[i][0])  # type: ignore[index]
    return result
