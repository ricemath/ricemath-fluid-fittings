"""Generate the scope inventory and seam probes from repository formulas.

Run: python3 tools/oracle/gen_uncertainty_scope.py
Requires mpmath; no fluids source or accuracy fixture is read or changed.
"""

import re
from collections.abc import Callable
from functools import partial
from pathlib import Path
from typing import Protocol, Self

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
M = mp.mpf

DOMAINS = {
    "cv_to_kv": "cv > 0",
    "kv_to_cv": "kv > 0",
    "k_to_kv": "k, d > 0",
    "kv_to_k": "kv, d > 0",
    "k_to_cv": "k, d > 0",
    "cv_to_k": "cv, d > 0",
    "change_k_basis": "k1 >= 0; d1, d2 > 0",
    "pressure_drop": "k >= 0; rho > 0; v any finite real",
    "k_from_pressure_drop": "dp >= 0; rho > 0; v != 0",
    "expansion_sudden": "0 < d1 <= d2",
    "entrance_rounded": "d > 0; rc >= 0",
    "entrance_angled": "0 < angle <= 90",
    "entrance_beveled": "d > 0; l >= 0; 0 <= angle <= 90",
    "entrance_beveled_orifice": "0 < d_o <= d; l >= 0; 0 <= angle <= 90",
    "entrance_distance": "d > 0; t >= 0",
    "contraction_sudden": "0 < d2 <= d1",
    "contraction_rounded": "0 < d2 <= d1; 0 <= rc <= d2",
    "contraction_conical": "0 < d2 <= d1; 0 < angle <= 180; fd >= 0",
    "contraction_beveled": "0 < d2 <= d1; l >= 0; 0 < angle < 180",
    "diffuser_conical": "0 < d1 <= d2; 0 < angle <= 180; fd >= 0",
    "diffuser_curved": "0 < d1 <= d2; l >= 0",
    "diffuser_pipe_reducer": "0 < d1 < d2; l > 0; fd1, fd2 >= 0",
    "bend_rounded": "d, rc > 0; 0 < angle <= 180; fd >= 0",
    "bend_miter": "0 < angle <= 180",
    "orifice_coefficient": "0 < d_o < d; re_d > 0; taps enum fixed",
    "orifice_expansibility": "0 < d_o <= d; 0 < p2 <= p1; kappa > 0",
    "orifice_pressure_loss": "0 < d_o <= d; c > 0; dp >= 0",
    "orifice_loss_coefficient": "0 < d_o <= d; c > 0",
    "orifice_quarter_circle_coefficient": "0 < d_o < d",
    "orifice_coefficient_from_loss": "0 < d_o < d; k > 0",
    "isa_1932_nozzle_coefficient": "0 < d_o < d; re_d > 0",
    "long_radius_nozzle_coefficient": "0 < d_o < d; re_d > 0",
    "venturi_nozzle_coefficient": "0 < d_o < d",
    "nozzle_expansibility": "0 < d_o < d; 0 < p2 <= p1; kappa > 1",
    "mass_flow": "0 < d_o < d; dp, rho, mu > 0; 0 < epsilon <= 1; meter fixed",
    "differential_pressure": "0 < d_o < d; qm, rho, mu > 0; 0 < epsilon <= 1; meter fixed",
}
SEAMS = {
    "entrance_rounded": "E1; rc=0 has a one-sided singular slope",
    "entrance_distance": "E2",
    "diffuser_conical": "D1-D6 (angles 20, 60; beta=0.5)",
    "orifice_coefficient": "O1-O3; discrete taps are fixed, not uncertain",
    "nozzle_expansibility": "N1: equal-pressure removable limit",
    "contraction_beveled": "C1: equal-diameter shortcut; one-sided boundary jump",
    "mass_flow": "F1: inherits O1-O3 for an orifice; fixed-point stopping surface",
    "differential_pressure": "F2: inherits O1-O3 for an orifice",
}


class Real(Protocol):
    """Arithmetic used by the oracle's dynamically constructed mpmath scalars."""

    def __add__(self, other: object) -> Self: ...
    def __radd__(self, other: object) -> Self: ...
    def __sub__(self, other: object) -> Self: ...
    def __rsub__(self, other: object) -> Self: ...
    def __mul__(self, other: object) -> Self: ...
    def __rmul__(self, other: object) -> Self: ...
    def __truediv__(self, other: object) -> Self: ...
    def __rtruediv__(self, other: object) -> Self: ...
    def __pow__(self, other: object) -> Self: ...


