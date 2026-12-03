"""Fluid fitting calculations through the repository's C library (Python 3.10+)."""

from . import _errors
from ._functions import EXPORTS
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_fluidfittings_version().decode()
_public = {name: value for name, value in vars(_errors).items() if name.endswith("Error")}
_public.update(EXPORTS)
globals().update(_public)
__all__ = ["LibraryNotFoundError", "__version__"]
for _name in _public:
    __all__ += [_name]
