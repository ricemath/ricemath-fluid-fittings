"""The oracle of ricemath-fluid-fittings: routes O and S in mpmath, and the input rules.

Route O evaluates the method form of each function (the stable form that the module doc of
the crate states) in mpmath at 60 digits. Route S evaluates the plain textbook form of the
same formula (or a second computation, named in each docstring) at 100 digits. The
generator stops when the two differ by more than 1e-45 times the scale of a row.

Every function takes one tuple of arguments in the order of the Rust signature (Python
floats, the exact values of the float type of the row). Enumerations are integer codes:
taps 0 corner, 1 flange, 2 D and D/2; meters 0 to 2 the orifice with those taps, 3 the
ISA 1932 nozzle, 4 the long radius nozzle, 5 the venturi nozzle.

No code of another library is in this file. The correlations are written from the
published equations as recalled (the sources were not read: see PROVENANCE.md).
"""

from __future__ import annotations

import math
from collections.abc import Callable, Sequence

from mpmath import mp, mpf

Args = Sequence[float]
Value = mpf

DPS_O = 60
DPS_S = 100


def dec(text: str) -> mpf:
    """Return the decimal constant `text` at the working precision."""
    return mpf(text)


def m(v: float) -> mpf:
    """Return the exact value of a float argument."""
    return mpf(v)


# ---------------------------------------------------------------- input rules


def bad(name: str) -> str:
    """Return the fixture error code of an invalid argument."""
    return f"InvalidInput:{name}"


def positive(name: str, v: float) -> str | None:
    """Return an error unless v is finite and greater than 0."""
    return None if math.isfinite(v) and v > 0 else bad(name)


def non_negative(name: str, v: float) -> str | None:
    """Return an error unless v is finite and at least 0."""
    return None if math.isfinite(v) and v >= 0 else bad(name)


def finite(name: str, v: float) -> str | None:
    """Return an error unless v is finite."""
    return None if math.isfinite(v) else bad(name)


def in_range(name: str, v: float, lo: float, hi: float, *, lo_open: bool) -> str | None:
    """Return an error unless v is finite and inside the interval."""
    ok = math.isfinite(v) and v <= hi and (v > lo if lo_open else v >= lo)
    return None if ok else bad(name)


def first(*checks: str | None) -> str | None:
    """Return the first error of a list of checks."""
    return next((c for c in checks if c is not None), None)


def ratio_check(small_name: str, small: float, large_name: str, large: float) -> str | None:
    """Return the error of crate::error::ratio (both positive, small <= large)."""
    err = first(positive(small_name, small), positive(large_name, large))
    if err is None and small > large:
        return bad(small_name)
    return err


def strict(small_name: str, a: Args, small_i: int, large_i: int) -> str | None:
    """Return the error of a ratio that must be below 1."""
    err = ratio_check(small_name, a[small_i], "d", a[large_i])
    if err is None and a[small_i] >= a[large_i]:
        return bad(small_name)
    return err


def pressures(a: Args, i: int) -> str | None:
    """Return the error of p1 > 0, p2 > 0, p2 <= p1 at positions i and i + 1."""
    err = first(positive("p1", a[i]), positive("p2", a[i + 1]))
    if err is None and a[i + 1] > a[i]:
        return bad("p2")
    return err


ANGLE_180 = (0.0, 180.0)


def check(name: str, a: Args) -> str | None:
    """Return the error code of the arguments of a function, or None."""
    return CHECKS[name](a)


