"""Fluid fitting calculations through the repository's C library (Python 3.10+)."""

from . import _errors
from ._functions import EXPORTS
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_fluidfittings_version().decode()
__all__ = [
    "LibraryNotFoundError",
    "__version__",
    "FluidFittingsError",
    "InvalidInputError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "change_k_basis",
    "change_k_basis_f32",
    "pressure_drop",
    "pressure_drop_f32",
    "k_from_pressure_drop",
    "k_from_pressure_drop_f32",
    "entrance_sharp",
    "entrance_sharp_f32",
    "exit_normal",
    "exit_normal_f32",
    "entrance_rounded",
    "entrance_rounded_f32",
    "entrance_angled",
    "entrance_angled_f32",
    "entrance_beveled",
    "entrance_beveled_f32",
    "entrance_distance",
    "entrance_distance_f32",
    "contraction_sudden",
    "contraction_sudden_f32",
    "contraction_rounded",
    "contraction_rounded_f32",
    "contraction_conical",
    "contraction_conical_f32",
    "diffuser_conical",
    "diffuser_conical_f32",
    "bend_rounded",
    "bend_rounded_f32",
    "bend_miter",
    "bend_miter_f32",
    "contraction_beveled",
    "contraction_beveled_f32",
    "diffuser_curved",
    "diffuser_curved_f32",
    "diffuser_pipe_reducer",
    "diffuser_pipe_reducer_f32",
    "entrance_beveled_orifice",
    "entrance_beveled_orifice_f32",
]
_public = {name: value for name, value in vars(_errors).items() if name.endswith("Error")}
_public.update(EXPORTS)
globals().update(_public)