def rounded(r: Real) -> Real:
    """Evaluate the rounded entrance branch at a radius ratio."""
    s = M("0.30") * (1 - mp.sqrt(r)) + M("0.70") * (1 - r)
    l1 = M("0.622") * s**4
    return M("0.0696") * (1 - M("0.569") * r) * (1 + l1) ** 2 + l1**2


def diffuser(a: Real, b: Real, branch: int) -> Real:
    """Evaluate one conical diffuser branch from src/diffuser.rs."""
    h = a * mp.pi / 360
    e = (1 - b**2) ** 2
    fr = M("0.02") * (1 - b**4) / (8 * mp.sin(h))
    if branch == 1:
        return M("8.30") * mp.tan(h) ** M("1.75") * e + fr
    if branch in {2, 3}:
        g = M("1.366") * mp.sqrt(mp.sin((a - 15) * mp.pi / 90)) - M("0.170")
        if branch == 2:
            g -= M("3.28") * (M("0.0625") - b**4) * mp.sqrt((a - 20) / 40)
        return g * e + fr
    root = mp.sqrt((a - 60) / 120)
    if branch == 4:
        g = M("1.205") - M("3.28") * (M("0.0625") - b**4) - M("12.8") * b**6 * root
    else:
        g = M("1.205") - M("0.20") * root
    return g * e


def beveled_limit(b: Real) -> Real:
    """Cancel the equal-diameter factor before evaluating the left branch."""
    h = mp.pi / 8
    cb_factor = M("0.2") * mp.tan(h)
    power = M("0.25") ** M("0.8")
    m_factor = M("0.215") * (1 + b) + M("0.785") * sum(b**i for i in range(5))
    l1 = M("0.622") * ((1 - b) + cb_factor * (power - 1)) * m_factor
    lead_factor = M("0.0696") * ((1 - b) + cb_factor * (mp.sin(h) - 1))
    return lead_factor * sum(b**i for i in range(5)) * (1 + l1) ** 2 + l1**2


def seam_row(
    name: str,
    coordinate: str,
    branches: tuple[Callable, Callable, str],
    *,
    sigma: str = "0.01",
    slopes: tuple | None = None,
) -> str:
    """Return a seam row, using analytic branch extension derivatives."""
    left, right, point = branches
    at = M(point)
    step = right(at) - left(at)
    dl, dr = slopes or (mp.diff(left, at), mp.diff(right, at))
    result = "corner" if abs(step) <= M("0.01") * M(sigma) else "jump"
    nums = [str(mp.nstr(x, 14)) if not isinstance(x, str) else x for x in (step, dl, dr)]
    return f"| {name} | {coordinate} | {' | '.join(nums)} | {sigma} | {result} |"


def tap_terms(d: Real) -> Real:
    """Diameter-dependent flange tap terms at beta=0.5 and Re=100000."""
    beta = M("0.5")
    a_term = (19000 * beta / M("100000")) ** M("0.8")
    length = M("0.0254") / d
    m2 = 2 * length / (1 - beta)
    return (M("0.043") + M("0.080") * mp.exp(-10 * length) - M("0.123") * mp.exp(-7 * length)) * (
        1 - M("0.11") * a_term
    ) * beta**4 / (1 - beta**4) - M("0.031") * (m2 - M("0.8") * m2 ** M("1.1")) * beta ** M("1.3")


def coefficient(d: Real, re_d: Real, taps: str, *, lower: bool) -> Real:
    """Evaluate either diameter branch at fixed beta=0.5."""
    b = M("0.5")
    l1, l2 = {
        "Corner": (M(0), M(0)),
        "DAndHalfD": (M(1), M("0.47")),
        "Flange": (M("0.0254") / d, M("0.0254") / d),
    }[taps]
    a = (19000 * b / re_d) ** M("0.8")
    m2 = 2 * l2 / (1 - b)
    c = M("0.5961") + M("0.0261") * b**2 - M("0.216") * b**8
    c += M("0.000521") * (10**6 * b / re_d) ** M("0.7")
    c += (M("0.0188") + M("0.0063") * a) * b ** M("3.5") * (10**6 / re_d) ** M("0.3")
    c += (
        (M("0.043") + M("0.080") * mp.exp(-10 * l1) - M("0.123") * mp.exp(-7 * l1))
        * (1 - M("0.11") * a)
        * b**4
        / (1 - b**4)
    )
    c -= M("0.031") * (m2 - M("0.8") * m2 ** M("1.1")) * b ** M("1.3")
    if lower:
        c += M("0.011") * (M("0.75") - b) * (M("2.8") - d / M("0.0254"))
    return c


