"""SVERIF fresh points: oracle values at inputs that are not in tests/fixtures/.

Imports the oracle modules of tools/oracle/ (read only) and writes
tests/sverif/generated/fresh_points.tsv. Rows tagged both have exact float32 inputs;
f64 rows preserve smaller gaps. An installed fluids package supplies route X;
`--upstream-src PATH` selects an approved package location. Missing fluids leaves
explicit SKIPPED reasons in the header. Never imports the crate.
"""

from __future__ import annotations

import argparse
import importlib.util
import math
import platform
import struct
import sys
import types
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath
import numpy as np

if TYPE_CHECKING:
    import random

ROOT = Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
EDGE = 2.0**-20


def load(name: str, *, stub: bool = False) -> types.ModuleType:
    """Load a module of tools/oracle/; `stub` puts a placeholder for the missing upstream."""
    if stub and "fluids" not in sys.modules:
        fake = types.ModuleType("fluids")
        fake.__version__ = "none"
        fake.fittings = types.ModuleType("fluids.fittings")
        sys.modules["fluids"] = fake
        sys.modules["fluids.fittings"] = fake.fittings
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


def f32(v: float) -> float:
    """Round to float32 and return the exact value as a Python float."""
    return struct.unpack("f", struct.pack("f", v))[0]


def logu(r: random.Random, lo: float, hi: float) -> float:
    """Draw log-uniformly between lo and hi."""
    return math.exp(r.uniform(math.log(lo), math.log(hi)))


