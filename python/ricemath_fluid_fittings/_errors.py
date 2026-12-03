"""Exceptions preserving the status and the caller-owned C error detail."""

from ._native import LIB, Detail


class FluidFittingsError(Exception):
    """A C failure with its kind, field, reason and optional numeric details."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy all detail before the caller releases its local struct."""
        self.status, self.kind = status, LIB.rm_fluidfittings_error_kind(status)
        self.kind_name = LIB.rm_fluidfittings_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(FluidFittingsError, ValueError):
    """An input is outside its domain."""


class NoValueError(FluidFittingsError, ArithmeticError):
    """The result is not finite."""


class NoConvergenceError(FluidFittingsError, ArithmeticError):
    """The iteration did not converge."""


class NullPointerError(FluidFittingsError):
    """An output pointer is null."""


class PanicError(FluidFittingsError):
    """The native call panicked."""


class UnknownError(FluidFittingsError):
    """The C library reported an unknown error."""


def check(code: int, detail: Detail) -> None:
    """Raise the exception for a nonzero C status."""
    if code:
        kinds = (
            InvalidInputError,
            NoValueError,
            NoConvergenceError,
            NullPointerError,
            PanicError,
            UnknownError,
        )
        kind = LIB.rm_fluidfittings_error_kind(code)
        raise kinds[kind - 1 if 1 <= kind <= len(kinds) else -1](code, detail)
