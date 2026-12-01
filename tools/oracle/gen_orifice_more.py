"""Generate independent orifice O/X data and numpy mirror bounds (version 1)."""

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
fluids = import_module("fluids")

# The oracle and mirror share arithmetic across dynamically loaded mpmath and numpy.
type Number = Any

QUARTER, FROM_LOSS = "orifice_quarter_circle_coefficient", "orifice_coefficient_from_loss"


def formula(name: str, a: list[Number], cast: Callable[[str | int], Number],
            root: Callable[[Number], Number]) -> Number:
    """Evaluate the stated formula with decimal constants in the selected arithmetic."""
    d, d_o, k = a
    b = d_o / d
    if name == QUARTER:
        return (((cast("1.5084") * b - cast("1.16158")) * b + cast("0.3309")) * b
                + cast("0.73823"))
    b2 = b * b
    om4 = (cast(1) - b) * (cast(1) + b) * (cast(1) + b2)
    return root(om4 / (b2 * b2 * (k + cast(2) * root(k))))


def cases() -> list[tuple[str, tuple[float, ...], str]]:
    """Return 17 quarter-circle rows, 20 from-loss rows and six named input errors."""
    rows = [(QUARTER, (1, 0.1 + 0.05 * i, 1), "-") for i in range(17)]
    rows += [(FROM_LOSS, (1, b, k), "-")
             for b in (0.2, 0.5, 0.75, 1 - 2**-20) for k in (1e-3, 0.5, 5, 500, 1e6)]
    rows += [(QUARTER, (1, 0, 1), "d_o"), (QUARTER, (0, 0.5, 1), "d"),
             (QUARTER, (1, 1, 1), "d_o"), (FROM_LOSS, (1, 0.5, 0), "k"),
             (FROM_LOSS, (1, 0.5, -1), "k"), (FROM_LOSS, (1, 1, 1), "d_o")]
    return rows


def generate(date: str, dtype: type[np.float64 | np.float32]) -> None:
    """Round inputs to the target type before computing the high precision oracle."""
    header = (f"# gen_orifice_more.py version 1; date {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; "
              f"fluids {fluids.__version__}\n"
              "# O: mpmath 60 digits; k: least power of 2 >= 4x mirror error, >= 16; "
              "bound: |y-o| <= k eps |o|; X: |x-o| <= 1e-9 |o|; - means unavailable\n"
              "# function\ta1\ta2\ta3\terror\to\tk\tx\n")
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
            d, d_o, loss = (float(v) for v in a)
            if name == QUARTER:
                ref = fluids.C_quarter_circle_orifice_ISO15377(D=d, Do=d_o)
            else:
                ref = fluids.C_eccentric_orifice_ISO_15376_1 if False else (
                    fluids.differential_pressure_meter_C_epsilon  # placeholder never used
                    if False else fluids.orifice_K_to_C(d, d_o, loss)
                    if hasattr(fluids, "orifice_K_to_C") else None)
            if ref is not None and abs(mp.mpf(ref) - o) <= mp.mpf("1e-9") * abs(o):
                x = repr(float(ref))
        lines.append("\t".join([name, *[repr(float(v)) for v in a], error, oracle, str(k), x]))
    suffix = "_f32" if dtype == np.float32 else ""
    path = Path(__file__).resolve().parents[2] / "tests" / "data" / f"orifice_more{suffix}.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(header + "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    with mp.workdps(60):
        for target in (np.float64, np.float32):
            generate(options.date, target)
