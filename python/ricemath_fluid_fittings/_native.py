"""C ABI types, ordered prototypes and repository-local loader."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library could not be loaded."""


class Detail(ct.Structure):
    """Caller-owned error detail, matching the generated C header."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


FUNCTIONS = {
    "cv_to_kv": "cv",
    "kv_to_cv": "kv",
    "k_to_kv": "k d",
    "kv_to_k": "kv d",
    "k_to_cv": "k d",
    "cv_to_k": "cv d",
    "change_k_basis": "k1 d1 d2",
    "pressure_drop": "k rho v",
    "k_from_pressure_drop": "dp rho v",
    "expansion_sudden": "d1 d2",
    "entrance_sharp": "",
    "exit_normal": "",
    "entrance_rounded": "d rc",
    "entrance_angled": "angle",
    "entrance_beveled": "d l angle",
    "entrance_distance": "d t",
    "contraction_sudden": "d1 d2",
    "contraction_rounded": "d1 d2 rc",
    "contraction_conical": "d1 d2 angle fd",
    "diffuser_conical": "d1 d2 angle fd",
    "bend_rounded": "d rc angle fd",
    "bend_miter": "angle",
    "orifice_expansibility": "d d_o p1 p2 kappa",
    "orifice_pressure_loss": "d d_o c dp",
    "orifice_loss_coefficient": "d d_o c",
    "isa_1932_nozzle_coefficient": "d d_o re_d",
    "long_radius_nozzle_coefficient": "d d_o re_d",
    "venturi_nozzle_coefficient": "d d_o",
    "nozzle_expansibility": "d d_o p1 p2 kappa",
    "orifice_coefficient": "d d_o re_d taps",
    "mass_flow": "meter d d_o dp rho mu epsilon",
    "differential_pressure": "meter d d_o qm rho mu epsilon",
    "contraction_beveled": "d1 d2 l angle",
    "diffuser_curved": "d1 d2 l",
    "diffuser_pipe_reducer": "d1 d2 l fd1 fd2",
    "entrance_beveled_orifice": "d d_o l angle",
}
PROTOTYPES = []
for _name, _args in FUNCTIONS.items():
    for _suffix, _scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        PROTOTYPES.append(
            (
                "rm_fluidfittings_" + _name + _suffix,
                ct.c_int32,
                [ct.c_int32 if a in {"meter", "taps"} else _scalar for a in _args.split()]
                + [ct.POINTER(_scalar), ct.POINTER(Detail)],
            )
        )
PROTOTYPES += [
    ("rm_fluidfittings_error_kind", ct.c_int32, [ct.c_int32]),
    ("rm_fluidfittings_error_kind_name", ct.c_char_p, [ct.c_int32]),
    ("rm_fluidfittings_version", ct.c_char_p, []),
]


def load() -> ct.CDLL:
    """Load the explicit override or the platform's repository release library."""
    filename = {
        "darwin": "libricemath_fluid_fittings_capi.dylib",
        "win32": "ricemath_fluid_fittings_capi.dll",
    }.get(sys.platform, "libricemath_fluid_fittings_capi.so")
    fallback = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_FLUID_FITTINGS_LIB")
    try:
        lib = ct.CDLL(str(Path(override).resolve()) if override else str(fallback))
    except OSError as exc:
        msg = f"Cannot load RICEMATH_FLUID_FITTINGS_LIB={override!r}; default: {fallback}: {exc}"
        raise LibraryNotFoundError(msg) from exc
    for name, result, args in PROTOTYPES:
        function = getattr(lib, name)
        function.restype, function.argtypes = result, args
    return lib


LIB = load()