CHECKS: dict[str, Callable[[Args], str | None]] = {
    "cv_to_kv": lambda a: positive("cv", a[0]),
    "kv_to_cv": lambda a: positive("kv", a[0]),
    "k_to_kv": lambda a: first(positive("k", a[0]), positive("d", a[1])),
    "kv_to_k": lambda a: first(positive("kv", a[0]), positive("d", a[1])),
    "k_to_cv": lambda a: first(positive("k", a[0]), positive("d", a[1])),
    "cv_to_k": lambda a: first(positive("cv", a[0]), positive("d", a[1])),
    "change_k_basis": lambda a: first(
        non_negative("k1", a[0]), positive("d1", a[1]), positive("d2", a[2])
    ),
    "pressure_drop": lambda a: first(
        non_negative("k", a[0]), positive("rho", a[1]), finite("v", a[2])
    ),
    "k_from_pressure_drop": lambda a: first(
        non_negative("dp", a[0]),
        positive("rho", a[1]),
        finite("v", a[2]),
        bad("v") if a[2] == 0 else None,
    ),
    "expansion_sudden": lambda a: ratio_check("d1", a[0], "d2", a[1]),
    "entrance_sharp": lambda _a: None,
    "exit_normal": lambda _a: None,
    "entrance_rounded": lambda a: first(positive("d", a[0]), non_negative("rc", a[1])),
    "entrance_angled": lambda a: in_range("angle", a[0], 0.0, 90.0, lo_open=True),
    "entrance_beveled": lambda a: first(
        positive("d", a[0]),
        non_negative("l", a[1]),
        in_range("angle", a[2], 0.0, 90.0, lo_open=False),
    ),
    "entrance_distance": lambda a: first(positive("d", a[0]), non_negative("t", a[1])),
    "contraction_sudden": lambda a: ratio_check("d2", a[1], "d1", a[0]),
    "contraction_rounded": lambda a: first(
        ratio_check("d2", a[1], "d1", a[0]),
        non_negative("rc", a[2]),
        bad("rc") if a[2] > a[1] else None,
    ),
    "contraction_conical": lambda a: first(
        ratio_check("d2", a[1], "d1", a[0]),
        in_range("angle", a[2], *ANGLE_180, lo_open=True),
        non_negative("fd", a[3]),
    ),
    "diffuser_conical": lambda a: first(
        ratio_check("d1", a[0], "d2", a[1]),
        in_range("angle", a[2], *ANGLE_180, lo_open=True),
        non_negative("fd", a[3]),
    ),
    "bend_rounded": lambda a: first(
        positive("d", a[0]),
        positive("rc", a[1]),
        in_range("angle", a[2], *ANGLE_180, lo_open=True),
        non_negative("fd", a[3]),
    ),
    "bend_miter": lambda a: in_range("angle", a[0], *ANGLE_180, lo_open=True),
    "orifice_coefficient": lambda a: first(strict("d_o", a, 1, 0), positive("re_d", a[2])),
    "orifice_expansibility": lambda a: first(
        ratio_check("d_o", a[1], "d", a[0]), pressures(a, 2), positive("kappa", a[4])
    ),
    "orifice_pressure_loss": lambda a: first(
        ratio_check("d_o", a[1], "d", a[0]), positive("c", a[2]), non_negative("dp", a[3])
    ),
    "orifice_loss_coefficient": lambda a: first(
        ratio_check("d_o", a[1], "d", a[0]), positive("c", a[2])
    ),
    "isa_1932_nozzle_coefficient": lambda a: first(strict("d_o", a, 1, 0), positive("re_d", a[2])),
    "long_radius_nozzle_coefficient": lambda a: first(
        strict("d_o", a, 1, 0), positive("re_d", a[2])
    ),
    "venturi_nozzle_coefficient": lambda a: strict("d_o", a, 1, 0),
    "nozzle_expansibility": lambda a: first(
        strict("d_o", a, 1, 0),
        pressures(a, 2),
        None if math.isfinite(a[4]) and a[4] > 1 else bad("kappa"),
    ),
    "mass_flow": lambda a: flow_check(a, "dp"),
    "differential_pressure": lambda a: flow_check(a, "qm"),
}


def flow_check(a: Args, third: str) -> str | None:
    """Return the error of the arguments of mass_flow or differential_pressure."""
    return first(
        strict("d_o", a, 2, 1),
        positive(third, a[3]),
        positive("rho", a[4]),
        positive("mu", a[5]),
        in_range("epsilon", a[6], 0.0, 1.0, lo_open=True),
    )


# ---------------------------------------------------------------- shared pieces

GALLON = "0.003785411784"
PSI = ("0.45359237", "9.80665", "0.0254")


def psi() -> mpf:
    """Return one psi in Pa."""
    return dec(PSI[0]) * dec(PSI[1]) / dec(PSI[2]) ** 2


def kv_per_cv() -> mpf:
    """Return Kv / Cv = 60 gallon sqrt(1e5 / psi)."""
    return 60 * dec(GALLON) * mp.sqrt(mpf(100000) / psi())


def one_minus(small: float, large: float) -> tuple[mpf, mpf]:
    """Return beta = small / large and 1 - beta = (large - small) / large."""
    return m(small) / m(large), (m(large) - m(small)) / m(large)


