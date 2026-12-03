"""Fluid fitting calculations through the repository's C library (Python 3.10+)."""

from ._errors import (
    FluidFittingsError,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import EXPORTS
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_fluidfittings_version().decode()
__all__ = [
    "FluidFittingsError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "__version__",
]
__all__ += list(EXPORTS)
globals().update(EXPORTS)
