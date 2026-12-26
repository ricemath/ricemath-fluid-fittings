"""Write the fixtures of ricemath-fluid-fittings and the MANIFEST.

Run from the repository root with the Python of the oracle packages (mpmath, numpy, fluids):

    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv (f64), tests/fixtures/values_f32.tsv (f32) and
tests/fixtures/MANIFEST. Stops (exit 1) when routes O and S differ, when the float mirror
and the oracle differ on whether a value exists, when a mirror value of 0 is not exact, or
when the rows of a function do not reject the plain form of a stable method.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import itertools
import math
import platform
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import TYPE_CHECKING

import fluids
import fluids.core
import fluids.fittings as ff
import fluids.flow_meter as fm
import fluids.numerics as fn
import mpmath
import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Sequence
    from types import ModuleType

VERSION = "1.0"
HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
S_TOL = mpmath.mpf(10) ** -45
K_FLOOR = 16
X_DROP = 1e-9
COLUMNS = ["function", "a1", "a2", "a3", "a4", "a5", "a6", "a7"]
COLUMNS += ["error", "o", "scale", "k", "x", "mono", "group"]


class GeneratorError(RuntimeError):
    """A check of the generator failed."""


def load(name: str) -> ModuleType:
    """Import a module of this folder (python -I does not put the folder on the path)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise GeneratorError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")

# ---------------------------------------------------------------------------- grids

NEAR = [1e-6, 0.1, 0.25, 0.5, 0.7, 0.9, 0.99, 1 - 2.0**-10, 1 - 2.0**-20, 1 - 2.0**-40, 1.0]
CV = [1e-4, 0.01, 0.5, 1.0, 2.5, 10.0, 123.4, 1e3, 1e5]
KS = [1e-3, 0.05, 0.3, 1.0, 2.5, 10.0, 100.0, 1e4]
DS = [1e-3, 0.0127, 0.05, 0.1, 0.3048, 1.0, 2.5]
TAU = [0.5, 0.75, 0.9, 0.99, 1 - 1e-6, 1 - 1e-10, 1.0]
FLUIDS = [(1.2, 1.8e-5, 0.98), (998.0, 1e-3, 1.0)]


def prod(*axes: Iterable[float]) -> list[tuple[float, ...]]:
    """Return the product of the axes (the last axis is the sweep, innermost)."""
    return list(itertools.product(*axes))


def grid_valve() -> dict[str, list[tuple[float, ...]]]:
    """Return the grids of the valve conversions."""
    return {
        "cv_to_kv": [(v,) for v in CV],
        "kv_to_cv": [(v,) for v in CV],
        "k_to_kv": [(k, d) for d in DS for k in KS],
        "kv_to_k": [(k, d) for d in DS for k in CV],
        "k_to_cv": [(k, d) for d in DS for k in KS],
        "cv_to_k": [(k, d) for d in DS for k in CV],
        "change_k_basis": prod([0.0, 0.1, 1.0, 25.0], [0.025, 0.1, 0.3], [0.05, 0.1, 0.5, 2.0]),
        "pressure_drop": prod([0.0, 0.5, 2.7], [1.2, 998.2], [-3.0, 0.0, 0.7, 12.5]),
        "k_from_pressure_drop": [
            (dp, rho, v) for rho in [1.2, 998.2] for v in [-3.0, 0.7, 12.5] for dp in [0, 15, 1e5]
        ],
    }


