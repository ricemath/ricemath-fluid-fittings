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

mp.dps = 50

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


def _om_pow(b: Num, n: int) -> Num:
    return 1 - b**n


def _poly(b: Num) -> tuple[Num, Num]:
    om5 = _om_pow(b, 5)
    return mpf("0.215") * _om_pow(b, 2) + mpf("0.785") * om5, om5


def _k(lead: Num, om5: Num, l1: Num) -> Num:
    return lead * om5 * (1 + l1) ** 2 + l1**2


def c_sudden(d1: Num, d2: Num) -> Num:
    """Sudden contraction."""
    m, om5 = _poly(d2 / d1)
    return _k(mpf("0.0696"), om5, mpf("0.622") * m)


def c_rounded(d1: Num, d2: Num, rc: Num) -> Num:
    """Rounded contraction."""
    b = d2 / d1
    m, om5 = _poly(b)
    r = rc / d2
    q = 1 - mp.sqrt(r)
    s = mpf("0.30") * q + mpf("0.70") * (1 - r)
    l1 = mpf("0.622") * s**4 * m
    w = 1 - mp.sqrt(r) * b
    return _k(mpf("0.0696") * (1 - mpf("0.569") * r) * w, om5, l1)


def c_conical(d1: Num, d2: Num, angle: Num, fd: Num) -> Num:
    """Conical contraction."""
    b = d2 / d1
    m, om5 = _poly(b)
    sh = mp.sin(angle * mp.pi / 360)
    l1 = mpf("0.622") * (angle / 180) ** mpf("0.8") * m
    return _k(mpf("0.0696") * sh, om5, l1) + fd * _om_pow(b, 4) / (8 * sh)


def c_beveled(d1: Num, d2: Num, ln: Num, angle: Num) -> Num:
    """Beveled contraction."""
    b = d2 / d1
    m, om5 = _poly(b)
    half = angle * mp.pi / 360
    cb = (ln / d2) * 2 * b * mp.tan(half) / (1 - b)
    l1 = mpf("0.622") * (1 + cb * ((angle / 180) ** mpf("0.8") - 1)) * m
    return _k(mpf("0.0696") * (1 + cb * (mp.sin(half) - 1)), om5, l1)


def d_conical(d1: Num, d2: Num, angle: Num, fd: Num) -> Num:
    """Conical diffuser (branch by the point)."""
    b = d1 / d2
    e = _om_pow(b, 2) ** 2
    h = angle * mp.pi / 360
    fr = fd * _om_pow(b, 4) / (8 * mp.sin(h))
    if angle <= 20:
        return mpf("8.30") * mp.tan(h) ** mpf("1.75") * e + fr
    if angle <= 60:
        g = mpf("1.366") * mp.sqrt(mp.sin((angle - 15) * mp.pi / 90)) - mpf("0.170")
        if b <= mpf("0.5"):
            g -= mpf("3.28") * (mpf("0.0625") - b**4) * mp.sqrt((angle - 20) / 40)
        return g * e + fr
    root = mp.sqrt((angle - 60) / 120)
    if b <= mpf("0.5"):
        g = mpf("1.205") - mpf("3.28") * (mpf("0.0625") - b**4) - mpf("12.8") * b**6 * root
    else:
        g = mpf("1.205") - mpf("0.20") * root
    return g * e


def d_curved(d1: Num, d2: Num, ln: Num) -> Num:
    """Curved diffuser."""
    b = d1 / d2
    t = ln / d1
    phi = (
        mpf("1.01") - mpf("0.624") * t + mpf("0.30") * t**2 - mpf("0.074") * t**3
        + mpf("0.0070") * t**4
    )
    return phi * (mpf("1.43") - mpf("1.3") * b * b) * _om_pow(b, 2) ** 2


