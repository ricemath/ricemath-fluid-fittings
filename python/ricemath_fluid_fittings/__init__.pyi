"""Typed public surface of the ctypes package."""

from ._native import Detail

__version__: str
__all__: list[str]

class LibraryNotFoundError(OSError): ...

class FluidFittingsError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float
    def __init__(self, status: int, detail: Detail) -> None: ...

class InvalidInputError(FluidFittingsError, ValueError): ...
class NoValueError(FluidFittingsError, ArithmeticError): ...
class NoConvergenceError(FluidFittingsError, ArithmeticError): ...
class NullPointerError(FluidFittingsError): ...
class PanicError(FluidFittingsError): ...
class UnknownError(FluidFittingsError): ...