def grid_fittings() -> dict[str, list[tuple[float, ...]]]:
    """Return the grids of the fittings."""
    rounded_b = [0.1, 0.3, 0.5, 0.8, 0.95, 1 - 2.0**-20, 1.0]
    return {
        "expansion_sudden": [(b * d2, d2) for d2 in [1.0, 0.05, 3.0] for b in NEAR],
        "entrance_sharp": [()],
        "exit_normal": [()],
        "entrance_rounded": [
            (d, r * d)
            for d in [0.05, 1.0]
            for r in [0, 1e-4, 0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 0.9, 0.99, 1.0, 1.5, 3.0]
        ],
        "entrance_angled": [(a,) for a in [1.0, 10.0, 30.0, 45.0, 60.0, 75.0, 89.0, 90.0]],
        "entrance_beveled": [
            (d, x * d, a)
            for d in [1.0, 0.1]
            for x in [0, 0.01, 0.05, 0.1, 0.25, 0.5, 1.0, 2.0]
            for a in [0.0, 10.0, 30.0, 45.0, 60.0, 75.0, 90.0]
        ],
        "entrance_distance": [
            (d, r * d)
            for d in [0.05, 1.0]
            for r in [0, 0.001, 0.01, 0.02, 0.03, 0.04, 0.05, 0.051, 0.1, 1.0]
        ],
        "contraction_sudden": [(d1, b * d1) for d1 in [1.0, 0.2] for b in NEAR],
        "contraction_rounded": [
            (1.0, b, r * b) for b in rounded_b for r in [0, 0.01, 0.05, 0.1, 0.3, 0.6, 1.0]
        ],
        "contraction_conical": [
            (1.0, b, a, fd)
            for b in [0.1, 0.3, 0.5, 0.8, 1 - 2.0**-20, 1.0]
            for fd in [0.0, 0.02]
            for a in [1.0, 10.0, 30.0, 60.0, 90.0, 120.0, 150.0, 180.0]
        ],
        "diffuser_conical": [
            (b, 1.0, a, fd)
            for b in [0.1, 0.3, 0.45, 0.5, 0.7, 0.9, 1 - 2.0**-20, 1 - 2.0**-40, 1.0]
            for fd in [0.0, 0.018]
            for a in [1.0, 5.0, 10.0, 20.0, 25.0, 40.0, 60.0, 61.0, 90.0, 120.0, 180.0]
        ],
        "bend_rounded": [
            (d, r, a, fd)
            for d, fds in [(1.0, [0.0, 0.015, 0.03]), (0.05, [0.015])]
            for fd in fds
            for r in [0.5 * d, 1.0 * d, 1.5 * d, 2.0 * d, 4.0 * d, 10.0 * d]
            for a in [1.0, 15.0, 30.0, 45.0, 60.0, 90.0, 135.0, 180.0]
        ],
        "bend_miter": [
            (a,) for a in [1.0, 15.0, 22.5, 30.0, 45.0, 60.0, 90.0, 120.0, 150.0, 180.0]
        ],
    }


def grid_meters() -> dict[str, list[tuple[float, ...]]]:
    """Return the grids of the meters."""
    pr = 1e5
    return {
        "orifice_coefficient": [
            (d, b * d, re, taps)
            for taps in [0, 1, 2]
            for d in [0.05, 0.07, 0.1, 0.3, 1.0]
            for b in [0.1, 0.2, 0.4, 0.5, 0.6, 0.75]
            for re in [1e2, 5e3, 2e4, 1e5, 1e6, 1e7]
        ],
        "orifice_expansibility": [
            (0.1, b * 0.1, pr, t * pr, k)
            for b in [0.2, 0.5, 0.75, 1.0]
            for k in [1.1, 1.4, 1.67]
            for t in TAU
        ],
        "orifice_pressure_loss": [
            (0.1, b * 0.1, c, dp)
            for b in [0.2, 0.5, 0.75, 1 - 2.0**-20, 1.0]
            for c in [0.6, 0.62, 0.99, 1.0]
            for dp in [0.0, 1e3, 5e4]
        ],
        "orifice_loss_coefficient": [
            (0.1, b * 0.1, c)
            for b in [0.2, 0.5, 0.75, 1 - 2.0**-20, 1.0]
            for c in [0.6, 0.62, 0.99, 1.0]
        ],
        "isa_1932_nozzle_coefficient": prod(
            [0.05, 0.1, 0.5], [0.3, 0.5, 0.65, 0.8], [2e4, 1e5, 1e6, 1e7]
        ),
        "long_radius_nozzle_coefficient": prod(
            [0.05, 0.1, 0.5], [0.2, 0.4, 0.6, 0.8], [1e4, 1e5, 1e6, 1e7]
        ),
        "venturi_nozzle_coefficient": prod([0.065, 0.1, 0.5], [0.316, 0.4, 0.5, 0.6, 0.775]),
        "nozzle_expansibility": [
            (0.1, b * 0.1, pr, t * pr, k)
            for b in [0.2, 0.5, 0.8]
            for k in [1.1, 1.4, 1.67]
            for t in TAU
        ],
        "mass_flow": [
            (meter, d, b * d, dp, rho, mu, eps)
            for meter in range(6)
            for rho, mu, eps in FLUIDS
            for d in [0.05, 0.1, 0.3]
            for b in [0.3, 0.5, 0.7]
            for dp in [100.0, 1e4, 1e5]
        ],
        "differential_pressure": [
            (meter, 0.1, b * 0.1, qm, rho, mu, eps)
            for meter in range(6)
            for rho, mu, eps in FLUIDS
            for b in [0.3, 0.5, 0.7]
            for qm in [0.05, 0.5, 5.0, 50.0]
        ],
    }


