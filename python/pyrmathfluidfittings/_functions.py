"""Scalar fitting functions built from one signature table."""

import ctypes as ct
from collections.abc import Callable
from inspect import Parameter, Signature

from ._errors import check
from ._native import FUNCTIONS, LIB, Detail
from ._uncertain import call as uncertain_call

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
    "expansion_sudden",
    "isa_1932_nozzle_coefficient",
    "long_radius_nozzle_coefficient",
    "venturi_nozzle_coefficient",
    "nozzle_expansibility",
    "orifice_coefficient",
    "orifice_expansibility",
    "orifice_pressure_loss",
    "orifice_loss_coefficient",
    "orifice_quarter_circle_coefficient",
    "orifice_coefficient_from_loss",
    "mass_flow",
    "differential_pressure",
    "cv_to_kv",
    "kv_to_cv",
    "k_to_kv",
    "kv_to_k",
    "k_to_cv",
    "cv_to_k",
]

# Exports that the loader table does not list: declared here with the same rules.
EXTRA = {
    "orifice_quarter_circle_coefficient": "d d_o",
    "orifice_coefficient_from_loss": "d d_o k",
}
for _name, _args in EXTRA.items():
    for _suffix, _scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        _native = getattr(LIB, "rm_fluidfittings_" + _name + _suffix)
        _native.restype = ct.c_int32
        _native.argtypes = [
            *([_scalar] * len(_args.split())),
            ct.POINTER(_scalar),
            ct.POINTER(Detail),
        ]


def make(name: str, parameters: str) -> Callable[..., float]:
    """Bind a checked Python signature to a typed native call."""
    native = getattr(LIB, "rm_fluidfittings_" + name)
    params = [
        Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=float) for p in parameters.split()
    ]
    signature = Signature(params, return_annotation=float)
    names = parameters.split()

    def function(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs)
        out, detail = native.argtypes[-2]._type_(), Detail()
        # Selector arguments (meter, taps) are C ints; the signature accepts floats like the rest.
        converted = [
            int(v) if kind is ct.c_int32 else v
            for v, kind in zip(bound.arguments.values(), native.argtypes, strict=False)
        ]
        try:
            code = native(*converted, ct.byref(out), ct.byref(detail))
        except ct.ArgumentError:
            # Only a non-number gets here; look for nominal and std_dev now.
            if name.startswith("entrance_sharp") or name.startswith("exit_normal"):
                raise
            result = uncertain_call(name, names, list(bound.arguments.values()), function)
            if result is None:
                raise
            return result
        check(code, detail)
        return out.value

    function.__name__ = function.__qualname__ = name
    function.__doc__ = f"Call {name}({', '.join(parameters.split())}); SI units, angles in degrees."
    function.__signature__ = signature
    function.__annotations__ = {**dict.fromkeys(parameters.split(), float), "return": float}
    return function


EXPORTS = {
    name + suffix: make(name + suffix, FUNCTIONS[name] if name in FUNCTIONS else EXTRA[name])
    for name in PUBLIC
    for suffix in ("", "_f32")
}
