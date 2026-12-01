"""A float mirror of the methods of ricemath-fluid-fittings (numpy scalars, float64 or float32).

Each function follows the method of the module doc of the crate step by step in the float
type of the row (`T`, numpy.float64 or numpy.float32; numpy 2 keeps Python numbers weak, so
every operation stays in `T`). The generator compares it with the oracle: the largest error
sets the tolerance factor `k` of each function and type. The mirror is not code under test.

`naive` holds the plain textbook forms of the functions with a stable method form. The
generator checks that the fixture rows reject them (in float64).
"""

from __future__ import annotations

import math
from collections.abc import Callable, Sequence

import numpy as np

Num = np.floating
Args = Sequence[Num]
Fn = Callable[[type, Args], Num]


def c(t: type, v: float) -> Num:
    """Return T::from_f64(v)."""
    return t(v)


def one_minus_pow(t: type, small: Num, large: Num, n: int) -> tuple[Num, Num, Num]:
    """Return (beta, 1 - beta, 1 - beta^n) as crate::error::ratio and one_minus_pow do."""
    b = small / large
    o1 = (large - small) / large
    total = t(1.0)
    for _ in range(1, n):
        total = total * b + t(1.0)
    return b, o1, o1 * total


def om(t: type, small: Num, large: Num, n: int) -> Num:
    """Return 1 - beta^n (Ratio::one_minus_pow)."""
    return one_minus_pow(t, small, large, n)[2]


# ---------------------------------------------------------------- seed modules


def valve(name: str) -> Fn:
    """Return the mirror of a valve conversion."""

    def run(t: type, a: Args) -> Num:
        gallon = 0.003785411784
        psi = 0.45359237 * 9.80665 / (0.0254 * 0.0254)
        kpc = c(t, 60.0 * gallon * math.sqrt(100000.0 / psi))
        area = c(t, 900.0 * math.pi)
        if name == "cv_to_kv":
            return a[0] * kpc
        if name == "kv_to_cv":
            return a[0] / kpc
        if name in {"k_to_kv", "k_to_cv"}:
            kv = area * a[1] * a[1] * np.sqrt(c(t, 200.0) / a[0])
            return kv if name == "k_to_kv" else kv / kpc
        kv = a[0] if name == "kv_to_k" else a[0] * kpc
        q = area * a[1] * a[1] / kv
        return c(t, 200.0) * (q * q)

    return run


def basis(name: str) -> Fn:
    """Return the mirror of a basis function."""

    def run(t: type, a: Args) -> Num:
        if name == "change_k_basis":
            r = a[2] / a[1]
            s = r * r
            return a[0] * (s * s)
        if name == "pressure_drop":
            return a[0] * a[1] * (a[2] * a[2]) * c(t, 0.5)
        return a[0] * c(t, 2.0) / (a[1] * (a[2] * a[2]))

    return run


def expansion_sudden(t: type, a: Args) -> Num:
    """Mirror of expansion_sudden."""
    o2 = om(t, a[0], a[1], 2)
    return o2 * o2


# ---------------------------------------------------------------- row modules


def stable_s(t: type, r: Num) -> Num:
    """Return 0.30 (1 - r) / (1 + sqrt(r)) + 0.70 (1 - r)."""
    one = t(1.0)
    return c(t, 0.30) * (one - r) / (one + np.sqrt(r)) + c(t, 0.70) * (one - r)


def beveled(t: type, a: Args) -> Num:
    """Mirror of entrance_beveled."""
    one = t(1.0)
    x = a[1] / a[0]
    q = a[2] / c(t, 90.0)
    cb = (one - q) * np.power(q, one / (one + x))
    l1 = c(t, 0.622) * (one - c(t, 1.5) * cb * np.power(x, (one - np.power(x, c(t, 0.25))) / 2))
    lam = one + l1
    return c(t, 0.0696) * (one - cb * x) * lam * lam + l1 * l1


def m_entrance_rounded(t: type, a: Args) -> Num:
    """Mirror of the rounded entrance."""
    one = t(1.0)
    r = a[1] / a[0]
    if r > one:
        return c(t, 0.03)
    s = stable_s(t, r)
    s2 = s * s
    l1 = c(t, 0.622) * (s2 * s2)
    lam = one + l1
    return c(t, 0.0696) * (one - c(t, 0.569) * r) * lam * lam + l1 * l1


def m_entrance_angled(t: type, a: Args) -> Num:
    """Mirror of the angled entrance."""
    k = np.cos(a[0] * t(np.pi) / c(t, 180.0))
    return c(t, 0.57) + k * (c(t, 0.30) + c(t, 0.20) * k)


