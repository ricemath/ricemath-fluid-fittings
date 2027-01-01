"""Fluid fitting calculations (Python 3.10+).

The package uses the pyo3 module ``_native_pyo3`` when it is present, else the ctypes layer over
the repository's C library. Both have the same names, signatures and error classes.
"""

try:
    from . import _native_pyo3 as _pyo3  # pyright: ignore[reportMissingModuleSource]  # compiled module is absent from source checkouts
except ImportError:
    _pyo3 = None

if _pyo3 is not None:
    _public = {name: getattr(_pyo3, name) for name in sorted(_pyo3.__all__)}
else:
    from . import _errors
    from ._functions import EXPORTS
    from ._native import LIB, LibraryNotFoundError

    _public = {name: value for name, value in vars(_errors).items() if name.endswith("Error")}
    _public.update(EXPORTS)
    _public["LibraryNotFoundError"] = LibraryNotFoundError
    _public["__version__"] = LIB.rm_fluidfittings_version().decode()

from . import _forms
from ._warning import NearLimitWarning

_public.update(vars(_forms)["EXPORTS_FORMS"])

_public["NearLimitWarning"] = NearLimitWarning
globals().update(_public)
globals()["__all__"] = list(_public)