def nozzle_args(a: tuple[float, ...]) -> tuple[float, ...]:
    """Return the nozzle coefficient arguments with d_o = b d (the grid gives b)."""
    return (a[0], a[1] * a[0], *a[2:])


GRIDS = grid_valve() | grid_fittings() | grid_meters()
for _name in (
    "isa_1932_nozzle_coefficient",
    "long_radius_nozzle_coefficient",
    "venturi_nozzle_coefficient",
):
    GRIDS[_name] = [nozzle_args(a) for a in GRIDS[_name]]

# The argument that a group sweeps (the innermost loop of the grid); the others fix the group.
SWEEP = {name: (len(rows[0]) - 1 if rows[0] else -1) for name, rows in GRIDS.items()}
SWEEP |= {"k_to_kv": 0, "kv_to_k": 0, "k_to_cv": 0, "cv_to_k": 0}
SWEEP |= {"expansion_sudden": 0, "contraction_sudden": 1, "entrance_rounded": 1}
SWEEP |= {"entrance_distance": 1, "contraction_rounded": 2, "contraction_conical": 2}
SWEEP |= {"diffuser_conical": 2, "bend_rounded": 2, "orifice_coefficient": 2}
SWEEP |= {"orifice_expansibility": 3, "orifice_pressure_loss": 3, "nozzle_expansibility": 3}
SWEEP |= {"mass_flow": 3, "differential_pressure": 3}

# Error rows: arguments that break one input rule each, from the first value row.
BAD = [math.nan, math.inf, -math.inf, 0.0, -1.0]
EXTRA_ERRORS: dict[str, list[tuple[float, ...]]] = {
    "expansion_sudden": [(2.0, 1.0)],
    "contraction_sudden": [(1.0, 2.0)],
    "contraction_rounded": [(1.0, 0.5, 0.75), (0.5, 1.0, 0.1)],
    "contraction_conical": [(1.0, 0.5, 181.0, 0.02), (1.0, 0.5, 0.0, 0.02)],
    "diffuser_conical": [(0.5, 1.0, 181.0, 0.0), (2.0, 1.0, 30.0, 0.0)],
    "entrance_angled": [(0.0,), (91.0,)],
    "entrance_beveled": [(1.0, 0.1, 95.0), (1.0, 0.1, -1.0)],
    "bend_rounded": [(1.0, 1.0, 0.0, 0.02), (1.0, 1.0, 190.0, 0.02)],
    "bend_miter": [(0.0,), (181.0,)],
    "k_from_pressure_drop": [(10.0, 1.0, 0.0)],
    "orifice_coefficient": [(0.1, 0.1, 1e5, 0), (0.1, 0.2, 1e5, 1)],
    "orifice_expansibility": [(0.1, 0.05, 1e5, 2e5, 1.4)],
    "nozzle_expansibility": [(0.1, 0.05, 1e5, 9e4, 1.0), (0.1, 0.1, 1e5, 9e4, 1.4)],
    "isa_1932_nozzle_coefficient": [(0.1, 0.1, 1e5)],
    "venturi_nozzle_coefficient": [(0.1, 0.1)],
    "mass_flow": [(0, 0.1, 0.05, 1e4, 998.0, 1e-3, 1.5), (3, 0.1, 0.1, 1e4, 998.0, 1e-3, 1.0)],
    "differential_pressure": [(4, 0.1, 0.05, 1.0, 998.0, 1e-3, 0.0)],
}
CODE_ARGS = {"orifice_coefficient": {3}, "mass_flow": {0}, "differential_pressure": {0}}


def error_rows(name: str) -> list[tuple[float, ...]]:
    """Return argument tuples that break the input rules of a function."""
    rows = GRIDS[name]
    if not rows[0]:
        return []
    base = next(a for a in rows if F.check(name, a) is None)
    out = []
    for i in range(len(base)):
        if i in CODE_ARGS.get(name, set()):
            continue
        for v in BAD:
            a = (*base[:i], v, *base[i + 1 :])
            if F.check(name, a) is not None:
                out.append(a)
    return out + EXTRA_ERRORS.get(name, [])


# ---------------------------------------------------------------------------- route X


