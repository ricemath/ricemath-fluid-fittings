"""Reference values and gradients of the _u functions of part 2 (version 1).

mpmath at 50 digits, from the formulas of spec/ (not from the Rust derivatives).
Writes tests/data/uncertain_reference.tsv; tests/uncertain.rs replays it.
Columns: function, value, then for each input its value and its partial derivative.
"""

from __future__ import annotations

import sys
from importlib import import_module
from pathlib import Path

mp = import_module("mpmath")
mp.mp.dps = 50

GAL = mp.mpf("0.003785411784")
PSI = mp.mpf("0.45359237") * mp.mpf("9.80665") / mp.mpf("0.0254") ** 2
MILLION = mp.mpf(10) ** 6


def isa(d: object, d_o: object, re: object) -> object:
    """ISA 1932 nozzle coefficient."""
    b = d_o / d
    return (
        mp.mpf("0.9900")
        - mp.mpf("0.2262") * b ** mp.mpf("4.1")
        - (mp.mpf("0.00175") * b**2 - mp.mpf("0.0033") * b ** mp.mpf("4.15"))
        * (MILLION / re) ** mp.mpf("1.15")
    )


def long_radius(d: object, d_o: object, re: object) -> object:
    """Long radius nozzle coefficient."""
    b = d_o / d
    return mp.mpf("0.9965") - mp.mpf("0.00653") * mp.sqrt(b) * mp.sqrt(MILLION / re)


def venturi(d: object, d_o: object) -> object:
    """Venturi nozzle coefficient."""
    return mp.mpf("0.9858") - mp.mpf("0.196") * (d_o / d) ** mp.mpf("4.5")


def nozzle_eps(d: object, d_o: object, p1: object, p2: object, kappa: object) -> object:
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


def orifice_eps(d: object, d_o: object, p1: object, p2: object, kappa: object) -> object:
    """Orifice expansibility."""
    b4 = (d_o / d) ** 4
    return 1 - (mp.mpf("0.351") + mp.mpf("0.256") * b4 + mp.mpf("0.93") * b4 * b4) * (
        1 - (p2 / p1) ** (1 / kappa)
    )


def _root(b: object, c: object) -> object:
    return mp.sqrt(1 - b**4 * (1 - c * c))


def pressure_loss(d: object, d_o: object, c: object, dp: object) -> object:
    """Permanent pressure loss of an orifice."""
    b = d_o / d
    r = _root(b, c)
    return (r - c * b * b) / (r + c * b * b) * dp


def loss_k(d: object, d_o: object, c: object) -> object:
    """Loss coefficient of an orifice."""
    b = d_o / d
    return (_root(b, c) / (c * b * b) - 1) ** 2


def quarter(d: object, d_o: object) -> object:
    """Quarter circle orifice coefficient."""
    b = d_o / d
    poly = (mp.mpf("1.5084") * b - mp.mpf("1.16158")) * b + mp.mpf("0.3309")
    return poly * b + mp.mpf("0.73823")


def from_loss(d: object, d_o: object, k: object) -> object:
    """Orifice coefficient from the loss coefficient."""
    b = d_o / d
    b2 = b * b
    om4 = (1 - b) * (1 + b) * (1 + b2)
    return mp.sqrt(om4 / (b2 * b2 * (k + 2 * mp.sqrt(k))))


def cv_kv(cv: object) -> object:
    """Cv to Kv."""
    return 60 * GAL * mp.sqrt(mp.mpf(10) ** 5 / PSI) * cv


def kv_cv(kv: object) -> object:
    """Kv to Cv."""
    return kv / (60 * GAL * mp.sqrt(mp.mpf(10) ** 5 / PSI))


def k_kv(k: object, d: object) -> object:
    """K to Kv."""
    return 900 * mp.pi * d * d * mp.sqrt(200 / k)


def kv_k(kv: object, d: object) -> object:
    """Kv to K."""
    return 200 * (900 * mp.pi * d * d / kv) ** 2


def k_cv(k: object, d: object) -> object:
    """K to Cv."""
    return kv_cv(k_kv(k, d))


def cv_k(cv: object, d: object) -> object:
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
    "orifice_pressure_loss": (pressure_loss, [(0.2, 0.1, 0.6, 1e4), (0.3, 0.2, 0.61, 5e4)]),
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
    lines = ["# uncertain_reference.py version 1; mpmath " + mp.__version__ + " at 50 digits"]
    for name, (f, points) in CASES.items():
        for p in points:
            x = tuple(mp.mpf(v) for v in p)
            cells = [name, mp.nstr(f(*x), 30)]
            for i, v in enumerate(p):
                order = tuple(1 if j == i else 0 for j in range(len(p)))
                cells += [repr(v), mp.nstr(mp.diff(f, x, order), 30)]
            lines.append("\t".join(cells))
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else Path("tests/data/uncertain_reference.tsv"))