def draws(r: random.Random) -> dict[str, list[tuple[float, ...]]]:
    """Candidate inputs per function: main range, near range ends, each side of a switch."""
    u = r.uniform
    one = 1.0 - EDGE
    betas = [u(0.15, 0.9) for _ in range(3)] + [0.05, one]
    out: dict[str, list[tuple[float, ...]]] = {}
    out["cv_to_kv"] = out["kv_to_cv"] = [(logu(r, 1e-3, 1e4),) for _ in range(5)]
    for n in ("k_to_kv", "kv_to_k", "k_to_cv", "cv_to_k"):
        out[n] = [(logu(r, 1e-2, 1e3), logu(r, 0.01, 1.0)) for _ in range(5)]
    out["change_k_basis"] = [
        (logu(r, 0.01, 10), logu(r, 0.02, 1), logu(r, 0.02, 1)) for _ in range(5)
    ]
    out["pressure_drop"] = [
        (logu(r, 0.01, 50), logu(r, 1, 1500), s * logu(r, 0.01, 50)) for s in (1, -1, 1, -1, 1)
    ]
    out["k_from_pressure_drop"] = [
        (logu(r, 1, 1e5), logu(r, 1, 1500), s * logu(r, 0.1, 50)) for s in (1, -1, 1, 1)
    ]
    out["expansion_sudden"] = [(b, 1.0) for b in [*betas, 1e-3]]
    out["entrance_rounded"] = [(1.0, x) for x in (0.003, 0.037, 0.13, 0.6, 1.0 - EDGE, 1.0 + EDGE)]
    out["entrance_angled"] = [(a,) for a in (0.5, 7.3, 33.3, 71.0, 90.0 - 2.0**-20, 90.0)]
    out["entrance_beveled"] = [
        (1.0, x, a)
        for x, a in ((0.03, 5.0), (0.3, 27.0), (0.7, 66.0), (1.4, 89.0), (0.0, 45.0), (0.07, 90.0))
    ]
    out["entrance_distance"] = [(1.0, t) for t in (0.004, 0.015, 0.0499, 0.0501, 0.3, 2.0)]
    out["contraction_sudden"] = [(1.0, b) for b in [*betas, 1e-3]]
    out["contraction_rounded"] = [
        (1.0, b, b * x)
        for b, x in ((0.3, 0.02), (0.6, 0.5), (0.8, 1.0 - EDGE), (0.9, 1.0), (one, 0.4))
    ]
    out["contraction_conical"] = [
        (1.0, b, a, fd)
        for b, a, fd in (
            (0.25, 5.0, 0.0),
            (0.6, 45.0, 0.02),
            (0.75, 100.0, 0.01),
            (0.4, 180.0, 0.0),
            (one, 3.0, 0.0),
        )
    ]
    out["contraction_beveled"] = [
        (1.0, b, ln * b, a)
        for b, ln, a in (
            (0.3, 0.03, 20.0),
            (0.6, 0.0, 75.0),
            (0.85, 0.1, 150.0),
            (0.5, 0.02, 179.0),
        )
    ]
    out["diffuser_conical"] = [
        (b, 1.0, a, 0.015)
        for b, a in (
            (0.35, 3.0),
            (0.6, 19.0),
            (0.6, 19.9999),
            (0.6, 20.0001),
            (0.6, 21.0),
            (0.8, 90.0),
            (0.5, 179.0),
        )
    ]
    out["diffuser_curved"] = [
        (b, 1.0, b * t) for b, t in ((0.4, 0.2), (0.7, 0.9), (0.85, 1.9), (one, 0.5))
    ]
    out["diffuser_pipe_reducer"] = [
        (b, 1.0, ln, f1, f2)
        for b, ln, f1, f2 in (
            (0.4, 0.3, 0.02, 0.015),
            (0.7, 1.5, 0.01, 0.01),
            (0.9, 0.05, 0.03, 0.0),
        )
    ]
    out["bend_rounded"] = [
        (1.0, rc, a, fd)
        for rc, a, fd in (
            (0.7, 20.0, 0.02),
            (1.3, 50.0, 0.0),
            (3.0, 100.0, 0.015),
            (7.0, 170.0, 0.03),
            (0.5, 180.0, 0.01),
        )
    ]
    out["bend_miter"] = [(a,) for a in (3.0, 17.0, 40.0, 73.0, 130.0, 179.0)]
    out["entrance_beveled_orifice"] = [
        (1.0, b, ln * b, a)
        for b, ln, a in ((0.4, 0.04, 20.0), (0.7, 0.3, 50.0), (0.9, 0.1, 80.0), (0.6, 0.0, 30.0))
    ]
    for t in (0, 1, 2):
        out.setdefault("orifice_coefficient", []).extend(
            (1.0, b, re, float(t))
            for b, re in ((0.23, 7.3e3), (0.47, 8.1e4), (0.66, 2.2e6), (0.74, 9.7e6))
        )
    out["orifice_expansibility"] = [
        (1.0, b, 1e5, 1e5 * t, k)
        for b, t, k in ((0.3, 0.8, 1.4), (0.6, 0.93, 1.3), (0.7, 0.67, 1.67), (0.5, 1.0, 1.4))
    ]
    out["orifice_pressure_loss"] = [
        (1.0, b, c, dp) for b, c, dp in ((0.3, 0.6, 1e4), (0.5, 0.61, 3.3e4), (0.7, 0.62, 5e3))
    ]
    out["orifice_loss_coefficient"] = [
        (1.0, b, c) for b, c in ((0.3, 0.6), (0.5, 0.61), (0.7, 0.62), (one, 1.0))
    ]
    out["orifice_quarter_circle_coefficient"] = [(1.0, b) for b in (0.12, 0.33, 0.51, 0.77)]
    out["orifice_coefficient_from_loss"] = [
        (1.0, b, k) for b, k in ((0.3, 0.7), (0.55, 12.0), (0.8, 3.1), (0.4, 4e5))
    ]
    out["isa_1932_nozzle_coefficient"] = [
        (1.0, b, re) for b, re in ((0.31, 3e4), (0.5, 4.4e5), (0.67, 5e6), (0.79, 9.5e6))
    ]
    out["long_radius_nozzle_coefficient"] = [
        (1.0, b, re) for b, re in ((0.21, 1.2e4), (0.4, 2.2e5), (0.6, 3.3e6), (0.79, 9e6))
    ]
    out["venturi_nozzle_coefficient"] = [(1.0, b) for b in (0.3, 0.5, 0.65, 0.78)]
    out["nozzle_expansibility"] = [
        (1.0, b, 2e5, 2e5 * t, k)
        for b, t, k in ((0.3, 0.9, 1.4), (0.5, 0.7, 1.3), (0.7, 0.95, 1.67), (0.4, 1.0, 1.4))
    ]
    flows = {
        0: (0.31, 3.3e4, 998.0, 1.1e-3),
        1: (0.52, 2.2e3, 1.2, 1.8e-5),
        2: (0.63, 9e4, 850.0, 4e-3),
        3: (0.44, 7e3, 998.0, 1e-3),
        4: (0.58, 1.4e4, 60.0, 1.2e-5),
        5: (0.67, 2.5e4, 1000.0, 1e-3),
    }
    out["mass_flow"] = [
        (float(m), 0.2 + 0.1 * m, (0.2 + 0.1 * m) * b, dp, rho, mu, 1.0)
        for m, (b, dp, rho, mu) in flows.items()
    ]
    out["differential_pressure"] = [
        (float(m), 0.2 + 0.1 * m, (0.2 + 0.1 * m) * b, 0.2 + 0.3 * m, rho, mu, 1.0)
        for m, (b, dp, rho, mu) in flows.items()
    ]
    supplement(out)
    return out


