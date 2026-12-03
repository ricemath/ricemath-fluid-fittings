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
    "__version__",
    "LibraryNotFoundError",
    "FluidFittingsError",
    "InvalidInputError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    *EXPORTS,
]
globals().update(EXPORTS)
