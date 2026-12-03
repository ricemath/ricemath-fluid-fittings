"""Scalar fitting functions built from one signature table."""

import ctypes as ct
from collections.abc import Callable
from inspect import Parameter, Signature

from ._errors import check
from ._native import FUNCTIONS, LIB, Detail

PUBLIC = [
    "change_k_basis",
    "pressure_drop",
    "k_from_pressure_drop",
    "bend_rounded",
    "bend_miter",
    "contraction_sudden",
    "contraction_rounded",
    "contraction_conical",
    "contraction_beveled",
    "diffuser_conical",
    "diffuser_curved",
    "diffuser_pipe_reducer",
    "entrance_sharp",
    "entrance_rounded",
    "entrance_angled",
    "entrance_beveled",
    "entrance_beveled_orifice",
    "entrance_distance",
    "exit_normal",
]


def make(name: str, parameters: str) -> Callable[..., float]:
    """Bind a checked Python signature to a typed native call."""
    native = getattr(LIB, "rm_fluidfittings_" + name)
    params = [
        Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=float) for p in parameters.split()
    ]
    signature = Signature(params, return_annotation=float)

    def function(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs)
        out, detail = native.argtypes[-2]._type_(), Detail()
        check(native(*bound.arguments.values(), ct.byref(out), ct.byref(detail)), detail)
        return out.value

    function.__name__ = function.__qualname__ = name
    function.__doc__ = f"Call {name}({', '.join(parameters.split())}); SI units, angles in degrees."
    function.__signature__ = signature
    function.__annotations__ = {**dict.fromkeys(parameters.split(), float), "return": float}
    return function


EXPORTS = {
    name + suffix: make(name + suffix, FUNCTIONS[name])
    for name in PUBLIC
    for suffix in ("", "_f32")
}