def om(small: float, large: float, n: int) -> mpf:
    """Return 1 - beta^n in the factored form (1 - beta)(1 + beta + ... + beta^(n-1))."""
    b, o1 = one_minus(small, large)
    return o1 * sum(b**j for j in range(n))


def rad(deg: mpf) -> mpf:
    """Return an angle in degrees in radians."""
    return deg * mp.pi / 180


# ---------------------------------------------------------------- route O


def o_valve(name: str, a: Args) -> mpf:
    """Route O of the valve conversions (closed forms with exact constants)."""
    area = 900 * mp.pi
    if name == "cv_to_kv":
        return m(a[0]) * kv_per_cv()
    if name == "kv_to_cv":
        return m(a[0]) / kv_per_cv()
    if name in {"k_to_kv", "k_to_cv"}:
        kv = area * m(a[1]) ** 2 * mp.sqrt(200 / m(a[0]))
        return kv if name == "k_to_kv" else kv / kv_per_cv()
    kv = m(a[0]) if name == "kv_to_k" else m(a[0]) * kv_per_cv()
    return 200 * (area * m(a[1]) ** 2 / kv) ** 2


def o_basis(name: str, a: Args) -> mpf:
    """Route O of the basis functions."""
    if name == "change_k_basis":
        return m(a[0]) * (m(a[2]) / m(a[1])) ** 4
    if name == "pressure_drop":
        return m(a[0]) * m(a[1]) * m(a[2]) ** 2 / 2
    return 2 * m(a[0]) / (m(a[1]) * m(a[2]) ** 2)


def lam_s(r: mpf) -> mpf:
    """Return s = 1 - 0.30 sqrt(r) - 0.70 r in the stable form."""
    return dec("0.30") * (1 - r) / (1 + mp.sqrt(r)) + dec("0.70") * (1 - r)


def o_entrance_rounded(a: Args) -> mpf:
    """Route O of the rounded entrance."""
    r = m(a[1]) / m(a[0])
    if r > 1:
        return dec("0.03")
    l1 = dec("0.622") * lam_s(r) ** 4
    return dec("0.0696") * (1 - dec("0.569") * r) * (1 + l1) ** 2 + l1**2


def o_entrance_angled(a: Args) -> mpf:
    """Route O of the angled entrance."""
    c = mp.cos(rad(m(a[0])))
    return dec("0.57") + c * (dec("0.30") + dec("0.20") * c)


def o_entrance_beveled(a: Args) -> mpf:
    """Route O of the beveled entrance."""
    x = m(a[1]) / m(a[0])
    t = m(a[2]) / 90
    cb = (1 - t) * t ** (1 / (1 + x)) if t > 0 else mpf(0)
    p = x ** ((1 - x ** dec("0.25")) / 2) if x > 0 else mpf(0)
    l1 = dec("0.622") * (1 - dec("1.5") * cb * p)
    return dec("0.0696") * (1 - cb * x) * (1 + l1) ** 2 + l1**2


def o_entrance_distance(a: Args) -> mpf:
    """Route O of the re-entrant entrance at a distance."""
    r = m(a[1]) / m(a[0])
    if r > dec("0.05"):
        return dec("0.57")
    return dec("1.12") + r * (-22 + r * (216 + 80 * r))


O_ENTRANCES = {
    "entrance_sharp": lambda _a: dec("0.57"),
    "exit_normal": lambda _a: mpf(1),
    "entrance_rounded": o_entrance_rounded,
    "entrance_angled": o_entrance_angled,
    "entrance_beveled": o_entrance_beveled,
    "entrance_distance": o_entrance_distance,
}


def o_entrance(name: str, a: Args) -> mpf:
    """Route O of the entrances and the exit."""
    return O_ENTRANCES[name](a)


def m_term(small: float, large: float) -> mpf:
    """Return 1 - 0.215 b^2 - 0.785 b^5 as 0.215 om_2 + 0.785 om_5."""
    return dec("0.215") * om(small, large, 2) + dec("0.785") * om(small, large, 5)


