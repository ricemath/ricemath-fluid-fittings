from typing import Protocol, TypeVar, overload

from ._forms import bend_miter_i64 as bend_miter_i64
from ._forms import bend_miter_ratio as bend_miter_ratio
from ._forms import bend_rounded_i64 as bend_rounded_i64
from ._forms import bend_rounded_ratio as bend_rounded_ratio
from ._forms import change_k_basis_i64 as change_k_basis_i64
from ._forms import change_k_basis_ratio as change_k_basis_ratio
from ._forms import contraction_beveled_i64 as contraction_beveled_i64
from ._forms import contraction_beveled_ratio as contraction_beveled_ratio
from ._forms import contraction_conical_i64 as contraction_conical_i64
from ._forms import contraction_conical_ratio as contraction_conical_ratio
from ._forms import contraction_rounded_i64 as contraction_rounded_i64
from ._forms import contraction_rounded_ratio as contraction_rounded_ratio
from ._forms import contraction_sudden_i64 as contraction_sudden_i64
from ._forms import contraction_sudden_ratio as contraction_sudden_ratio
from ._forms import cv_to_k_i64 as cv_to_k_i64
from ._forms import cv_to_k_ratio as cv_to_k_ratio
from ._forms import cv_to_kv_i64 as cv_to_kv_i64
from ._forms import cv_to_kv_ratio as cv_to_kv_ratio
from ._forms import differential_pressure_i64 as differential_pressure_i64
from ._forms import differential_pressure_ratio as differential_pressure_ratio
from ._forms import diffuser_conical_i64 as diffuser_conical_i64
from ._forms import diffuser_conical_ratio as diffuser_conical_ratio
from ._forms import diffuser_curved_i64 as diffuser_curved_i64
from ._forms import diffuser_curved_ratio as diffuser_curved_ratio
from ._forms import diffuser_pipe_reducer_i64 as diffuser_pipe_reducer_i64
from ._forms import diffuser_pipe_reducer_ratio as diffuser_pipe_reducer_ratio
from ._forms import entrance_angled_i64 as entrance_angled_i64
from ._forms import entrance_angled_ratio as entrance_angled_ratio
from ._forms import entrance_beveled_i64 as entrance_beveled_i64
from ._forms import entrance_beveled_orifice_i64 as entrance_beveled_orifice_i64
from ._forms import entrance_beveled_orifice_ratio as entrance_beveled_orifice_ratio
from ._forms import entrance_beveled_ratio as entrance_beveled_ratio
from ._forms import entrance_distance_i64 as entrance_distance_i64
from ._forms import entrance_distance_ratio as entrance_distance_ratio
from ._forms import entrance_rounded_i64 as entrance_rounded_i64
from ._forms import entrance_rounded_ratio as entrance_rounded_ratio
from ._forms import expansion_sudden_i64 as expansion_sudden_i64
from ._forms import expansion_sudden_ratio as expansion_sudden_ratio
from ._forms import isa_1932_nozzle_coefficient_i64 as isa_1932_nozzle_coefficient_i64
from ._forms import (
    isa_1932_nozzle_coefficient_ratio as isa_1932_nozzle_coefficient_ratio,
)
from ._forms import k_from_pressure_drop_i64 as k_from_pressure_drop_i64
from ._forms import k_from_pressure_drop_ratio as k_from_pressure_drop_ratio
from ._forms import k_to_cv_i64 as k_to_cv_i64
from ._forms import k_to_cv_ratio as k_to_cv_ratio
from ._forms import k_to_kv_i64 as k_to_kv_i64
from ._forms import k_to_kv_ratio as k_to_kv_ratio
from ._forms import kv_to_cv_i64 as kv_to_cv_i64
from ._forms import kv_to_cv_ratio as kv_to_cv_ratio
from ._forms import kv_to_k_i64 as kv_to_k_i64
from ._forms import kv_to_k_ratio as kv_to_k_ratio
from ._forms import (
    long_radius_nozzle_coefficient_i64 as long_radius_nozzle_coefficient_i64,
)
from ._forms import (
    long_radius_nozzle_coefficient_ratio as long_radius_nozzle_coefficient_ratio,
)
from ._forms import mass_flow_i64 as mass_flow_i64
from ._forms import mass_flow_ratio as mass_flow_ratio
from ._forms import nozzle_expansibility_i64 as nozzle_expansibility_i64
from ._forms import nozzle_expansibility_ratio as nozzle_expansibility_ratio
from ._forms import (
    orifice_coefficient_from_loss_i64 as orifice_coefficient_from_loss_i64,
)
from ._forms import (
    orifice_coefficient_from_loss_ratio as orifice_coefficient_from_loss_ratio,
)
from ._forms import orifice_coefficient_i64 as orifice_coefficient_i64
from ._forms import orifice_coefficient_ratio as orifice_coefficient_ratio
from ._forms import orifice_expansibility_i64 as orifice_expansibility_i64
from ._forms import orifice_expansibility_ratio as orifice_expansibility_ratio
from ._forms import orifice_loss_coefficient_i64 as orifice_loss_coefficient_i64
from ._forms import orifice_loss_coefficient_ratio as orifice_loss_coefficient_ratio
from ._forms import orifice_pressure_loss_i64 as orifice_pressure_loss_i64
from ._forms import orifice_pressure_loss_ratio as orifice_pressure_loss_ratio
from ._forms import (
    orifice_quarter_circle_coefficient_i64 as orifice_quarter_circle_coefficient_i64,
)
from ._forms import (
    orifice_quarter_circle_coefficient_ratio as orifice_quarter_circle_coefficient_ratio,
)
from ._forms import pressure_drop_i64 as pressure_drop_i64
from ._forms import pressure_drop_ratio as pressure_drop_ratio
from ._forms import venturi_nozzle_coefficient_i64 as venturi_nozzle_coefficient_i64
from ._forms import venturi_nozzle_coefficient_ratio as venturi_nozzle_coefficient_ratio
from ._native import Detail