def m_entrance_distance(t: type, a: Args) -> Num:
    """Mirror of the re-entrant entrance at a distance."""
    r = a[1] / a[0]
    if r > c(t, 0.05):
        return c(t, 0.57)
    return c(t, 1.12) + r * (c(t, -22.0) + r * (c(t, 216.0) + c(t, 80.0) * r))


M_ENTRANCES = {
    "entrance_sharp": lambda t, _a: c(t, 0.57),
    "exit_normal": lambda t, _a: t(1.0),
    "entrance_rounded": m_entrance_rounded,
    "entrance_angled": m_entrance_angled,
    "entrance_beveled": beveled,
    "entrance_distance": m_entrance_distance,
}


def entrance(name: str) -> Fn:
    """Return the mirror of an entrance function."""
    return M_ENTRANCES[name]


def m_term(t: type, small: Num, large: Num) -> Num:
    """Return 0.215 om_2 + 0.785 om_5."""
    return c(t, 0.215) * om(t, small, large, 2) + c(t, 0.785) * om(t, small, large, 5)


def contraction(name: str) -> Fn:
    """Return the mirror of a contraction."""

    def run(t: type, a: Args) -> Num:
        one = t(1.0)
        d1, d2 = a[0], a[1]
        b, o1, om5 = one_minus_pow(t, d2, d1, 5)
        mt = m_term(t, d2, d1)
        if name == "contraction_sudden":
            l1 = c(t, 0.622) * mt
            lam = one + l1
            return c(t, 0.0696) * om5 * lam * lam + l1 * l1
        if name == "contraction_rounded":
            r = a[2] / d2
            q = (one - r) / (one + np.sqrt(r))
            s = c(t, 0.30) * q + c(t, 0.70) * (one - r)
            s2 = s * s
            l1 = c(t, 0.622) * (s2 * s2) * mt
            lam = one + l1
            w = o1 + b * q
            return c(t, 0.0696) * (one - c(t, 0.569) * r) * w * om5 * lam * lam + l1 * l1
        angle = a[2]
        sh = np.sin(angle * t(np.pi) / c(t, 360.0))
        l1 = c(t, 0.622) * np.power(angle / c(t, 180.0), c(t, 0.8)) * mt
        lam = one + l1
        fr = a[3] * om(t, d2, d1, 4) / (c(t, 8.0) * sh)
        return c(t, 0.0696) * sh * om5 * lam * lam + l1 * l1 + fr

    return run


def diffuser_conical(t: type, a: Args) -> Num:
    """Mirror of diffuser_conical."""
    d1, d2, angle, fd = a
    b = d1 / d2
    o2 = om(t, d1, d2, 2)
    e = o2 * o2
    pi = t(np.pi)
    h = angle * pi / c(t, 360.0)
    fr = fd * om(t, d1, d2, 4) / (c(t, 8.0) * np.sin(h))
    b4 = b * b * (b * b)
    if angle <= c(t, 20.0):
        return c(t, 8.30) * np.power(np.tan(h), c(t, 1.75)) * e + fr
    if angle <= c(t, 60.0):
        g = c(t, 1.366) * np.sqrt(np.sin((angle - c(t, 15.0)) * pi / c(t, 90.0))) - c(t, 0.170)
        if b < c(t, 0.5):
            g = g - c(t, 3.28) * (c(t, 0.0625) - b4) * np.sqrt((angle - c(t, 20.0)) / c(t, 40.0))
        return g * e + fr
    root = np.sqrt((angle - c(t, 60.0)) / c(t, 120.0))
    if b < c(t, 0.5):
        b6 = b4 * (b * b)
        g = c(t, 1.205) - c(t, 3.28) * (c(t, 0.0625) - b4) - c(t, 12.8) * b6 * root
        return g * e
    return (c(t, 1.205) - c(t, 0.20) * root) * e


def bend(name: str) -> Fn:
    """Return the mirror of a bend."""

    def run(t: type, a: Args) -> Num:
        pi = t(np.pi)
        if name == "bend_miter":
            s = np.sin(a[0] * pi / c(t, 360.0))
            return c(t, 0.42) * s + c(t, 2.56) * (s * s * s)
        d, rc, angle, fd = a
        r = rc / d
        ang = angle * pi / c(t, 180.0)
        s = np.sin(ang / c(t, 2.0))
        return (
            fd * ang * r
            + (c(t, 0.10) + c(t, 2.4) * fd) * s
            + c(t, 6.6) * fd * (np.sqrt(s) + s) / np.power(r, angle / c(t, 45.0))
        )

    return run