def o_contraction(name: str, a: Args) -> mpf:
    """Route O of the contractions (K referred to d2)."""
    d1, d2 = a[0], a[1]
    om5 = om(d2, d1, 5)
    if name == "contraction_sudden":
        l1 = dec("0.622") * m_term(d2, d1)
        return dec("0.0696") * om5 * (1 + l1) ** 2 + l1**2
    if name == "contraction_rounded":
        b, o1 = one_minus(d2, d1)
        r = m(a[2]) / m(d2)
        q = (1 - r) / (1 + mp.sqrt(r))
        s = dec("0.30") * q + dec("0.70") * (1 - r)
        l1 = dec("0.622") * s**4 * m_term(d2, d1)
        w = o1 + b * q
        return dec("0.0696") * (1 - dec("0.569") * r) * w * om5 * (1 + l1) ** 2 + l1**2
    angle = m(a[2])
    sh = mp.sin(angle * mp.pi / 360)
    l1 = dec("0.622") * (angle / 180) ** dec("0.8") * m_term(d2, d1)
    friction = m(a[3]) * om(d2, d1, 4) / (8 * sh)
    return dec("0.0696") * sh * om5 * (1 + l1) ** 2 + l1**2 + friction


def diffuser_factor(b: mpf, angle: mpf) -> tuple[mpf, bool]:
    """Return the factor of (1 - b^2)^2 of the conical diffuser, and whether fd counts."""
    if angle <= 20:
        return dec("8.30") * mp.tan(angle * mp.pi / 360) ** dec("1.75"), True
    if angle <= 60:
        g = dec("1.366") * mp.sqrt(mp.sin((angle - 15) * mp.pi / 90)) - dec("0.170")
        if b < dec("0.5"):
            g -= dec("3.28") * (dec("0.0625") - b**4) * mp.sqrt((angle - 20) / 40)
        return g, True
    root = mp.sqrt((angle - 60) / 120)
    if b < dec("0.5"):
        return dec("1.205") - dec("3.28") * (dec("0.0625") - b**4) - dec(
            "12.8"
        ) * b**6 * root, False
    return dec("1.205") - dec("0.20") * root, False


def o_diffuser(a: Args) -> mpf:
    """Route O of the conical diffuser (K referred to d1)."""
    d1, d2, angle = a[0], a[1], m(a[2])
    b = m(d1) / m(d2)
    e = om(d1, d2, 2) ** 2
    g, with_friction = diffuser_factor(b, angle)
    friction = m(a[3]) * om(d1, d2, 4) / (8 * mp.sin(angle * mp.pi / 360))
    return g * e + friction if with_friction else g * e


def o_bend(name: str, a: Args) -> mpf:
    """Route O of the bends."""
    if name == "bend_miter":
        s = mp.sin(m(a[0]) * mp.pi / 360)
        return dec("0.42") * s + dec("2.56") * s**3
    r = m(a[1]) / m(a[0])
    angle = m(a[2])
    fd = m(a[3])
    s = mp.sin(rad(angle) / 2)
    return (
        fd * rad(angle) * r
        + (dec("0.10") + dec("2.4") * fd) * s
        + dec("6.6") * fd * (mp.sqrt(s) + s) / r ** (angle / 45)
    )


TAP_L = {0: ("0", "0"), 2: ("1", "0.47")}


def rhg(d: float, d_o: float, re: mpf, taps: int) -> mpf:
    """Return the Reader-Harris/Gallagher coefficient (ISO 5167-2) in the method form."""
    b, o1 = one_minus(d_o, d)
    l1, l2 = (dec(x) for x in TAP_L[taps]) if taps in TAP_L else (dec("0.0254") / m(d),) * 2
    a = (19000 * b / re) ** dec("0.8")
    m2 = 2 * l2 / o1
    c = dec("0.5961") + dec("0.0261") * b**2 - dec("0.216") * b**8
    c += dec("0.000521") * (10**6 * b / re) ** dec("0.7")
    c += (dec("0.0188") + dec("0.0063") * a) * b ** dec("3.5") * (10**6 / re) ** dec("0.3")
    tap = dec("0.043") + dec("0.080") * mp.exp(-10 * l1) - dec("0.123") * mp.exp(-7 * l1)
    c += tap * (1 - dec("0.11") * a) * b**4 / om(d_o, d, 4)
    c -= dec("0.031") * (m2 - dec("0.8") * (m2 ** dec("1.1") if m2 > 0 else 0)) * b ** dec("1.3")
    if m(d) < dec("0.07112"):
        c += dec("0.011") * (dec("0.75") - b) * (dec("2.8") - m(d) / dec("0.0254"))
    return c