def flow_probes() -> list[str]:
    """Differentiate the implicit flow and direct pressure formulas on both sides."""
    rows = []
    d = M("0.07112")
    rho, mu, epsilon = M("998"), M("0.001"), M("0.99")
    h = epsilon * mp.pi * (d / 2) ** 2 / (4 * mp.sqrt(1 - M("0.5") ** 4))
    w = h * mp.sqrt(2 * 1000 * rho)
    for taps in ("Corner", "DAndHalfD", "Flange"):

        def residual(q: Real, *, taps: str = taps) -> Real:
            """Implicit coefficient equation at the seam."""
            return q - w * coefficient(d, 4 * q / (mp.pi * d * mu), taps, lower=False)

        q = mp.findroot(residual, (M("0.5"), M("2")))
        flow_slopes, pressure_slopes = [], []
        for lower in (True, False):
            cfun = partial(coefficient, taps=taps, lower=lower)
            re_q = 4 * q / (mp.pi * d * mu)
            c = cfun(d, re_q)
            cd = mp.diff(lambda x, cfun=cfun, re_q=re_q: cfun(x, re_q), d)
            cr = mp.diff(lambda re_d, cfun=cfun: cfun(d, re_d), re_q)
            flow_slopes.append((2 * w * c / d + w * (cd - cr * re_q / d)) / (1 - w * cr * re_q / q))
            re_p = 4 / (mp.pi * d * mu)
            c = cfun(d, re_p)
            cd = mp.diff(lambda x, cfun=cfun, re_p=re_p: cfun(x, re_p), d)
            cr = mp.diff(lambda re_d, cfun=cfun: cfun(d, re_d), re_p)
            pressure = 1 / (2 * rho * (c * h) ** 2)
            pressure_slopes.append(pressure * (-2 * (cd - cr * re_p / d) / c - 4 / d))
        for label, slopes, sigma, fixed in (
            ("F1", flow_slopes, "0.01", "dp=1000 Pa"),
            ("F2", pressure_slopes, "10", "qm=1 kg/s"),
        ):
            rows.append(
                seam_row(
                    label,
                    f"d=0.07112 m; beta=0.5; {taps}; {fixed}",
                    (lambda _: M(0), lambda _: M(0), "0.07112"),
                    sigma=sigma,
                    slopes=tuple(slopes),
                )
            )
    return rows


def inventory() -> str:
    """Build the inventory from public declarations."""
    rows = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        for name in re.findall(r"^pub fn (\w+)", path.read_text(), re.MULTILINE):
            if name in {"entrance_sharp", "exit_normal"}:
                category, domain, seam = (
                    "out of scope",
                    "constant helper; takes no real input",
                    "none",
                )
            elif name.endswith("_batch") or name == "batch_kernel":
                category, domain, seam = (
                    "out of scope",
                    "batch slice API or dispatch helper",
                    "scalar seams apply per lane",
                )
            else:
                category, domain = "in scope", DOMAINS[name]
                seam = SEAMS.get(
                    name, "none inside domain; domain endpoints remain validation boundaries"
                )
            rows.append(
                f"| `{name}` | {category} | {domain} | {seam} | `{path.relative_to(ROOT)}` |"
            )
    trait = (ROOT / "src/float.rs").read_text().split("macro_rules!")[0]
    rows.extend(
        f"| `Float::{name}` | out of scope | arithmetic/conversion helper of sealed trait"
        " | none | `src/float.rs` |"
        for name in re.findall(r"^    fn (\w+)", trait, re.MULTILINE)
    )
    return "\n".join(rows)


