"""C ABI types, ordered prototypes and repository-local loader."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library could not be loaded."""


class Detail(ct.Structure):
    """Caller-owned error detail, matching the generated C header."""

    _fields_ = [("code", ct.c_int32), ("set", ct.c_uint32)]
    _fields_ += [(name, ct.c_uint64) for name in ("expected", "found", "index")]
    _fields_ += [(name, ct.c_double) for name in ("expected_value", "found_value")]
    _fields_ += [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]


FUNCTIONS = {
    name: args
    for line in """
cv_to_kv: cv; kv_to_cv: kv; k_to_kv: k d; kv_to_k: kv d; k_to_cv: k d; cv_to_k: cv d
change_k_basis: k1 d1 d2; pressure_drop: k rho v; k_from_pressure_drop: dp rho v
expansion_sudden: d1 d2; entrance_sharp: ; exit_normal:; entrance_rounded: d rc
entrance_angled: angle; entrance_beveled: d l angle; entrance_distance: d t
contraction_sudden: d1 d2; contraction_rounded: d1 d2 rc; contraction_conical: d1 d2 angle fd
diffuser_conical: d1 d2 angle fd; bend_rounded: d rc angle fd; bend_miter: angle
orifice_expansibility: d d_o p1 p2 kappa; orifice_pressure_loss: d d_o c dp
orifice_loss_coefficient: d d_o c; isa_1932_nozzle_coefficient: d d_o re_d
long_radius_nozzle_coefficient: d d_o re_d; venturi_nozzle_coefficient: d d_o
nozzle_expansibility: d d_o p1 p2 kappa; orifice_coefficient: d d_o re_d taps
mass_flow: meter d d_o dp rho mu epsilon; differential_pressure: meter d d_o qm rho mu epsilon
contraction_beveled: d1 d2 l angle; diffuser_curved: d1 d2 l
diffuser_pipe_reducer: d1 d2 l fd1 fd2; entrance_beveled_orifice: d d_o l angle
""".splitlines()
    for spec in line.split(";")
    if spec.strip()
    for name, args in [spec.strip().split(":", 1)]
}
PROTOTYPES = []
for _name, _args in FUNCTIONS.items():
    for _suffix, _scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        _types = [ct.c_int32 if a in {"meter", "taps"} else _scalar for a in _args.split()]
        _types += [ct.POINTER(_scalar), ct.POINTER(Detail)]
        PROTOTYPES.append(("rm_fluidfittings_" + _name + _suffix, ct.c_int32, _types))
PROTOTYPES += [
    ("rm_fluidfittings_error_kind", ct.c_int32, [ct.c_int32]),
    ("rm_fluidfittings_error_kind_name", ct.c_char_p, [ct.c_int32]),
    ("rm_fluidfittings_version", ct.c_char_p, []),
]


def module_file() -> Path | None:
    """The file of the pyo3 module, found without an import; it keeps the C exports."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec and spec.origin else None


def load() -> ct.CDLL:
    """Load the override, the wheel library, the repository build, or the pyo3 module file."""
    suffix = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    prefix = "" if sys.platform == "win32" else "lib"
    filename = f"{prefix}ricemath_fluid_fittings_capi.{suffix}"
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    fallback = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_FLUID_FITTINGS_LIB")
    module = module_file()
    if override:
        path = Path(override).resolve()
    elif bundled.is_file():
        path = bundled
    elif fallback.is_file() or module is None:
        path = fallback
    else:
        path = module
    try:
        lib = ct.CDLL(str(path))
    except OSError as exc:
        msg = (
            f"Cannot load RICEMATH_FLUID_FITTINGS_LIB={override!r}; "
            f"wheel library: {bundled}; default: {fallback}; module file: {module}: {exc}"
        )
        raise LibraryNotFoundError(msg) from exc
    for name, result, args in PROTOTYPES:
        function = getattr(lib, name)
        function.restype, function.argtypes = result, args
    return lib


LIB = load()