def rhg(t: type, d: Num, d_o: Num, re: Num, taps: int) -> Num:
    """Mirror of orifice_coefficient (Reader-Harris/Gallagher)."""
    one = t(1.0)
    b, o1, om4 = one_minus_pow(t, d_o, d, 4)
    b2 = b * b
    b4 = b2 * b2
    b8 = b4 * b4
    if taps == 0:
        l1 = l2 = t(0.0)
    elif taps == 2:
        l1, l2 = one, c(t, 0.47)
    else:
        l1 = l2 = c(t, 0.0254) / d
    p = np.power
    a = p(c(t, 19000.0) * b / re, c(t, 0.8))
    m2 = c(t, 2.0) * l2 / o1
    total = c(t, 0.5961) + c(t, 0.0261) * b2 - c(t, 0.216) * b8
    total = total + c(t, 0.000521) * p(c(t, 1e6) * b / re, c(t, 0.7))
    total = total + (c(t, 0.0188) + c(t, 0.0063) * a) * p(b, c(t, 3.5)) * p(
        c(t, 1e6) / re, c(t, 0.3)
    )
    tap = (
        c(t, 0.043) + c(t, 0.080) * np.exp(-c(t, 10.0) * l1) - c(t, 0.123) * np.exp(-c(t, 7.0) * l1)
    )
    total = total + tap * (one - c(t, 0.11) * a) * b4 / om4
    total = total - c(t, 0.031) * (m2 - c(t, 0.8) * p(m2, c(t, 1.1))) * p(b, c(t, 1.3))
    if d < c(t, 0.07112):
        total = total + c(t, 0.011) * (c(t, 0.75) - b) * (c(t, 2.8) - d / c(t, 0.0254))
    return total


def orifice(name: str) -> Fn:
    """Return the mirror of an orifice function."""

    def run(t: type, a: Args) -> Num:
        one = t(1.0)
        d, d_o = a[0], a[1]
        if name == "orifice_coefficient":
            return rhg(t, d, d_o, a[2], int(a[3]))
        b, _, om4 = one_minus_pow(t, d_o, d, 4)
        b2 = b * b
        b4 = b2 * b2
        if name == "orifice_expansibility":
            u = (a[2] - a[3]) / a[2]
            w = -np.expm1(np.log1p(-u) / a[4])
            return one - (c(t, 0.351) + c(t, 0.256) * b4 + c(t, 0.93) * (b4 * b4)) * w
        cb = a[2] * b2
        q = np.sqrt(om4 + cb * cb)
        if name == "orifice_pressure_loss":
            return om4 / ((q + cb) * (q + cb)) * a[3]
        g = om4 / ((q + cb) * cb)
        return g * g

    return run


def nozzle_c(t: type, name: str, d: Num, d_o: Num, re: Num) -> Num:
    """Mirror of the three nozzle coefficients."""
    b = d_o / d
    p = np.power
    if name == "isa_1932_nozzle_coefficient":
        return (
            c(t, 0.9900)
            - c(t, 0.2262) * p(b, c(t, 4.1))
            - (c(t, 0.00175) * (b * b) - c(t, 0.0033) * p(b, c(t, 4.15)))
            * p(c(t, 1e6) / re, c(t, 1.15))
        )
    if name == "long_radius_nozzle_coefficient":
        return c(t, 0.9965) - c(t, 0.00653) * np.sqrt(b * c(t, 1e6) / re)
    return c(t, 0.9858) - c(t, 0.196) * p(b, c(t, 4.5))


def nozzle(name: str) -> Fn:
    """Return the mirror of a nozzle function."""

    def run(t: type, a: Args) -> Num:
        one = t(1.0)
        if name == "venturi_nozzle_coefficient":
            return nozzle_c(t, name, a[0], a[1], one)
        if name != "nozzle_expansibility":
            return nozzle_c(t, name, a[0], a[1], a[2])
        if a[2] == a[3]:
            return one
        d, d_o, p1, p2, k = a
        b = d_o / d
        b4 = b * b * (b * b)
        om4 = om(t, d_o, d, 4)
        u = (p1 - p2) / p1
        tl = np.log1p(-u)
        g = np.exp(c(t, 2.0) * tl / k)
        w = -np.expm1(tl * (k - one) / k)
        return np.sqrt(k * g / (k - one) * (om4 / (one - b4 * g)) * (w / u))

    return run


NOZZLES = {
    3: "isa_1932_nozzle_coefficient",
    4: "long_radius_nozzle_coefficient",
    5: "venturi_nozzle_coefficient",
}


def meter_c(t: type, meter: int, d: Num, d_o: Num, re: Num) -> Num:
    """Mirror of C(re) of the flow module."""
    if meter <= 2:
        return rhg(t, d, d_o, re, meter)
    return nozzle_c(t, NOZZLES[meter], d, d_o, re)


