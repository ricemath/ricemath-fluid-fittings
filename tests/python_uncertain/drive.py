"""Driver run by tests/python_uncertain.rs: prints one `PASS name` line per checked behaviour."""

import ctypes
import importlib
import math
import struct
import sys
import warnings

root = sys.argv[1]
sys.path.insert(0, root + "/python")
sys.path.insert(0, root + "/tests/python_uncertain")
ff = importlib.import_module("pyrmathfluidfittings")
Dbl = importlib.import_module("double").Dbl
make = importlib.import_module("double").make


def bits(x: float) -> bytes:
    """Return the eight bytes of a double."""
    return struct.pack("<d", x)


def check(name: str, *, ok: bool) -> None:
    """Print one PASS or FAIL line."""
    print(("PASS " if ok else "FAIL ") + name)


plain = ff.pressure_drop(0.5, 1000.0, 2.0)
check("plain_float", ok=type(plain) is float)
try:
    ff.pressure_drop("x", 1.0, 1.0)
    check("plain_bad_arg", ok=False)
except ctypes.ArgumentError:
    check("plain_bad_arg", ok=True)
try:
    ff.pressure_drop(-1.0, 1.0, 1.0)
except ff.InvalidInputError:
    check("plain_invalid_input", ok=True)
check("no_uncertainty_import", ok="pyrmathuncertain" not in sys.modules)

k = make(0.5, 0.05, "k")
r = ff.pressure_drop(k, 1000.0, 2.0)
check("uncertain_nominal_bits", ok=bits(r.nominal) == bits(plain))
check("uncertain_std", ok=math.isclose(r.std_dev, 100.0, rel_tol=1e-12))
rho = make(1000.0, 10.0, "rho")
v = make(2.0, 0.1, "v")
mixed = ff.pressure_drop(k, rho, v)
want = math.sqrt(100.0**2 + 10.0**2 + 100.0**2)
check("independent_variance", ok=math.isclose(mixed.std_dev, want, rel_tol=1e-9))
diff = ff.pressure_drop(k, 1000.0, 2.0) - ff.pressure_drop(k, 1000.0, 2.0)
check("same_object_cancels", ok=abs(diff.std_dev) < 1e-12)
exact = ff.pressure_drop(make(0.5, 0.0, "e"), 1000.0, 2.0)
check("exact_zero_deviation", ok=exact.std_dev == 0.0)


class Bad:
    """A number with a chosen, possibly invalid, deviation."""

    def __init__(self, std_dev: float) -> None:
        """Store a fixed nominal and the given deviation."""
        self.nominal, self.std_dev = 0.5, std_dev


for label, value in (("negative", -1.0), ("inf", math.inf), ("nan", math.nan)):
    try:
        ff.pressure_drop(Bad(value), 1000.0, 2.0)
        check("bad_std_dev_" + label, ok=False)
    except ff.InvalidInputError as exc:
        check("bad_std_dev_" + label, ok="std_dev" in str(exc))

with warnings.catch_warnings(record=True) as caught:
    warnings.simplefilter("always")
    near = ff.pressure_drop(make(0.01, 0.02, "k2"), 1000.0, 2.0)
check("near_limit_warning", ok=any(issubclass(w.category, ff.NearLimitWarning) for w in caught))
check("near_limit_is_user_warning", ok=issubclass(ff.NearLimitWarning, UserWarning))
check("near_limit_complete", ok=isinstance(near, Dbl))

try:
    ff.bend_miter(make(90.0, 1.0, "a"))
    check("single_arg", ok=True)
except (TypeError, ValueError, ArithmeticError, ff.FluidFittingsError) as exc:
    # Report the class, never hide it.
    print("FAIL single_arg", type(exc).__name__, exc)