def probes() -> str:
    """Calculate independent 50-digit seam probes."""
    probes = [
        seam_row("E1", "rc/d=1", (rounded, lambda _: M("0.03"), "1")),
        seam_row(
            "E2",
            "t/d=0.05",
            (lambda r: M("1.12") - 22 * r + 216 * r * r + 80 * r**3, lambda _: M("0.57"), "0.05"),
        ),
    ]
    for b, low, mid, high in (("0.4", 2, 2, 4), ("0.7", 3, 3, 5)):
        beta = M(b)
        left20 = partial(diffuser, b=beta, branch=1)
        right20 = partial(diffuser, b=beta, branch=mid)
        left60 = partial(diffuser, b=beta, branch=low)
        right60 = partial(diffuser, b=beta, branch=high)
        probes.extend(
            (
                seam_row(
                    f"D{len(probes) - 1}",
                    f"angle=20 deg; beta={b}; fd=0.02",
                    (left20, right20, "20"),
                    slopes=(
                        mp.diff(left20, 20),
                        "-infinity" if b == "0.4" else mp.diff(right20, 20),
                    ),
                ),
                seam_row(
                    f"D{len(probes)}",
                    f"angle=60 deg; beta={b}; fd=0.02",
                    (left60, right60, "60"),
                    slopes=(mp.diff(left60, 60), "-infinity"),
                ),
            )
        )
    for a, low, high in (("40", 2, 3), ("90", 4, 5)):
        angle = M(a)
        probes.append(
            seam_row(
                f"D{len(probes) - 1}",
                f"beta=0.5; angle={a} deg; fd=0.02",
                (
                    lambda b, angle=angle, low=low: diffuser(angle, b, low),
                    lambda b, angle=angle, high=high: diffuser(angle, b, high),
                    "0.5",
                ),
            )
        )
    for label in ("Corner", "DAndHalfD", "Flange"):
        beta = M("0.5")
        tap_slope = mp.diff(tap_terms, M("0.07112")) if label == "Flange" else M(0)
        correction = -M("0.011") * (M("0.75") - beta) / M("0.0254")
        probes.append(
            seam_row(
                f"O{len(probes) - 7}",
                f"d=0.07112 m; beta=0.5; Re=100000; {label}",
                (lambda _: M(0), lambda _: M(0), "0.07112"),
                sigma="0.001",
                slopes=(tap_slope + correction, tap_slope),
            )
        )
    beta, kappa = M("0.5"), M("1.4")
    pressure_slope = (3 * kappa - 1) / (4 * kappa) + beta**4 / (kappa * (1 - beta**4))
    probes.extend(
        (
            seam_row(
                "N1",
                "tau=p2/p1=1; beta=0.5; kappa=1.4",
                (lambda _: M(1), lambda _: M(1), "1"),
                sigma="0.001",
                slopes=(pressure_slope, "outside domain"),
            ),
            seam_row(
                "C1",
                "beta=d2/d1=1; d1=1; l=0.1; angle=45 deg",
                (beveled_limit, lambda _: M(0), "1"),
                slopes=(mp.diff(beveled_limit, 1), "outside domain"),
            ),
        )
    )
    return "\n".join([*probes, *flow_probes()])


with mp.workdps(50):
    INVENTORY, PROBES = inventory(), probes()