def d_reducer(d1: Num, d2: Num, ln: Num, fd1: Num, fd2: Num) -> Num:
    """Pipe reducer used as a diffuser."""
    z = (d2 - d1) / (mpf("1.2") * ln)
    b = d1 / d2
    return (
        mpf("0.20") * fd1 * ln / d1
        + fd1 * mpf("1.2") * ln * mp.sqrt(1 + z * z) / (8 * d2)
        + mpf("0.20") * fd2 * (ln / d2) * b**4
    )


def e_rounded(d: Num, rc: Num) -> Num:
    """Rounded entrance (below the clamp)."""
    r = rc / d
    om = 1 - r
    s = mpf("0.30") * om / (1 + mp.sqrt(r)) + mpf("0.70") * om
    l1 = mpf("0.622") * s**4
    return mpf("0.0696") * (1 - mpf("0.569") * r) * (1 + l1) ** 2 + l1**2


def e_angled(angle: Num) -> Num:
    """Angled entrance."""
    c = mp.cos(angle * mp.pi / 180)
    return mpf("0.57") + c * (mpf("0.30") + mpf("0.20") * c)


def _bev(x: Num, a: Num) -> tuple[Num, Num]:
    cb = (1 - a) * a ** (1 / (1 + x))
    return cb, (1 - x ** mpf("0.25")) / 2


def e_beveled(d: Num, ln: Num, angle: Num) -> Num:
    """Beveled entrance."""
    x = ln / d
    cb, expo = _bev(x, angle / 90)
    l1 = mpf("0.622") * (1 - mpf("1.5") * cb * x**expo)
    return mpf("0.0696") * (1 - cb * x) * (1 + l1) ** 2 + l1**2


def e_orifice(d: Num, d_o: Num, ln: Num, angle: Num) -> Num:
    """Beveled entrance of an orifice."""
    t = ln / d_o
    cb, expo = _bev(t, angle / 90)
    lam = 1 + mpf("0.622") * (1 - cb * t**expo)
    delta = lam - (d_o / d) ** 2
    return mpf("0.0696") * (1 - cb * t) * lam**2 + delta**2


def e_distance(d: Num, t: Num) -> Num:
    """Entrance distance (below the clamp)."""
    r = t / d
    return mpf("1.12") - 22 * r + 216 * r * r + 80 * r**3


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
    "contraction_sudden": (c_sudden, [(0.1, 0.05), (0.3, 0.1)]),
    "contraction_rounded": (c_rounded, [(0.1, 0.05, 0.01), (0.2, 0.1, 0.03)]),
    "contraction_conical": (c_conical, [(0.1, 0.05, 60.0, 0.02), (0.2, 0.1, 30.0, 0.03)]),
    "contraction_beveled": (c_beveled, [(0.1, 0.05, 0.02, 45.0), (0.2, 0.1, 0.1, 90.0)]),
    "diffuser_conical": (
        d_conical,
        [
            (0.05, 0.1, 10.0, 0.02),
            (0.04, 0.1, 40.0, 0.02),
            (0.07, 0.1, 40.0, 0.02),
            (0.04, 0.1, 90.0, 0.02),
            (0.07, 0.1, 90.0, 0.02),
        ],
    ),
    "diffuser_curved": (d_curved, [(0.05, 0.1, 0.1), (0.08, 0.1, 0.3)]),
    "diffuser_pipe_reducer": (d_reducer, [(0.05, 0.1, 0.2, 0.02, 0.03)]),
    "entrance_rounded": (e_rounded, [(0.1, 0.02), (0.1, 0.05)]),
    "entrance_angled": (e_angled, [(45.0,), (70.0,)]),
    "entrance_beveled": (e_beveled, [(0.1, 0.02, 45.0), (0.2, 0.05, 30.0)]),
    "entrance_beveled_orifice": (e_orifice, [(0.1, 0.05, 0.02, 45.0)]),
    "entrance_distance": (e_distance, [(0.1, 0.002), (0.1, 0.004)]),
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