class NoConvergenceError(ArithmeticError):
    """The mirror of the fixed point did not converge."""


def flow(name: str) -> Fn:
    """Return the mirror of a flow function."""

    def run(t: type, a: Args) -> Num:
        meter = int(a[0])
        d, d_o, x, rho, mu, eps = a[1:]
        pi = t(np.pi)
        om4 = om(t, d_o, d, 4)
        h = eps * (pi * c(t, 0.25) * d_o * d_o) / np.sqrt(om4)

        def re(q: Num) -> Num:
            return q * c(t, 4.0) / (pi * d * mu)

        if name == "differential_pressure":
            v = x / (meter_c(t, meter, d, d_o, re(x)) * h)
            return v * v / (c(t, 2.0) * rho)
        w = h * np.sqrt(c(t, 2.0) * x * rho)
        q = w
        tiny = c(t, 4.0) * t(np.finfo(t).eps)
        for _ in range(100):
            qn = w * meter_c(t, meter, d, d_o, re(q))
            if abs(qn - q) <= tiny * qn:
                return qn
            q = qn
        raise NoConvergenceError(name)

    return run


MIRROR: dict[str, Fn] = {"expansion_sudden": expansion_sudden, "diffuser_conical": diffuser_conical}
for _n in ("cv_to_kv", "kv_to_cv", "k_to_kv", "kv_to_k", "k_to_cv", "cv_to_k"):
    MIRROR[_n] = valve(_n)
for _n in ("change_k_basis", "pressure_drop", "k_from_pressure_drop"):
    MIRROR[_n] = basis(_n)
for _n in (
    "entrance_sharp",
    "exit_normal",
    "entrance_rounded",
    "entrance_angled",
    "entrance_beveled",
    "entrance_distance",
):
    MIRROR[_n] = entrance(_n)
for _n in ("contraction_sudden", "contraction_rounded", "contraction_conical"):
    MIRROR[_n] = contraction(_n)
for _n in ("bend_rounded", "bend_miter"):
    MIRROR[_n] = bend(_n)
for _n in (
    "orifice_coefficient",
    "orifice_expansibility",
    "orifice_pressure_loss",
    "orifice_loss_coefficient",
):
    MIRROR[_n] = orifice(_n)
for _n in (
    "isa_1932_nozzle_coefficient",
    "long_radius_nozzle_coefficient",
    "venturi_nozzle_coefficient",
    "nozzle_expansibility",
):
    MIRROR[_n] = nozzle(_n)
for _n in ("mass_flow", "differential_pressure"):
    MIRROR[_n] = flow(_n)


def mirror(name: str, t: type, a: Sequence[float]) -> float:
    """Return the mirror value of a function in the type t, as a Python float."""
    with np.errstate(all="ignore"):
        return float(MIRROR[name](t, [t(v) for v in a]))


# ---------------------------------------------------------------- naive forms (float64)


def naive_contraction_sudden(a: Sequence[float]) -> float:
    """Return the plain form of contraction_sudden in float64."""
    b = a[1] / a[0]
    lam = 1 + 0.622 * (1 - 0.215 * b * b - 0.785 * b**5)
    return 0.0696 * (1 - b**5) * lam * lam + (lam - 1) ** 2


def naive_diffuser(a: Sequence[float]) -> float:
    """Return the plain form of diffuser_conical in float64 (the small angle branch only)."""
    b = a[0] / a[1]
    h = math.radians(a[2]) / 2
    if a[2] > 20.0:
        return mirror("diffuser_conical", np.float64, a)
    return 8.30 * math.tan(h) ** 1.75 * (1 - b * b) ** 2 + a[3] * (1 - b**4) / (8 * math.sin(h))


def naive_nozzle_expansibility(a: Sequence[float]) -> float:
    """Return the plain form of nozzle_expansibility in float64."""
    d, d_o, p1, p2, k = a
    if p1 == p2:
        return 1.0
    b4 = (d_o / d) ** 4
    tau = p2 / p1
    t2k = tau ** (2 / k)
    return math.sqrt(
        k * t2k / (k - 1) * (1 - b4) / (1 - b4 * t2k) * (1 - tau ** ((k - 1) / k)) / (1 - tau)
    )


NAIVE: dict[str, Callable[[Sequence[float]], float]] = {
    "expansion_sudden": lambda a: (1 - (a[0] / a[1]) ** 2) ** 2,
    "contraction_sudden": naive_contraction_sudden,
    "diffuser_conical": naive_diffuser,
    "nozzle_expansibility": naive_nozzle_expansibility,
}