HEADER = """# Uncertainty scope of the plain API

This inventory describes possible uncertain-number wrappers. The plain API remains unchanged.
All numeric arguments must be finite; every returned number must be finite or the call returns
an error. Angles are degrees; meter diameters are metres. Other lengths use one common unit.
The limits below are checked domains, not guarantees of empirical correlation accuracy.
The recalled correlation validity ranges remain in the module documentation.

Generated by `python3 tools/oracle/gen_uncertainty_scope.py` from the public declarations
and formulas in `src/`. Public Float methods are listed as helpers. No public integer,
array, callback or SIMD-only numerical API exists beyond the listed batch functions;
SIMD kernels are private. C numeric wrappers (both precisions) inherit the scalar scope
and domains; C error, version and pointer-detail helpers are out of scope.
The actual C header is `capi/include/ricemath_fluidfittings.h`.

| Function | Decision | Input limits or exclusion reason | Seams | Source |
|---|---|---|---|---|
"""
NOTES = """

## Seam measurements

The following numbers use mpmath at 50 decimal digits (version VERSION).
A step is right-branch value minus left-branch value at the seam, using exact decimal
coefficients from the Rust formulas. Slopes are partial derivatives with respect to the
named coordinate, holding the stated dimensionless quantities fixed. Thus the orifice
probe varies d_o with d to keep beta fixed. These probes are representative slices, not
bounds for every possible input. The diffuser step and slopes depend on beta and fd;
the generator retains those parameters explicitly. No empirical constant table is used.

Classification uses abs(step) <= 0.01 * typical output std_dev for a corner, otherwise
a jump. The illustrative std_dev is 0.01 for K and 0.001 for discharge/expansibility
coefficients. They are caller assumptions, not measured accuracy or universal guarantees.
For a different std_dev the caller must reclassify; E1, for example, changes classification
when std_dev is below 0.00024. A zero-step smooth join is included in the corner category.
Infinity denotes a one-sided square-root slope, so finite-variance linear propagation
cannot safely cross that coordinate even if its step is small.

| Seam | Coordinate and fixed inputs | Step | Left slope | Right slope | Typical std_dev | Result |
|---|---|---|---|---|---|---|
"""
TAIL = """

E1 uses the formula up to rc/d=1 and the constant clamp above it. E2 uses the cubic
up to t/d=0.05 and 0.57 above it. D1-D4 compare the angle branches at beta 0.4 and 0.7;
D5-D6 compare the beta branches at angles 40 and 90. At angle 20 and beta <= 0.5 the
right slope diverges except at beta=0.5. At angle 60 the right slope diverges for all
positive beta. At beta=1 the geometric factor vanishes; intersections need a directional
analysis rather than reusing a nondegenerate probe. O1-O3 cover all three tap choices.
Changing a tap or meter enum is a discrete model change, not a numerical derivative.

N1 is a one-sided domain endpoint: the equal-pressure shortcut returns exactly 1,
with the listed limiting slope from below. No values above p2/p1=1 are accepted.
C1 compares the left limit with the explicit equality value 0. There is no valid right
neighbour. Its discontinuity depends on length and angle; for l=0 the step vanishes.
It must be treated as a boundary jump rather than smoothing the existing plain behavior.

The F1/F2 probes additionally fix rho=998 kg/m^3, mu=0.001 Pa s and epsilon=0.99.
Their typical output std_dev is 0.01 kg/s for flow and 10 Pa for pressure.

F1: for each fixed meter, mass_flow inherits the coefficient formula and its seams.
For orifices O1-O3 propagate through Re=4q/(pi*d*mu). If q=W*C(d,Re), implicit
slopes satisfy dq/dx=(W_x*C+W*C_x)/(1-W*C_Re*Re/q), including the explicit d
contribution in C_x. At O1-O3 the step is zero; left and right slopes differ by this
implicit factor. Their magnitudes depend on rho, mu, dp and geometry, so no universal
numeric slope exists. The fixed-point stop at 4*epsilon*q and the 100-step cap are
algorithmic seams: adjacent floating inputs can change iteration count or return
NoConvergence. They have no real-valued two-sided slope; wrappers must propagate errors.

F2: differential_pressure inherits O1-O3 at fixed beta, qm, rho, mu and epsilon.
Its step is zero. With P=qm^2/(2*rho*(C*h)^2), each side has slope
P_x=P*(-2*C_x/C-2*h_x/h), including the Re change with d. A derivative must use
that caller's inputs. For nozzle meters F1/F2 have no interior formula branches.

Other listed functions have a single formula throughout their interior domain. Domain
endpoints are one-sided, and invalid inputs have no numerical slopes. Fractional powers
can give singular endpoint slopes (notably rc=0 in rounded entrances/contractions,
l=0 or angle=0 in beveled entrances, and angle approaching 0 for bends/cones).
No table-row changes exist in these formulas. Finite-type overflow, underflow, validation,
and rounding are representation boundaries rather than new empirical regimes.

## Technical notes

The compatibility test compares this table with declarations recursively read from src/,
including Float helpers and batch functions. The seam generator uses independent mpmath
expressions transcribed from those repository formulas, not crate result calls.
Source: repository module formulas; locator: the module paths in the table; read: direct.
External books and standards were not read. The scope table does not claim their accuracy.

## Release notes

Added an inventory for uncertainty planning; no library source or plain behavior changed.
"""
(ROOT / "docs/uncertainty-scope.md").write_text(
    HEADER + INVENTORY + NOTES.replace("VERSION", mp.__version__) + PROBES + TAIL,
    encoding="utf-8",
)