def meter_name(code: int) -> tuple[str, str | None]:
    """Return the fluids meter type and taps of a meter code."""
    if code <= 2:
        return "ISO 5167 orifice", ["corner", "flange", "D"][code]
    return ["ISA 1932 nozzle", "long radius nozzle", "venturi nozzle"][code - 3], None


def x_flow(name: str, a: Sequence[float], o: float) -> float:
    """Return the fluids value of a meter flow (the solver with epsilon given)."""
    kind, taps = meter_name(int(a[0]))
    p1 = 1e7 if name == "mass_flow" else 2 * o + 1e5
    common = {"D": a[1], "D2": a[2], "rho": a[4], "mu": a[5], "k": 1.4, "P1": p1}
    common |= {"meter_type": kind, "taps": taps, "epsilon_specified": a[6]}
    if name == "mass_flow":
        return fm.differential_pressure_meter_solver(P2=p1 - a[3], **common)
    return p1 - fm.differential_pressure_meter_solver(m=a[3], **common)


def re_mass(a: Sequence[float]) -> float:
    """Return the mass flow that gives the Reynolds number a[2] with rho = mu = 1."""
    return a[2] * math.pi * a[0] / 4


TAPS = ["corner", "flange", "D"]
XF: dict[str, Callable[[Sequence[float]], float]] = {
    "cv_to_kv": lambda a: ff.Cv_to_Kv(a[0]),
    "kv_to_cv": lambda a: ff.Kv_to_Cv(a[0]),
    "k_to_kv": lambda a: ff.K_to_Kv(*a),
    "kv_to_k": lambda a: ff.Kv_to_K(*a),
    "k_to_cv": lambda a: ff.K_to_Cv(*a),
    "cv_to_k": lambda a: ff.Cv_to_K(*a),
    "change_k_basis": lambda a: ff.change_K_basis(*a),
    "pressure_drop": lambda a: fluids.core.dP_from_K(*a),
    "expansion_sudden": lambda a: ff.diffuser_sharp(*a),
    "entrance_sharp": lambda _a: ff.entrance_sharp(),
    "exit_normal": lambda _a: ff.exit_normal(),
    "entrance_rounded": lambda a: ff.entrance_rounded(*a),
    "entrance_angled": lambda a: ff.entrance_angled(*a),
    "entrance_beveled": lambda a: ff.entrance_beveled(*a),
    "entrance_distance": lambda a: ff.entrance_distance(*a),
    "contraction_sudden": lambda a: ff.contraction_sharp(*a),
    "contraction_rounded": lambda a: ff.contraction_round(*a),
    "contraction_conical": lambda a: ff.contraction_conical(a[0], a[1], fd=a[3], angle=a[2]),
    "diffuser_conical": lambda a: ff.diffuser_conical(a[0], a[1], angle=a[2], fd=a[3]),
    "bend_rounded": lambda a: ff.bend_rounded(a[0], a[2], fd=a[3], rc=a[1]),
    "bend_miter": lambda a: ff.bend_miter(a[0]),
    "orifice_coefficient": lambda a: fm.C_Reader_Harris_Gallagher(
        a[0], a[1], 1.0, 1.0, re_mass(a), taps=TAPS[int(a[3])]
    ),
    "orifice_expansibility": lambda a: fm.orifice_expansibility(*a),
    "orifice_pressure_loss": lambda a: fm.dP_orifice(a[0], a[1], 1e5 + a[3], 1e5, a[2]),
    "orifice_loss_coefficient": lambda a: fm.discharge_coefficient_to_K(*a),
    "isa_1932_nozzle_coefficient": lambda a: fm.C_ISA_1932_nozzle(a[0], a[1], 1.0, 1.0, re_mass(a)),
    "long_radius_nozzle_coefficient": lambda a: fm.C_long_radius_nozzle(
        a[0], a[1], 1.0, 1.0, re_mass(a)
    ),
    "venturi_nozzle_coefficient": lambda a: fm.C_venturi_nozzle(*a),
    "nozzle_expansibility": lambda a: fm.nozzle_expansibility(*a),
}


def x_value(name: str, a: Sequence[float], o: float) -> float | None:
    """Return the fluids value of a row when it is within X_DROP of the oracle, else None."""
    try:
        if name in {"mass_flow", "differential_pressure"}:
            x = float(x_flow(name, a, o))
        elif name in XF:
            x = float(XF[name](a))
        else:
            return None
    except (ArithmeticError, ValueError, TypeError, fn.NotBoundedError, fn.UnconvergedError):
        return None
    if math.isfinite(x) and abs(x - o) <= X_DROP * abs(o):
        return x
    return None