def tau_terms(p1: float, p2: float) -> tuple[mpf, mpf]:
    """Return u = 1 - p2/p1 and t = ln(p2/p1)."""
    u = (m(p1) - m(p2)) / m(p1)
    return u, mp.log1p(-u)


def o_orifice(name: str, a: Args) -> mpf:
    """Route O of the orifice functions."""
    d, d_o = a[0], a[1]
    b = m(d_o) / m(d)
    if name == "orifice_coefficient":
        return rhg(d, d_o, m(a[2]), int(a[3]))
    if name == "orifice_expansibility":
        _u, t = tau_terms(a[2], a[3])
        w = -mp.expm1(t / m(a[4]))
        return 1 - (dec("0.351") + dec("0.256") * b**4 + dec("0.93") * b**8) * w
    om4 = om(d_o, d, 4)
    cb = m(a[2]) * b**2
    q = mp.sqrt(om4 + cb**2)
    if name == "orifice_pressure_loss":
        return om4 / (q + cb) ** 2 * m(a[3])
    return (om4 / ((q + cb) * cb)) ** 2


def nozzle_c(name: str, d: float, d_o: float, re: mpf) -> mpf:
    """Return the discharge coefficient of a nozzle of ISO 5167-3."""
    b = m(d_o) / m(d)
    if name == "isa_1932_nozzle_coefficient":
        return (
            dec("0.9900")
            - dec("0.2262") * b ** dec("4.1")
            - (dec("0.00175") * b**2 - dec("0.0033") * b ** dec("4.15"))
            * (10**6 / re) ** dec("1.15")
        )
    if name == "long_radius_nozzle_coefficient":
        return dec("0.9965") - dec("0.00653") * mp.sqrt(b * 10**6 / re)
    return dec("0.9858") - dec("0.196") * b ** dec("4.5")


def o_nozzle(name: str, a: Args) -> mpf:
    """Route O of the nozzle functions."""
    if name != "nozzle_expansibility":
        re = m(a[2]) if name != "venturi_nozzle_coefficient" else mpf(1)
        return nozzle_c(name, a[0], a[1], re)
    if a[2] == a[3]:
        return mpf(1)
    k = m(a[4])
    b4 = (m(a[1]) / m(a[0])) ** 4
    u, t = tau_terms(a[2], a[3])
    g = mp.exp(2 * t / k)
    w = -mp.expm1(t * (k - 1) / k)
    return mp.sqrt(k * g / (k - 1) * (om(a[1], a[0], 4) / (1 - b4 * g)) * (w / u))


METER_TAPS = {0: 0, 1: 1, 2: 2}
METER_NOZZLE = {
    3: "isa_1932_nozzle_coefficient",
    4: "long_radius_nozzle_coefficient",
    5: "venturi_nozzle_coefficient",
}


def meter_c(meter: int, d: float, d_o: float, re: mpf) -> mpf:
    """Return the discharge coefficient of a meter code at the Reynolds number re."""
    if meter in METER_TAPS:
        return rhg(d, d_o, re, METER_TAPS[meter])
    return nozzle_c(METER_NOZZLE[meter], d, d_o, re)


def flow_parts(a: Args) -> tuple[mpf, Callable[[mpf], mpf]]:
    """Return h = epsilon (pi/4) d_o^2 / sqrt(1 - b^4) and the function re(q)."""
    meter, d, d_o = int(a[0]), a[1], a[2]
    h = m(a[6]) * mp.pi / 4 * m(d_o) ** 2 / mp.sqrt(om(d_o, d, 4))

    def coefficient(q: mpf) -> mpf:
        return meter_c(meter, d, d_o, 4 * q / (mp.pi * m(d) * m(a[5])))

    return h, coefficient


def o_flow(name: str, a: Args) -> mpf:
    """Route O of the meter flow: the fixed point iteration at 60 digits."""
    h, coefficient = flow_parts(a)
    if name == "differential_pressure":
        v = m(a[3]) / (coefficient(m(a[3])) * h)
        return v**2 / (2 * m(a[4]))
    w = h * mp.sqrt(2 * m(a[3]) * m(a[4]))
    q = w
    for _ in range(1000):
        qn = w * coefficient(q)
        if abs(qn - q) <= mpf(10) ** (2 - mp.dps) * qn:
            return qn
        q = qn
    msg = f"no convergence of the oracle fixed point at {a}"
    raise ArithmeticError(msg)


