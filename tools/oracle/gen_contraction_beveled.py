"""Write tests/data/contraction_beveled{,_f32}.tsv (run: <oracle python> -I this --date D).

Route O is mpmath at 60 digits; a numpy float mirror only sets k; route X is fluids.
"""

from __future__ import annotations

import argparse
import itertools
import math
from pathlib import Path

import fluids  # pyright: ignore[reportMissingImports]
import fluids.fittings as ff  # pyright: ignore[reportMissingImports]
import mpmath  # pyright: ignore[reportMissingImports]
import numpy as np

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
BETAS = [0.2, 0.5, 0.8, 1 - 2.0**-20]
ANGLES = [10.0, 30.0, 60.0, 90.0, 120.0, 170.0]
LENGTHS = [0.0, 0.05]  # l / d2
ERRORS = [
    ((1.0, 2.0, 0.0, 30.0), "d2"),
    ((1.0, 1.0, 0.0, 30.0), "d2"),
    ((0.0, 0.5, 0.0, 30.0), "d1"),
    ((1.0, 0.5, -0.1, 30.0), "l"),
    ((1.0, 0.5, 0.0, 0.0), "angle"),
    ((1.0, 0.5, 0.0, 180.0), "angle"),
]
X_DROP = 1e-9
K_FLOOR = 16
COLUMNS = "function\ta1\ta2\ta3\ta4\terror\to\tk\tx"


def oracle(a: tuple[float, ...]) -> mpmath.mpf:
    """Return K of the method form at 60 digits."""
    with mpmath.workdps(60):
        d1, d2, length, angle = (mpmath.mpf(v) for v in a)
        b = d2 / d1
        h = angle * mpmath.pi / 360
        cb = length / d2 * 2 * b * mpmath.tan(h) / (1 - b)
        power = (angle / 180) ** (mpmath.mpf(8) / 10)
        m = 1 - mpmath.mpf("0.215") * b**2 - mpmath.mpf("0.785") * b**5
        l1 = mpmath.mpf("0.622") * (1 + cb * (power - 1)) * m
        lead = mpmath.mpf("0.0696") * (1 + cb * (mpmath.sin(h) - 1))
        return lead * (1 - b**5) * (1 + l1) ** 2 + l1**2


def mirror(t: type, a: tuple[float, ...]) -> float:
    """Return K of the method of the crate in the float type t."""
    d1, d2, length, angle = (t(v) for v in a)
    one, two = t(1), t(2)
    b = d2 / d1
    om1 = (d1 - d2) / d1
    om2 = om1 * (b + one)
    om5 = one
    for _ in range(4):
        om5 = om5 * b + one
    om5 = om1 * om5
    m = t(0.215) * om2 + t(0.785) * om5
    h = angle * t(math.pi) / t(360)
    cb = (length / d2) * two * b * np.tan(h) / om1
    power = np.power(angle / t(180), t(0.8))
    l1 = t(0.622) * (one + cb * (power - one)) * m
    lead = t(0.0696) * (one + cb * (np.sin(h) - one))
    lam = one + l1
    return float(lead * om5 * lam * lam + l1 * l1)


def route_x(a: tuple[float, ...], o: float) -> float | None:
    """Return the fluids value when it is within X_DROP of the oracle, else None."""
    try:
        x = float(ff.contraction_beveled(a[0], a[1], l=a[2], angle=a[3]))
    except (ArithmeticError, ValueError):
        return None
    return x if math.isfinite(x) and abs(x - o) <= X_DROP * abs(o) else None


def write(t: type, name: str, date: str) -> None:
    """Write one data file."""
    eps = float(np.finfo(t).eps)
    rows = []
    worst = 0.0
    for beta, angle, ratio in itertools.product(BETAS, ANGLES, LENGTHS):
        a = tuple(float(t(v)) for v in (1.0, beta, ratio * beta, angle))
        exact = oracle(a)
        o = float(exact)
        err = float(abs(mpmath.mpf(mirror(t, a)) - exact) / (eps * abs(exact)))
        worst = max(worst, err)
        rows.append((a, o, route_x(a, o)))
    k = K_FLOOR
    while k < 4 * worst:
        k *= 2
    versions = f"mpmath {mpmath.__version__}; numpy {np.__version__}; fluids {fluids.__version__}"
    lines = [
        f"# generator: tools/oracle/gen_contraction_beveled.py; date {date}; {versions}",
        (
            f"# type: {t.__name__}; bound: |y - o| <= k * eps * |o|; k: least power of two "
            f">= 4 x float mirror error (worst {worst:.2f}), >= 16"
        ),
        f"# o: mpmath 60 digits; x: fluids where within {X_DROP} * |o|, else -",
        COLUMNS,
    ]
    for a, o, x in rows:
        fields = ["contraction_beveled", *(repr(v) for v in a), "-", repr(o), str(k)]
        lines.append("\t".join([*fields, "-" if x is None else repr(x)]))
    for raw, argument in ERRORS:
        args = (repr(float(t(v))) for v in raw)
        fields = ["contraction_beveled", *args, f"InvalidInput:{argument}", "-", "-", "-"]
        lines.append("\t".join(fields))
    (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    found = sum(x is not None for _, _, x in rows)
    print(f"{name}: {len(lines) - 4} rows, k {k}, worst {worst:.2f}, route X {found}")


def main() -> None:
    """Generate both data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    DATA.mkdir(exist_ok=True)
    write(np.float64, "contraction_beveled.tsv", date)
    write(np.float32, "contraction_beveled_f32.tsv", date)


if __name__ == "__main__":
    main()