# ---------------------------------------------------------------------------- rows


@dataclass
class Row:
    """One fixture row."""

    name: str
    args: tuple[float, ...]
    error: str | None = None
    o: float = 0.0
    k: int = 0
    x: float | None = None
    mirror_err: float = 0.0
    mono: str = "-"
    group: str = "-"


@dataclass
class Table:
    """The rows of one float type."""

    typ: type
    rows: list[Row] = field(default_factory=list)
    ks: dict[str, int] = field(default_factory=dict)
    naive: dict[str, int] = field(default_factory=dict)


def in_type(typ: type, a: Sequence[float]) -> tuple[float, ...]:
    """Return the arguments rounded to the type (exact values as Python floats)."""
    return tuple(float(typ(v)) for v in a)


def value_row(table: Table, name: str, a: tuple[float, ...]) -> Row:
    """Compute the oracle, route S, the mirror and route X of one value row."""
    big = float(np.finfo(table.typ).max)
    o = F.route_o(name, a)
    s = F.route_s(name, a)
    if abs(o - s) > S_TOL * abs(o) + mpmath.mpf(10) ** -90:
        msg = f"{name}{a}: routes O and S differ: {o} {s}"
        raise GeneratorError(msg)
    of = float(o)
    if abs(of) > big:
        return Row(name, a, error="NoValue")
    try:
        y = M.mirror(name, table.typ, a)
    except M.NoConvergenceError as e:
        msg = f"{name}{a}: the mirror did not converge"
        raise GeneratorError(msg) from e
    if not math.isfinite(y):
        msg = f"{name}{a}: the mirror gives {y}, the oracle {of}"
        raise GeneratorError(msg)
    eps = float(np.finfo(table.typ).eps)
    if of == 0.0:
        if y != 0.0:
            msg = f"{name}{a}: oracle 0, mirror {y}"
            raise GeneratorError(msg)
        err = 0.0
    else:
        err = float(abs(mpmath.mpf(y) - o) / (eps * abs(o)))
    return Row(name, a, o=of, x=x_value(name, a, of), mirror_err=err)


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two at least v (at least K_FLOOR)."""
    k = K_FLOOR
    while k < v:
        k *= 2
    return k


def naive_rejected(rows: list[Row], name: str, k: int) -> int:
    """Return the number of value rows on which the plain float64 form fails the bound."""
    eps = float(np.finfo(np.float64).eps)
    count = 0
    for r in rows:
        if r.error is None:
            y = M.NAIVE[name](r.args)
            if not abs(y - r.o) <= k * eps * abs(r.o):
                count += 1
    return count


def mark_mono(rows: list[Row], name: str) -> None:
    """Set the mono column of the groups whose oracle is monotonic along the sweep."""
    sweep = SWEEP[name]
    if sweep < 0:
        return
    groups: dict[str, list[Row]] = {}
    for r in rows:
        if r.error is None:
            key = name + ":" + ",".join(repr(v) for j, v in enumerate(r.args) if j != sweep)
            groups.setdefault(key, []).append(r)
    for n, (_key, members) in enumerate(sorted(groups.items())):
        steps = [b.o - a.o for a, b in itertools.pairwise(members)]
        if len(members) < 3 or all(s == 0 for s in steps):
            continue
        direction = "up" if all(s >= 0 for s in steps) else None
        direction = "down" if all(s <= 0 for s in steps) else direction
        if direction is None:
            continue
        for r in members:
            r.mono, r.group = direction, f"{name}.{n}"


def build(typ: type, log: Callable[[str], None]) -> Table:
    """Compute every row of one float type."""
    table = Table(typ)
    for name, grid in GRIDS.items():
        seen: set[tuple[float, ...]] = set()
        rows: list[Row] = []
        for raw in grid + error_rows(name):
            a = in_type(typ, raw)
            if a in seen:
                continue
            seen.add(a)
            err = F.check(name, a)
            rows.append(Row(name, a, error=err) if err else value_row(table, name, a))
        worst = max((r.mirror_err for r in rows if r.error is None), default=0.0)
        k = pow2_at_least(4 * worst)
        table.ks[name] = k
        for r in rows:
            r.k = k
        if typ is np.float64 and name in M.NAIVE:
            table.naive[name] = naive_rejected(rows, name, k)
            if table.naive[name] == 0:
                msg = f"{name}: no row rejects the plain form"
                raise GeneratorError(msg)
        mark_mono(rows, name)
        table.rows += rows
        log(f"{typ.__name__} {name}: {len(rows)} rows, worst {worst:.2f}, k {k}")
    return table


# ---------------------------------------------------------------------------- output


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a number (`-` for none)."""
    if v is None:
        return "-"
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def header(table: Table, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    py = platform.python_version()
    lines = [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; python {py}; "
            f"mpmath {mpmath.__version__}; numpy {np.__version__}; fluids {fluids.__version__}"
        ),
        (
            f"# type: {table.typ.__name__}; arguments a1..a7 in the order of the signature, "
            "as exact values of the type; codes: taps 0 corner, 1 flange, 2 D and D/2; "
            "meter 0-2 orifice with those taps, 3 ISA 1932 nozzle, 4 long radius nozzle, "
            "5 venturi nozzle"
        ),
        (
            "# route O: o = mpmath at 60 digits of the method form (tools/oracle/formulas.py), "
            "rounded to f64; route S: the plain form at 100 digits (or a second computation) "
            "agrees within 1e-45 * scale"
        ),
        (
            "# bound: |y - o| <= k * eps * scale with scale = |o| (a row with o = 0 must give "
            "exactly 0); eps = 2^-52 (f64) or 2^-23 (f32)"
        ),
        (
            "# k: the smallest power of two at least 4 times the largest error of a float mirror "
            "of the stated method (tools/oracle/mirror.py) in this type, at least 16"
        ),
        (
            "# route X: x = fluids (float64) where it is within 1e-9 * |o| of o; check "
            "|y - x| <= k * eps * scale + |x - o|"
        ),
        (
            "# route P: mono up/down over the rows of one group in file order: no step against "
            "the direction larger than 2 * k * eps * scale"
        ),
        "# error: NoValue (result not finite in the type) or InvalidInput:<argument name>",
        "# k by function: " + ", ".join(f"{n} {k}" for n, k in table.ks.items()),
    ]
    if table.naive:
        lines.append(
            "# rows that reject the plain float64 form: "
            + ", ".join(f"{n} {c}" for n, c in table.naive.items())
        )
    return lines