GROUPS: dict[str, Callable[[str, Args], mpf]] = {}
for _n in ("cv_to_kv", "kv_to_cv", "k_to_kv", "kv_to_k", "k_to_cv", "cv_to_k"):
    GROUPS[_n] = o_valve
for _n in ("change_k_basis", "pressure_drop", "k_from_pressure_drop"):
    GROUPS[_n] = o_basis
for _n in (
    "entrance_sharp",
    "exit_normal",
    "entrance_rounded",
    "entrance_angled",
    "entrance_beveled",
    "entrance_distance",
):
    GROUPS[_n] = o_entrance
for _n in ("contraction_sudden", "contraction_rounded", "contraction_conical"):
    GROUPS[_n] = o_contraction
for _n in ("bend_rounded", "bend_miter"):
    GROUPS[_n] = o_bend
for _n in (
    "orifice_coefficient",
    "orifice_expansibility",
    "orifice_pressure_loss",
    "orifice_loss_coefficient",
):
    GROUPS[_n] = o_orifice
for _n in (
    "isa_1932_nozzle_coefficient",
    "long_radius_nozzle_coefficient",
    "venturi_nozzle_coefficient",
    "nozzle_expansibility",
):
    GROUPS[_n] = o_nozzle
for _n in ("mass_flow", "differential_pressure"):
    GROUPS[_n] = o_flow
GROUPS["expansion_sudden"] = lambda _name, a: om(a[0], a[1], 2) ** 2
GROUPS["diffuser_conical"] = lambda _name, a: o_diffuser(a)


def route_o(name: str, a: Args) -> mpf:
    """Return the route O value at 60 digits."""
    with mp.workdps(DPS_O):
        return GROUPS[name](name, a)


# ---------------------------------------------------------------- route S


def s_expansion(_name: str, a: Args) -> mpf:
    """Return the plain form of the Borda-Carnot loss."""
    b = m(a[0]) / m(a[1])
    return (1 - b**2) ** 2


def s_diffuser(_name: str, a: Args) -> mpf:
    """Return the plain form of the conical diffuser."""
    b = m(a[0]) / m(a[1])
    g, with_friction = diffuser_factor(b, m(a[2]))
    fr = m(a[3]) * (1 - b**4) / (8 * mp.sin(rad(m(a[2])) / 2))
    return g * (1 - b**2) ** 2 + (fr if with_friction else 0)


def s_entrance(name: str, a: Args) -> mpf:
    """Return the plain form of the rounded entrance (the other entrances as route O)."""
    if name != "entrance_rounded":
        return o_entrance(name, a)
    r = m(a[1]) / m(a[0])
    if r > 1:
        return dec("0.03")
    lam = 1 + dec("0.622") * (1 - dec("0.30") * mp.sqrt(r) - dec("0.70") * r) ** 4
    return dec("0.0696") * (1 - dec("0.569") * r) * lam**2 + (lam - 1) ** 2


def s_orifice(name: str, a: Args) -> mpf:
    """Return the plain forms of the orifice functions (the coefficient as route O)."""
    bo = m(a[1]) / m(a[0])
    if name == "orifice_coefficient":
        return o_orifice(name, a)
    if name == "orifice_expansibility":
        tau = m(a[3]) / m(a[2])
        poly = dec("0.351") + dec("0.256") * bo**4 + dec("0.93") * bo**8
        return 1 - poly * (1 - tau ** (1 / m(a[4])))
    c = m(a[2])
    q = mp.sqrt(1 - bo**4 * (1 - c**2))
    if name == "orifice_pressure_loss":
        return (q - c * bo**2) / (q + c * bo**2) * m(a[3])
    return (q / (c * bo**2) - 1) ** 2


def s_nozzle(name: str, a: Args) -> mpf:
    """Return the plain form of the nozzle expansibility (the coefficients as route O)."""
    if name == "nozzle_expansibility":
        return s_nozzle_expansibility(a)
    return o_nozzle(name, a)