def supplement(out: dict[str, list[tuple[float, ...]]]) -> None:
    """Fill quotas with distinct, valid scalings, retaining both diffuser branches."""
    for name, rows in out.items():
        target = 24 if name in {"mass_flow", "differential_pressure"} else 9
        if name == "orifice_coefficient":
            rows.extend(
                (1.0, b, re, float(t))
                for t in (0, 1, 2)
                for b, re in ((0.37, 3.7e4), (0.57, 7.7e5))
            )
        elif name == "diffuser_conical":
            rows.extend([(0.45, 1.0, 8.0, 0.015), (0.65, 1.0, 130.0, 0.015)])
        else:
            original = list(rows)
            attempt = 0
            while len(rows) < target:
                a = list(original[attempt % len(original) if target == 24 else 0])
                attempt += 1
                i = 3 if name in {"mass_flow", "differential_pressure"} else 0
                a[i] *= 1.0 + 0.0001 * attempt
                if tuple(a) not in rows:
                    rows.append(tuple(a))


def edge_draws() -> dict[str, list[tuple[float, ...]]]:
    """Keep f64-only near-unity gaps and the rounded radius endpoint pair."""
    out: dict[str, list[tuple[float, ...]]] = {}
    for e in (20, 30, 40, 45, 50):
        b = 1.0 - 2.0**-e
        for name, a in {
            "expansion_sudden": (b, 1.0),
            "contraction_sudden": (1.0, b),
            "contraction_rounded": (1.0, b, 0.125),
            "contraction_conical": (1.0, b, 30.0, 0.02),
            "diffuser_conical": (b, 1.0, 10.0, 0.02),
            "diffuser_curved": (b, 1.0, 0.5),
            "diffuser_pipe_reducer": (b, 1.0, 0.3, 0.02, 0.02),
            "orifice_pressure_loss": (1.0, b, 0.61, 1e4),
            "orifice_loss_coefficient": (1.0, b, 0.61),
        }.items():
            out.setdefault(name, []).append(a)
    out["contraction_rounded"].extend([(1.25, 0.625, 0.625 * (1 - 2.0**-30)), (1.25, 0.625, 0.625)])
    return out


def fixture_keys() -> dict[str, set[tuple[float, ...]]]:
    """Return the exact inputs of both fixture precisions per function."""
    keys: dict[str, set[tuple[float, ...]]] = {}
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (FIX / name).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            args = tuple(float(v) for v in f[1:8] if v != "-")
            keys.setdefault(f[0], set()).add(args)
    return keys


def extras(name: str, a: tuple[float, ...], mods: dict[str, types.ModuleType]) -> mpmath.mpf | None:
    """Oracle of the six functions beyond the scope table, from their generator modules."""
    mp = mpmath.mp
    if name == "contraction_beveled":
        return mods["cb"].oracle(a)
    if name in ("diffuser_curved", "diffuser_pipe_reducer"):
        with mp.workdps(60):
            return mods["dm"].formula(
                name, [mpmath.mpf(v) for v in a] + [0.0] * (5 - len(a)), mpmath.mpf, mpmath.sqrt
            )
    if name in ("orifice_quarter_circle_coefficient", "orifice_coefficient_from_loss"):
        with mp.workdps(60):
            return mods["om"].formula(
                name,
                [mpmath.mpf(v) for v in a] + [mpmath.mpf(0)] * (3 - len(a)),
                mpmath.mpf,
                mpmath.sqrt,
            )
    if name == "entrance_beveled_orifice":
        # No importable oracle: the formula of gen_entrance_orifice.rows, at 60 digits.
        with mp.workdps(60):
            d, do, length, theta = map(mpmath.mpf, a)
            beta, t, g = do / d, length / do, theta / 90
            cb = (1 - g) * g ** (1 / (1 + t))
            lam = 1 + mpmath.mpf("0.622") * (1 - cb * t ** ((1 - t ** mpmath.mpf("0.25")) / 2))
            return mpmath.mpf("0.0696") * (1 - cb * t) * lam**2 + (lam - beta**2) ** 2
    return None