WITHDRAWN = {
    "isa_1932_nozzle_coefficient",
    "long_radius_nozzle_coefficient",
    "venturi_nozzle_coefficient",
    "orifice_quarter_circle_coefficient",
    "cv_to_kv",
    "kv_to_cv",
    "k_to_kv",
    "kv_to_k",
}
NOZZLE_METER_CODES = (3.0, 4.0, 5.0)


def withdrawn_row(r: Row) -> bool:
    """Return True for a row of a withdrawn function (docs/WITHDRAWN.md): it is not written."""
    if r.name in WITHDRAWN:
        return True
    nozzle_flow = r.name in ("mass_flow", "differential_pressure")
    return nozzle_flow and float(r.args[0]) in NOZZLE_METER_CODES


def write(table: Table, path: Path, date: str) -> int:
    """Write one fixture file; return the number of data rows."""
    lines = [*header(table, date), "\t".join(COLUMNS)]
    kept = [r for r in table.rows if not withdrawn_row(r)]
    for r in kept:
        args = [text(v) for v in r.args] + ["-"] * (7 - len(r.args))
        value = r.error is None
        fields = [r.name, *args, r.error or "-"]
        fields += [text(r.o) if value else "-", text(abs(r.o)) if value else "-"]
        fields += [str(r.k) if value else "-", text(r.x) if value else "-", r.mono, r.group]
        lines.append("\t".join(fields))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(kept)


def write_manifest(counts: dict[str, int]) -> None:
    """Write tests/fixtures/MANIFEST: sha256, data rows and path of each listed file."""
    files = [
        ("tests/fixtures/values.tsv", counts["values.tsv"]),
        ("tests/fixtures/values_f32.tsv", counts["values_f32.tsv"]),
        ("tools/oracle/formulas.py", 0),
        ("tools/oracle/mirror.py", 0),
        ("tools/oracle/gen_fixtures.py", 0),
    ]
    lines = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    for rel, rows in files:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        lines.append(f"{digest} {rows} {rel}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> int:
    """Generate the fixtures."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    counts = {}
    for typ, file in [(np.float64, "values.tsv"), (np.float32, "values_f32.tsv")]:
        table = build(typ, print)
        counts[file] = write(table, FIX / file, args.date)
    write_manifest(counts)
    print("fixtures written:", counts)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