def s_contraction(name: str, a: Args) -> mpf:
    """Return the plain form of the contractions (Rennels as published)."""
    b = m(a[1]) / m(a[0])
    poly = 1 - dec("0.215") * b**2 - dec("0.785") * b**5
    if name == "contraction_sudden":
        lam = 1 + dec("0.622") * poly
        return dec("0.0696") * (1 - b**5) * lam**2 + (lam - 1) ** 2
    if name == "contraction_rounded":
        r = m(a[2]) / m(a[1])
        lam = 1 + dec("0.622") * (1 - dec("0.30") * mp.sqrt(r) - dec("0.70") * r) ** 4 * poly
        first_term = dec("0.0696") * (1 - dec("0.569") * r) * (1 - mp.sqrt(r) * b)
        return first_term * (1 - b**5) * lam**2 + (lam - 1) ** 2
    angle = m(a[2])
    half = mp.sin(rad(angle) / 2)
    lam = 1 + dec("0.622") * (angle / 180) ** dec("0.8") * poly
    friction = m(a[3]) * (1 - b**4) / (8 * half)
    return dec("0.0696") * half * (1 - b**5) * lam**2 + (lam - 1) ** 2 + friction


def s_nozzle_expansibility(a: Args) -> mpf:
    """Return the plain form of the nozzle expansibility (ISO 5167-3 as published)."""
    if a[2] == a[3]:
        return mpf(1)
    k = m(a[4])
    b = m(a[1]) / m(a[0])
    tau = m(a[3]) / m(a[2])
    t2k = tau ** (2 / k)
    return mp.sqrt(
        k * t2k / (k - 1) * (1 - b**4) / (1 - b**4 * t2k) * (1 - tau ** ((k - 1) / k)) / (1 - tau)
    )


def s_valve(name: str, a: Args) -> mpf:
    """Return the valve values by the definitions: the flow of water at 1 bar or 1 psi."""
    rho0 = mpf(1000)
    if name in {"cv_to_kv", "kv_to_cv"}:
        gpm = 60 / dec(GALLON)
        flow_per_bar = mp.sqrt(mpf(100000) / psi())
        if name == "cv_to_kv":
            return m(a[0]) * flow_per_bar / gpm * 3600
        return m(a[0]) / 3600 * gpm / flow_per_bar
    area = mp.pi * m(a[1]) ** 2 / 4
    if name in {"k_to_kv", "k_to_cv"}:
        dp = mpf(100000) if name == "k_to_kv" else psi()
        v = mp.sqrt(2 * dp / (rho0 * m(a[0])))
        return v * area * (3600 if name == "k_to_kv" else 60 / dec(GALLON))
    if name == "kv_to_k":
        v = m(a[0]) / 3600 / area
        return 2 * mpf(100000) / (rho0 * v**2)
    v = m(a[0]) * dec(GALLON) / 60 / area
    return 2 * psi() / (rho0 * v**2)


def s_flow(name: str, a: Args) -> mpf:
    """Return the meter flow by a root solve of q - C(re(q)) w (mpmath findroot)."""
    h, coefficient = flow_parts(a)
    if name == "differential_pressure":
        f = coefficient(m(a[3])) * h
        return (m(a[3]) / f) ** 2 / (2 * m(a[4]))
    w = h * mp.sqrt(2 * m(a[3]) * m(a[4]))
    return mp.findroot(lambda q: q - w * coefficient(q), w * dec("0.6"), tol=mpf(10) ** -90)


def s_basis(name: str, a: Args) -> mpf:
    """Return the basis values by a second arrangement."""
    if name == "change_k_basis":
        v1, v2 = 1 / m(a[1]) ** 2, 1 / m(a[2]) ** 2
        return m(a[0]) * v1**2 / v2**2
    dyn = m(a[1]) * m(a[2]) ** 2 / 2
    return m(a[0]) * dyn if name == "pressure_drop" else m(a[0]) / dyn


S_GROUPS: dict[str, Callable[[str, Args], mpf]] = {}
for _n, _f in GROUPS.items():
    S_GROUPS[_n] = {
        o_valve: s_valve,
        o_basis: s_basis,
        o_flow: s_flow,
        o_entrance: s_entrance,
        o_contraction: s_contraction,
        o_bend: o_bend,
        o_orifice: s_orifice,
        o_nozzle: s_nozzle,
    }.get(_f, _f)
S_GROUPS["expansion_sudden"] = s_expansion
S_GROUPS["diffuser_conical"] = s_diffuser


def route_s(name: str, a: Args) -> mpf:
    """Return the route S value at 100 digits."""
    with mp.workdps(DPS_S):
        return S_GROUPS[name](name, a)
