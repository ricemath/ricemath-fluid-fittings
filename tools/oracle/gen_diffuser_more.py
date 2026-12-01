"""Generate independent diffuser O/X data and numpy mirror bounds (version 1)."""

from __future__ import annotations

import argparse
import platform
from importlib import import_module
from pathlib import Path
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable
    from typing import Any

mp = import_module("mpmath")

# The oracle and mirror share arithmetic across dynamically loaded mpmath and numpy.
type Number = Any

try:
    fluids = import_module("fluids")
except ImportError:
    fluids = None


def formula(name: str, a: list[Number], cast: Callable[[str | int], Number],
            root: Callable[[Number], Number]) -> Number:
    """Evaluate the stated formula with decimal constants in the selected arithmetic."""
    d1, d2, length, fd1, fd2 = a
    b = d1 / d2
    if name == "diffuser_curved":
        t = length / d1
        t2 = t * t
        phi = (cast("1.01") - cast("0.624") * t + cast("0.30") * t2
               - cast("0.074") * t2 * t + cast("0.0070") * t2 * t2)
        om2 = ((d2 - d1) / d2) * (b + cast(1))
        return phi * (cast("1.43") - cast("1.3") * b * b) * om2 * om2
    z = (d2 - d1) / (cast("1.2") * length)
    b2 = b * b
    return (cast("0.20") * fd1 * length / d1
            + fd1 * cast("1.2") * length * root(cast(1) + z * z) / (cast(8) * d2)
            + cast("0.20") * fd2 * (length / d2) * b2 * b2)


def cases() -> list[tuple[str, tuple[float, ...], str]]:
    """Return 24 curved rows, 12 reducer rows and eight named input errors."""
    curved, reducer = "diffuser_curved", "diffuser_pipe_reducer"
    rows = [(curved, (b, 1, b * t, 0, 0), "-")
            for b in (0.3, 0.6, 0.9, 1 - 2**-20) for t in (0, 0.25, 0.5, 1, 1.5, 2)]
    rows += [(reducer, (b, 1, length, fd1, fd2), "-")
             for b in (0.3, 0.6, 0.9) for length, fd1, fd2 in
             ((0.1, 0.01, 0.02), (1, 0.02, 0.01), (2, 0, 0.03), (0.5, 0.03, 0))]
    rows += [(curved, a, error) for a, error in
             (((0, 1, 0, 0, 0), "d1"), ((0.5, 0, 0, 0, 0), "d2"),
              ((2, 1, 0, 0, 0), "d1"), ((0.5, 1, -1, 0, 0), "l"))]
    rows += [(reducer, a, error) for a, error in
             (((1, 1, 1, 0, 0), "d1"), ((0.5, 1, 0, 0, 0), "l"),
              ((0.5, 1, 1, -1, 0), "fd1"), ((0.5, 1, 1, 0, -1), "fd2"))]
    return rows


def generate(date: str, dtype: type[np.float64 | np.float32]) -> None:
    """Round inputs to the target type before computing the high precision oracle."""
    header = (f"# gen_diffuser_more.py version 1; date {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; "
              f"fluids {fluids.__version__ if fluids else 'unavailable (X not run)'}\n"
              "# O: mpmath 60 digits; k: least power of 2 >= 4x mirror error, >= 16; "
              "bound: |y-o| <= k eps |o|; X: |x-o| <= 1e-9 |o|; - means unavailable\n"
              "# function\ta1\ta2\ta3\ta4\ta5\terror\to\tk\tx\n")
    lines = []
    for name, args, error in cases():
        a = [dtype(v) for v in args]
        oracle, k, x = "-", 16, "-"
        if error == "-":
            o = formula(name, [mp.mpf(float(v)) for v in a], mp.mpf, mp.sqrt)
            y = formula(name, a, dtype, np.sqrt)
            units = abs(mp.mpf(float(y)) - o) / (mp.mpf(float(np.finfo(dtype).eps)) * abs(o))
            while k < 4 * units:
                k *= 2
            oracle = mp.nstr(o, 65)
            if fluids:
                fn = getattr(fluids, name)
                ref = fn(*[float(v) for v in a[:3 if name == "diffuser_curved" else 5]])
                if abs(mp.mpf(ref) - o) <= mp.mpf("1e-9") * abs(o):
                    x = repr(ref)
        lines.append("\t".join([name, *[repr(float(v)) for v in a], error, oracle, str(k), x]))
    suffix = "_f32" if dtype == np.float32 else ""
    path = Path(__file__).resolve().parents[2] / "tests" / "data" / f"diffuser_more{suffix}.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(header + "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    parser.add_argument("--allow-missing-x", action="store_true")
    options = parser.parse_args()
    if fluids is None and not options.allow_missing_x:
        parser.error("fluids is required for route X; --allow-missing-x generates O only")
    with mp.workdps(60):
        for target in (np.float64, np.float32):
            generate(options.date, target)