def upstream_value(
    name: str,
    a: tuple[float, ...],
    o: float,
    ff: types.ModuleType,
    mods: dict[str, types.ModuleType],
) -> str:
    """Call public APIs only; keep raw values so Rust counts upstream rejections."""
    g = mods["x"]
    try:
        if name in {"mass_flow", "differential_pressure"}:
            value = g.x_flow(name, a, o)
        elif name in g.XF:
            value = g.XF[name](a)
        else:
            calls = {
                "k_from_pressure_drop": lambda: g.fluids.core.K_from_dP(*a),
                "contraction_beveled": lambda: ff.contraction_beveled(
                    a[0], a[1], l=a[2], angle=a[3]
                ),
                "orifice_quarter_circle_coefficient": lambda: (
                    g.fm.C_quarter_circle_orifice_ISO_15377_1998(*a)
                ),
                "orifice_coefficient_from_loss": lambda: g.fm.K_to_discharge_coefficient(*a),
            }
            value = calls[name]() if name in calls else getattr(ff, name)(*a)
    except (ArithmeticError, ValueError, TypeError, AttributeError):
        return "SKIPPED:public-call-unavailable-or-domain-error"
    return repr(float(value))


def upstream_modules(path: str | None) -> tuple[str, types.ModuleType | None]:
    """Import the approved package if available, without reading source or docstrings."""
    if path:
        sys.path.insert(0, path)
    try:
        fl = importlib.import_module("fluids")
        ff = importlib.import_module("fluids.fittings")
    except ModuleNotFoundError:
        print("SKIPPED X: fluids package unavailable")
        return "none", None
    return fl.__version__, ff


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--date", default="2026-12-06")
    ap.add_argument("--upstream-src", default=None)
    opt = ap.parse_args()
    upstream, ff = upstream_modules(opt.upstream_src)
    mpmath.mp.dps = 60
    F = load("formulas")
    mods = {
        "cb": load("gen_contraction_beveled", stub=True),
        "dm": load("gen_diffuser_more", stub=True),
        "om": load("gen_orifice_more", stub=True),
    }
    if ff is not None:
        mods["x"] = load("gen_fixtures")
    known = fixture_keys()
    r = importlib.import_module("random").Random(20261206)
    lines = []
    candidates = [(name, cands, "both") for name, cands in draws(r).items()]
    candidates += [(name, cands, "f64") for name, cands in edge_draws().items()]
    for name, cands, precision in candidates:
        kept = 0
        for cand in cands:
            a = tuple(f32(v) for v in cand) if precision == "both" else cand
            if a in known.get(name, set()):
                continue
            o = extras(name, a, mods)
            if o is None:
                if F.check(name, a) is not None:
                    continue
                o = F.route_o(name, a)
            x = "-"
            if ff is not None:
                x = upstream_value(name, a, float(o), ff, mods)

            cols = [repr(v) for v in a] + ["-"] * (7 - len(a))
            fields = [name, *cols, mpmath.nstr(o, 17, min_fixed=-30, max_fixed=30), x]
            if precision == "f64":
                fields.append(precision)
            lines.append("\t".join(fields))
            kept += 1
        if precision == "both" and kept < 6:
            sys.exit(f"{name}: only {kept} fresh points")
    head = (
        f"# generator: tools/sverif/fresh_points.py v2 {opt.date} "
        f"Python {platform.python_version()} numpy {np.__version__} "
        f"mpmath {mpmath.__version__} upstream {upstream}\n"
        "# absent precision: exact float32 inputs; f64: exact float64 inputs; o: 17 digits; "
        "x: raw public upstream value, - means SKIPPED: fluids unavailable; reject at 1e-9\n"
        "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\to\tx\tprecision\n"
    )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(head + "\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(lines)} rows")


if __name__ == "__main__":
    main()
