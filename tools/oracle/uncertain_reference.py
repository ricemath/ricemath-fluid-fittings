"""Reference values and gradients of the _u functions of part 2 (version 1).

mpmath at 50 digits, from the formulas of spec/ (not from the Rust derivatives).
Writes tests/data/uncertain_reference.tsv; tests/uncertain.rs replays it.
Columns: function, value, then for each input its value and its partial derivative.
"""

from __future__ import annotations

import sys
from pathlib import Path
from typing import Any

import mpmath
from mpmath import mp, mpf

mp.prec = 170

Num = Any

GAL = mpf("0.003785411784")
PSI = mpf("0.45359237") * mpf("9.80665") / mpf("0.0254") ** 2
MILLION = mpf(10) ** 6


def isa(d: Num, d_o: Num, re: Num) -> Num:
    """ISA 1932 nozzle coefficient."""
    b = d_o / d
    return (
        mpf("0.9900")
        - mpf("0.2262") * b ** mpf("4.1")
        - (mpf("0.00175") * b**2 - mpf("0.0033") * b ** mpf("4.15"))
        * (MILLION / re) ** mpf("1.15")
    )


def long_radius(d: Num, d_o: Num, re: Num) -> Num:
    """Long radius nozzle coefficient."""
    b = d_o / d
    return mpf("0.9965") - mpf("0.00653") * mp.sqrt(b) * mp.sqrt(MILLION / re)


def venturi(d: Num, d_o: Num) -> Num:
    """Venturi nozzle coefficient."""
    return mpf("0.9858") - mpf("0.196") * (d_o / d) ** mpf("4.5")


def nozzle_eps(d: Num, d_o: Num, p1: Num, p2: Num, kappa: Num) -> Num:
    """Nozzle expansibility."""
    b4 = (d_o / d) ** 4
    tau = p2 / p1
    t2 = tau ** (2 / kappa)
    return mp.sqrt(
        kappa
        * t2
        / (kappa - 1)
        * (1 - b4)
        / (1 - b4 * t2)
        * (1 - tau ** ((kappa - 1) / kappa))
        / (1 - tau)
    )


def orifice_eps(d: Num, d_o: Num, p1: Num, p2: Num, kappa: Num) -> Num:
    """Orifice expansibility."""
    b4 = (d_o / d) ** 4
    return 1 - (mpf("0.351") + mpf("0.256") * b4 + mpf("0.93") * b4 * b4) * (
        1 - (p2 / p1) ** (1 / kappa)
    )


def _root(b: Num, c: Num) -> Num:
    return mp.sqrt(1 - b**4 * (1 - c * c))


def pressure_loss(d: Num, d_o: Num, c: Num, dp: Num) -> Num:
    """Permanent pressure loss of an orifice."""
    b = d_o / d
    r = _root(b, c)
    return (r - c * b * b) / (r + c * b * b) * dp


def loss_k(d: Num, d_o: Num, c: Num) -> Num:
    """Loss coefficient of an orifice."""
    b = d_o / d
    return (_root(b, c) / (c * b * b) - 1) ** 2


def quarter(d: Num, d_o: Num) -> Num:
    """Quarter circle orifice coefficient."""
    b = d_o / d
    poly = (mpf("1.5084") * b - mpf("1.16158")) * b + mpf("0.3309")
    return poly * b + mpf("0.73823")


def from_loss(d: Num, d_o: Num, k: Num) -> Num:
    """Orifice coefficient from the loss coefficient."""
    b = d_o / d
    b2 = b * b
    om4 = (1 - b) * (1 + b) * (1 + b2)
    return mp.sqrt(om4 / (b2 * b2 * (k + 2 * mp.sqrt(k))))


def cv_kv(cv: Num) -> Num:
    """Cv to Kv."""
    return 60 * GAL * mp.sqrt(mpf(10) ** 5 / PSI) * cv


def kv_cv(kv: Num) -> Num:
    """Kv to Cv."""
    return kv / (60 * GAL * mp.sqrt(mpf(10) ** 5 / PSI))


def k_kv(k: Num, d: Num) -> Num:
    """K to Kv."""
    return 900 * mp.pi * d * d * mp.sqrt(200 / k)


def kv_k(kv: Num, d: Num) -> Num:
    """Kv to K."""
    return 200 * (900 * mp.pi * d * d / kv) ** 2


def k_cv(k: Num, d: Num) -> Num:
    """K to Cv."""
    return kv_cv(k_kv(k, d))


def cv_k(cv: Num, d: Num) -> Num:
    """Cv to K."""
    return kv_k(cv_kv(cv), d)


NOZ3 = [(0.2, 0.1, 1e5), (0.2, 0.12, 5e5), (0.3, 0.2, 2e6)]
EPS5 = [(0.2, 0.1, 2e5, 1.8e5, 1.4), (0.3, 0.15, 3e5, 2.5e5, 1.3)]
CASES = {
    "isa_1932_nozzle_coefficient": (isa, NOZ3),
    "long_radius_nozzle_coefficient": (long_radius, NOZ3),
    "venturi_nozzle_coefficient": (venturi, [(0.2, 0.1), (0.2, 0.12), (0.3, 0.2)]),
    "nozzle_expansibility": (nozzle_eps, EPS5),
    "orifice_expansibility": (orifice_eps, EPS5),
    "orifice_pressure_loss": (
        pressure_loss,
        [(0.2, 0.1, 0.6, 1e4), (0.3, 0.2, 0.61, 5e4)],
    ),
    "orifice_loss_coefficient": (loss_k, [(0.2, 0.1, 0.6), (0.3, 0.2, 0.61)]),
    "orifice_quarter_circle_coefficient": (quarter, [(0.2, 0.1), (0.3, 0.2)]),
    "orifice_coefficient_from_loss": (from_loss, [(0.2, 0.1, 5.0), (0.3, 0.2, 40.0)]),
    "cv_to_kv": (cv_kv, [(1.0,), (50.0,)]),
    "kv_to_cv": (kv_cv, [(1.0,), (50.0,)]),
    "k_to_kv": (k_kv, [(5.0, 0.05), (0.8, 0.1)]),
    "kv_to_k": (kv_k, [(30.0, 0.05), (200.0, 0.1)]),
    "k_to_cv": (k_cv, [(5.0, 0.05), (0.8, 0.1)]),
    "cv_to_k": (cv_k, [(30.0, 0.05), (200.0, 0.1)]),
}


def main(out: Path) -> None:
    """Write the table."""
    lines = [
        "# uncertain_reference.py version 1; mpmath "
        + mpmath.__version__
        + " at 50 digits"
    ]
    for name, (f, points) in CASES.items():
        for p in points:
            x = tuple(mpf(v) for v in p)
            cells = [name, mp.nstr(f(*x), 30)]
            for i, v in enumerate(p):
                order = tuple(1 if j == i else 0 for j in range(len(p)))
                cells += [repr(v), mp.nstr(mp.diff(f, x, order), 30)]
            lines.append("\t".join(cells))
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(
        Path(sys.argv[1])
        if len(sys.argv) > 1
        else Path("tests/data/uncertain_reference.tsv")
    )