class _Uncertain(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_U = TypeVar("_U", bound=_Uncertain)

class NearLimitWarning(UserWarning): ...

__all__ = [
    "FluidFittingsError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "__version__",
    "bend_miter",
    "bend_miter_f32",
    "bend_rounded",
    "bend_rounded_f32",
    "change_k_basis",
    "change_k_basis_f32",
    "contraction_beveled",
    "contraction_beveled_f32",
    "contraction_conical",
    "contraction_conical_f32",
    "contraction_rounded",
    "contraction_rounded_f32",
    "contraction_sudden",
    "contraction_sudden_f32",
    "cv_to_k",
    "cv_to_k_f32",
    "cv_to_kv",
    "cv_to_kv_f32",
    "differential_pressure",
    "differential_pressure_f32",
    "diffuser_conical",
    "diffuser_conical_f32",
    "diffuser_curved",
    "diffuser_curved_f32",
    "diffuser_pipe_reducer",
    "diffuser_pipe_reducer_f32",
    "entrance_angled",
    "entrance_angled_f32",
    "entrance_beveled",
    "entrance_beveled_f32",
    "entrance_beveled_orifice",
    "entrance_beveled_orifice_f32",
    "entrance_distance",
    "entrance_distance_f32",
    "entrance_rounded",
    "entrance_rounded_f32",
    "entrance_sharp",
    "entrance_sharp_f32",
    "exit_normal",
    "exit_normal_f32",
    "expansion_sudden",
    "expansion_sudden_f32",
    "isa_1932_nozzle_coefficient",
    "isa_1932_nozzle_coefficient_f32",
    "k_from_pressure_drop",
    "k_from_pressure_drop_f32",
    "k_to_cv",
    "k_to_cv_f32",
    "k_to_kv",
    "k_to_kv_f32",
    "kv_to_cv",
    "kv_to_cv_f32",
    "kv_to_k",
    "kv_to_k_f32",
    "long_radius_nozzle_coefficient",
    "long_radius_nozzle_coefficient_f32",
    "mass_flow",
    "mass_flow_f32",
    "nozzle_expansibility",
    "nozzle_expansibility_f32",
    "orifice_coefficient",
    "orifice_coefficient_f32",
    "orifice_coefficient_from_loss",
    "orifice_coefficient_from_loss_f32",
    "orifice_expansibility",
    "orifice_expansibility_f32",
    "orifice_loss_coefficient",
    "orifice_loss_coefficient_f32",
    "orifice_pressure_loss",
    "orifice_pressure_loss_f32",
    "orifice_quarter_circle_coefficient",
    "orifice_quarter_circle_coefficient_f32",
    "pressure_drop",
    "pressure_drop_f32",
    "venturi_nozzle_coefficient",
    "venturi_nozzle_coefficient_f32",
]
__version__: str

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

@overload
def change_k_basis(k1: float, d1: float, d2: float) -> float: ...
@overload
def change_k_basis(k1: float | _U, d1: float | _U, d2: float | _U) -> float | _U: ...
@overload
def change_k_basis_f32(k1: float, d1: float, d2: float) -> float: ...
@overload
def change_k_basis_f32(k1: float | _U, d1: float | _U, d2: float | _U) -> float | _U: ...
@overload
def pressure_drop(k: float, rho: float, v: float) -> float: ...
@overload
def pressure_drop(k: float | _U, rho: float | _U, v: float | _U) -> float | _U: ...
@overload
def pressure_drop_f32(k: float, rho: float, v: float) -> float: ...
@overload
def pressure_drop_f32(k: float | _U, rho: float | _U, v: float | _U) -> float | _U: ...
@overload
def k_from_pressure_drop(dp: float, rho: float, v: float) -> float: ...
@overload
def k_from_pressure_drop(dp: float | _U, rho: float | _U, v: float | _U) -> float | _U: ...
@overload
def k_from_pressure_drop_f32(dp: float, rho: float, v: float) -> float: ...
@overload
def k_from_pressure_drop_f32(dp: float | _U, rho: float | _U, v: float | _U) -> float | _U: ...
def entrance_sharp() -> float: ...
def entrance_sharp_f32() -> float: ...
def exit_normal() -> float: ...
def exit_normal_f32() -> float: ...
@overload
def entrance_rounded(d: float, rc: float) -> float: ...
@overload
def entrance_rounded(d: float | _U, rc: float | _U) -> float | _U: ...
@overload
def entrance_rounded_f32(d: float, rc: float) -> float: ...
@overload
def entrance_rounded_f32(d: float | _U, rc: float | _U) -> float | _U: ...
@overload
def entrance_angled(angle: float) -> float: ...
@overload
def entrance_angled(angle: float | _U) -> float | _U: ...
@overload
def entrance_angled_f32(angle: float) -> float: ...
@overload
def entrance_angled_f32(angle: float | _U) -> float | _U: ...
@overload
def entrance_beveled(d: float, l: float, angle: float) -> float: ...
@overload
def entrance_beveled(d: float | _U, l: float | _U, angle: float | _U) -> float | _U: ...
@overload
def entrance_beveled_f32(d: float, l: float, angle: float) -> float: ...
@overload
def entrance_beveled_f32(d: float | _U, l: float | _U, angle: float | _U) -> float | _U: ...
@overload
def entrance_distance(d: float, t: float) -> float: ...
@overload
def entrance_distance(d: float | _U, t: float | _U) -> float | _U: ...
@overload
def entrance_distance_f32(d: float, t: float) -> float: ...
@overload
def entrance_distance_f32(d: float | _U, t: float | _U) -> float | _U: ...
@overload
def contraction_sudden(d1: float, d2: float) -> float: ...
@overload
def contraction_sudden(d1: float | _U, d2: float | _U) -> float | _U: ...
@overload
def contraction_sudden_f32(d1: float, d2: float) -> float: ...
@overload
def contraction_sudden_f32(d1: float | _U, d2: float | _U) -> float | _U: ...
@overload
def contraction_rounded(d1: float, d2: float, rc: float) -> float: ...
@overload
def contraction_rounded(d1: float | _U, d2: float | _U, rc: float | _U) -> float | _U: ...
@overload
def contraction_rounded_f32(d1: float, d2: float, rc: float) -> float: ...
@overload
def contraction_rounded_f32(d1: float | _U, d2: float | _U, rc: float | _U) -> float | _U: ...
@overload
def contraction_conical(d1: float, d2: float, angle: float, fd: float) -> float: ...
@overload
def contraction_conical(
    d1: float | _U, d2: float | _U, angle: float | _U, fd: float | _U
) -> float | _U: ...
@overload
def contraction_conical_f32(d1: float, d2: float, angle: float, fd: float) -> float: ...
@overload
def contraction_conical_f32(
    d1: float | _U, d2: float | _U, angle: float | _U, fd: float | _U
) -> float | _U: ...
@overload
def diffuser_conical(d1: float, d2: float, angle: float, fd: float) -> float: ...
@overload
def diffuser_conical(
    d1: float | _U, d2: float | _U, angle: float | _U, fd: float | _U
) -> float | _U: ...
@overload
def diffuser_conical_f32(d1: float, d2: float, angle: float, fd: float) -> float: ...
@overload
def diffuser_conical_f32(
    d1: float | _U, d2: float | _U, angle: float | _U, fd: float | _U
) -> float | _U: ...
@overload
def bend_rounded(d: float, rc: float, angle: float, fd: float) -> float: ...
@overload
def bend_rounded(
    d: float | _U, rc: float | _U, angle: float | _U, fd: float | _U
) -> float | _U: ...
@overload
def bend_rounded_f32(d: float, rc: float, angle: float, fd: float) -> float: ...
@overload
def bend_rounded_f32(
    d: float | _U, rc: float | _U, angle: float | _U, fd: float | _U
) -> float | _U: ...
@overload
def bend_miter(angle: float) -> float: ...
@overload
def bend_miter(angle: float | _U) -> float | _U: ...
@overload
def bend_miter_f32(angle: float) -> float: ...
@overload
def bend_miter_f32(angle: float | _U) -> float | _U: ...
@overload
def contraction_beveled(d1: float, d2: float, l: float, angle: float) -> float: ...
@overload
def contraction_beveled(
    d1: float | _U, d2: float | _U, l: float | _U, angle: float | _U
) -> float | _U: ...
@overload
def contraction_beveled_f32(d1: float, d2: float, l: float, angle: float) -> float: ...
@overload
def contraction_beveled_f32(
    d1: float | _U, d2: float | _U, l: float | _U, angle: float | _U
) -> float | _U: ...
@overload
def diffuser_curved(d1: float, d2: float, l: float) -> float: ...
@overload
def diffuser_curved(d1: float | _U, d2: float | _U, l: float | _U) -> float | _U: ...
@overload
def diffuser_curved_f32(d1: float, d2: float, l: float) -> float: ...
@overload
def diffuser_curved_f32(d1: float | _U, d2: float | _U, l: float | _U) -> float | _U: ...
@overload
def diffuser_pipe_reducer(d1: float, d2: float, l: float, fd1: float, fd2: float) -> float: ...
@overload
def diffuser_pipe_reducer(
    d1: float | _U, d2: float | _U, l: float | _U, fd1: float | _U, fd2: float | _U
) -> float | _U: ...
@overload
def diffuser_pipe_reducer_f32(d1: float, d2: float, l: float, fd1: float, fd2: float) -> float: ...
@overload
def diffuser_pipe_reducer_f32(
    d1: float | _U, d2: float | _U, l: float | _U, fd1: float | _U, fd2: float | _U
) -> float | _U: ...
@overload
def entrance_beveled_orifice(d: float, d_o: float, l: float, angle: float) -> float: ...
@overload
def entrance_beveled_orifice(
    d: float | _U, d_o: float | _U, l: float | _U, angle: float | _U
) -> float | _U: ...
@overload
def entrance_beveled_orifice_f32(d: float, d_o: float, l: float, angle: float) -> float: ...
@overload
def entrance_beveled_orifice_f32(
    d: float | _U, d_o: float | _U, l: float | _U, angle: float | _U
) -> float | _U: ...
@overload
def expansion_sudden(d1: float, d2: float) -> float: ...
@overload
def expansion_sudden(d1: float | _U, d2: float | _U) -> float | _U: ...
@overload
def expansion_sudden_f32(d1: float, d2: float) -> float: ...
@overload
def expansion_sudden_f32(d1: float | _U, d2: float | _U) -> float | _U: ...
@overload
def isa_1932_nozzle_coefficient(d: float, d_o: float, re_d: float) -> float: ...
@overload
def isa_1932_nozzle_coefficient(d: float | _U, d_o: float | _U, re_d: float | _U) -> float | _U: ...
@overload
def isa_1932_nozzle_coefficient_f32(d: float, d_o: float, re_d: float) -> float: ...
@overload
def isa_1932_nozzle_coefficient_f32(
    d: float | _U, d_o: float | _U, re_d: float | _U
) -> float | _U: ...
@overload
def long_radius_nozzle_coefficient(d: float, d_o: float, re_d: float) -> float: ...
@overload
def long_radius_nozzle_coefficient(
    d: float | _U, d_o: float | _U, re_d: float | _U
) -> float | _U: ...
@overload
def long_radius_nozzle_coefficient_f32(d: float, d_o: float, re_d: float) -> float: ...
@overload
def long_radius_nozzle_coefficient_f32(
    d: float | _U, d_o: float | _U, re_d: float | _U
) -> float | _U: ...
@overload
def venturi_nozzle_coefficient(d: float, d_o: float) -> float: ...
@overload
def venturi_nozzle_coefficient(d: float | _U, d_o: float | _U) -> float | _U: ...
@overload
def venturi_nozzle_coefficient_f32(d: float, d_o: float) -> float: ...
@overload
def venturi_nozzle_coefficient_f32(d: float | _U, d_o: float | _U) -> float | _U: ...
@overload
def nozzle_expansibility(d: float, d_o: float, p1: float, p2: float, kappa: float) -> float: ...
@overload
def nozzle_expansibility(
    d: float | _U, d_o: float | _U, p1: float | _U, p2: float | _U, kappa: float | _U
) -> float | _U: ...
@overload
def nozzle_expansibility_f32(d: float, d_o: float, p1: float, p2: float, kappa: float) -> float: ...
@overload
def nozzle_expansibility_f32(
    d: float | _U, d_o: float | _U, p1: float | _U, p2: float | _U, kappa: float | _U
) -> float | _U: ...
@overload
def orifice_coefficient(d: float, d_o: float, re_d: float, taps: float) -> float: ...
@overload
def orifice_coefficient(
    d: float | _U, d_o: float | _U, re_d: float | _U, taps: float
) -> float | _U: ...
@overload
def orifice_coefficient_f32(d: float, d_o: float, re_d: float, taps: float) -> float: ...
@overload
def orifice_coefficient_f32(
    d: float | _U, d_o: float | _U, re_d: float | _U, taps: float
) -> float | _U: ...
@overload
def orifice_expansibility(d: float, d_o: float, p1: float, p2: float, kappa: float) -> float: ...
@overload
def orifice_expansibility(
    d: float | _U, d_o: float | _U, p1: float | _U, p2: float | _U, kappa: float | _U
) -> float | _U: ...
@overload
def orifice_expansibility_f32(
    d: float, d_o: float, p1: float, p2: float, kappa: float
) -> float: ...
@overload
def orifice_expansibility_f32(
    d: float | _U, d_o: float | _U, p1: float | _U, p2: float | _U, kappa: float | _U
) -> float | _U: ...
@overload
def orifice_pressure_loss(d: float, d_o: float, c: float, dp: float) -> float: ...
@overload
def orifice_pressure_loss(
    d: float | _U, d_o: float | _U, c: float | _U, dp: float | _U
) -> float | _U: ...
@overload
def orifice_pressure_loss_f32(d: float, d_o: float, c: float, dp: float) -> float: ...
@overload
def orifice_pressure_loss_f32(
    d: float | _U, d_o: float | _U, c: float | _U, dp: float | _U
) -> float | _U: ...
@overload
def orifice_loss_coefficient(d: float, d_o: float, c: float) -> float: ...
@overload
def orifice_loss_coefficient(d: float | _U, d_o: float | _U, c: float | _U) -> float | _U: ...
@overload
def orifice_loss_coefficient_f32(d: float, d_o: float, c: float) -> float: ...
@overload
def orifice_loss_coefficient_f32(d: float | _U, d_o: float | _U, c: float | _U) -> float | _U: ...
@overload
def orifice_quarter_circle_coefficient(d: float, d_o: float) -> float: ...
@overload
def orifice_quarter_circle_coefficient(d: float | _U, d_o: float | _U) -> float | _U: ...
@overload
def orifice_quarter_circle_coefficient_f32(d: float, d_o: float) -> float: ...
@overload
def orifice_quarter_circle_coefficient_f32(d: float | _U, d_o: float | _U) -> float | _U: ...
@overload
def orifice_coefficient_from_loss(d: float, d_o: float, k: float) -> float: ...
@overload
def orifice_coefficient_from_loss(d: float | _U, d_o: float | _U, k: float | _U) -> float | _U: ...
@overload
def orifice_coefficient_from_loss_f32(d: float, d_o: float, k: float) -> float: ...
@overload
def orifice_coefficient_from_loss_f32(
    d: float | _U, d_o: float | _U, k: float | _U
) -> float | _U: ...
@overload
def mass_flow(
    meter: float, d: float, d_o: float, dp: float, rho: float, mu: float, epsilon: float
) -> float: ...
@overload
def mass_flow(
    meter: float,
    d: float | _U,
    d_o: float | _U,
    dp: float | _U,
    rho: float | _U,
    mu: float | _U,
    epsilon: float | _U,
) -> float | _U: ...
@overload
def mass_flow_f32(
    meter: float, d: float, d_o: float, dp: float, rho: float, mu: float, epsilon: float
) -> float: ...
@overload
def mass_flow_f32(
    meter: float,
    d: float | _U,
    d_o: float | _U,
    dp: float | _U,
    rho: float | _U,
    mu: float | _U,
    epsilon: float | _U,
) -> float | _U: ...
@overload
def differential_pressure(
    meter: float, d: float, d_o: float, qm: float, rho: float, mu: float, epsilon: float
) -> float: ...
@overload
def differential_pressure(
    meter: float,
    d: float | _U,
    d_o: float | _U,
    qm: float | _U,
    rho: float | _U,
    mu: float | _U,
    epsilon: float | _U,
) -> float | _U: ...
@overload
def differential_pressure_f32(
    meter: float, d: float, d_o: float, qm: float, rho: float, mu: float, epsilon: float
) -> float: ...
@overload
def differential_pressure_f32(
    meter: float,
    d: float | _U,
    d_o: float | _U,
    qm: float | _U,
    rho: float | _U,
    mu: float | _U,
    epsilon: float | _U,
) -> float | _U: ...
@overload
def cv_to_kv(cv: float) -> float: ...
@overload
def cv_to_kv(cv: float | _U) -> float | _U: ...
@overload
def cv_to_kv_f32(cv: float) -> float: ...
@overload
def cv_to_kv_f32(cv: float | _U) -> float | _U: ...
@overload
def kv_to_cv(kv: float) -> float: ...
@overload
def kv_to_cv(kv: float | _U) -> float | _U: ...
@overload
def kv_to_cv_f32(kv: float) -> float: ...
@overload
def kv_to_cv_f32(kv: float | _U) -> float | _U: ...
@overload
def k_to_kv(k: float, d: float) -> float: ...
@overload
def k_to_kv(k: float | _U, d: float | _U) -> float | _U: ...
@overload
def k_to_kv_f32(k: float, d: float) -> float: ...
@overload
def k_to_kv_f32(k: float | _U, d: float | _U) -> float | _U: ...
@overload
def kv_to_k(kv: float, d: float) -> float: ...
@overload
def kv_to_k(kv: float | _U, d: float | _U) -> float | _U: ...
@overload
def kv_to_k_f32(kv: float, d: float) -> float: ...
@overload
def kv_to_k_f32(kv: float | _U, d: float | _U) -> float | _U: ...
@overload
def k_to_cv(k: float, d: float) -> float: ...
@overload
def k_to_cv(k: float | _U, d: float | _U) -> float | _U: ...
@overload
def k_to_cv_f32(k: float, d: float) -> float: ...
@overload
def k_to_cv_f32(k: float | _U, d: float | _U) -> float | _U: ...
@overload
def cv_to_k(cv: float, d: float) -> float: ...
@overload
def cv_to_k(cv: float | _U, d: float | _U) -> float | _U: ...
@overload
def cv_to_k_f32(cv: float, d: float) -> float: ...
@overload
def cv_to_k_f32(cv: float | _U, d: float | _U) -> float | _U: ...

__all__ += [
    "bend_miter_i64",
    "bend_miter_ratio",
    "bend_rounded_i64",
    "bend_rounded_ratio",
    "change_k_basis_i64",
    "change_k_basis_ratio",
    "contraction_beveled_i64",
    "contraction_beveled_ratio",
    "contraction_conical_i64",
    "contraction_conical_ratio",
    "contraction_rounded_i64",
    "contraction_rounded_ratio",
    "contraction_sudden_i64",
    "contraction_sudden_ratio",
    "cv_to_k_i64",
    "cv_to_k_ratio",
    "cv_to_kv_i64",
    "cv_to_kv_ratio",
    "differential_pressure_i64",
    "differential_pressure_ratio",
    "diffuser_conical_i64",
    "diffuser_conical_ratio",
    "diffuser_curved_i64",
    "diffuser_curved_ratio",
    "diffuser_pipe_reducer_i64",
    "diffuser_pipe_reducer_ratio",
    "entrance_angled_i64",
    "entrance_angled_ratio",
    "entrance_beveled_i64",
    "entrance_beveled_orifice_i64",
    "entrance_beveled_orifice_ratio",
    "entrance_beveled_ratio",
    "entrance_distance_i64",
    "entrance_distance_ratio",
    "entrance_rounded_i64",
    "entrance_rounded_ratio",
    "expansion_sudden_i64",
    "expansion_sudden_ratio",
    "isa_1932_nozzle_coefficient_i64",
    "isa_1932_nozzle_coefficient_ratio",
    "k_from_pressure_drop_i64",
    "k_from_pressure_drop_ratio",
    "k_to_cv_i64",
    "k_to_cv_ratio",
    "k_to_kv_i64",
    "k_to_kv_ratio",
    "kv_to_cv_i64",
    "kv_to_cv_ratio",
    "kv_to_k_i64",
    "kv_to_k_ratio",
    "long_radius_nozzle_coefficient_i64",
    "long_radius_nozzle_coefficient_ratio",
    "mass_flow_i64",
    "mass_flow_ratio",
    "nozzle_expansibility_i64",
    "nozzle_expansibility_ratio",
    "orifice_coefficient_from_loss_i64",
    "orifice_coefficient_from_loss_ratio",
    "orifice_coefficient_i64",
    "orifice_coefficient_ratio",
    "orifice_expansibility_i64",
    "orifice_expansibility_ratio",
    "orifice_loss_coefficient_i64",
    "orifice_loss_coefficient_ratio",
    "orifice_pressure_loss_i64",
    "orifice_pressure_loss_ratio",
    "orifice_quarter_circle_coefficient_i64",
    "orifice_quarter_circle_coefficient_ratio",
    "pressure_drop_i64",
    "pressure_drop_ratio",
    "venturi_nozzle_coefficient_i64",
    "venturi_nozzle_coefficient_ratio",
]
