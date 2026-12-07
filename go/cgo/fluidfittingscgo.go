//go:build cgo

package fluidfittingscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm
#include "ricemath_fluidfittings.h"

// The dispatcher shares argument plumbing; every case calls the public C ABI.
#define RM_FUNCTIONS(F) \
 F(cv_to_kv, a[0], out, detail) \
 F(kv_to_cv, a[0], out, detail) \
 F(k_to_kv, a[0], a[1], out, detail) \
 F(kv_to_k, a[0], a[1], out, detail) \
 F(k_to_cv, a[0], a[1], out, detail) \
 F(cv_to_k, a[0], a[1], out, detail) \
 F(change_k_basis, a[0], a[1], a[2], out, detail) \
 F(pressure_drop, a[0], a[1], a[2], out, detail) \
 F(k_from_pressure_drop, a[0], a[1], a[2], out, detail) \
 F(expansion_sudden, a[0], a[1], out, detail) \
 F(entrance_sharp, out, detail) \
 F(exit_normal, out, detail) \
 F(entrance_rounded, a[0], a[1], out, detail) \
 F(entrance_angled, a[0], out, detail) \
 F(entrance_beveled, a[0], a[1], a[2], out, detail) \
 F(entrance_distance, a[0], a[1], out, detail) \
 F(contraction_sudden, a[0], a[1], out, detail) \
 F(contraction_rounded, a[0], a[1], a[2], out, detail) \
 F(contraction_conical, a[0], a[1], a[2], a[3], out, detail) \
 F(diffuser_conical, a[0], a[1], a[2], a[3], out, detail) \
 F(bend_rounded, a[0], a[1], a[2], a[3], out, detail) \
 F(bend_miter, a[0], out, detail) \
 F(orifice_expansibility, a[0], a[1], a[2], a[3], a[4], out, detail) \
 F(orifice_pressure_loss, a[0], a[1], a[2], a[3], out, detail) \
 F(orifice_loss_coefficient, a[0], a[1], a[2], out, detail) \
 F(isa_1932_nozzle_coefficient, a[0], a[1], a[2], out, detail) \
 F(long_radius_nozzle_coefficient, a[0], a[1], a[2], out, detail) \
 F(venturi_nozzle_coefficient, a[0], a[1], out, detail) \
 F(nozzle_expansibility, a[0], a[1], a[2], a[3], a[4], out, detail) \
 F(contraction_beveled, a[0], a[1], a[2], a[3], out, detail) \
 F(diffuser_curved, a[0], a[1], a[2], out, detail) \
 F(diffuser_pipe_reducer, a[0], a[1], a[2], a[3], a[4], out, detail) \
 F(entrance_beveled_orifice, a[0], a[1], a[2], a[3], out, detail) \
 F(orifice_quarter_circle_coefficient, a[0], a[1], out, detail) \
 F(orifice_coefficient_from_loss, a[0], a[1], a[2], out, detail) \
 F(orifice_coefficient, a[0], a[1], a[2], e, out, detail) \
 F(mass_flow, e, a[0], a[1], a[2], a[3], a[4], a[5], out, detail) \
 F(differential_pressure, e, a[0], a[1], a[2], a[3], a[4], a[5], out, detail)
#define RM_ENUM(name, ...) op_##name,
enum { RM_FUNCTIONS(RM_ENUM) };
#define RM_CASE64(name, ...) case op_##name: return rm_fluidfittings_##name(__VA_ARGS__);
#define RM_CASE32(name, ...) case op_##name: return rm_fluidfittings_##name##_f32(__VA_ARGS__);
static int32_t dispatch64(int op, int32_t e, const double *a, double *out, rm_fluidfittings_error_detail *detail) {
 switch (op) { RM_FUNCTIONS(RM_CASE64) default: return RM_FLUIDFITTINGS_UNKNOWN_ERROR; }
}
static int32_t dispatch32(int op, int32_t e, const float *a, float *out, rm_fluidfittings_error_detail *detail) {
 switch (op) { RM_FUNCTIONS(RM_CASE32) default: return RM_FLUIDFITTINGS_UNKNOWN_ERROR; }
}
*/
import "C"

import (
	"fmt"

	pure "github.com/ricemath/ricemath-fluid-fittings-rust/go"
)

// calculate owns all C-boundary storage for one call; no pointer outlives that call.
func calculate[T float32 | float64](op C.int, enum C.int32_t, args ...T) (T, error) {
	var detail C.rm_fluidfittings_error_detail
	var status C.int32_t
	var result T
	var zero T
	switch any(zero).(type) {
	case float32:
		var a [6]C.float
		for i, x := range args {
			a[i] = C.float(x)
		}
		var out C.float
		status = C.dispatch32(op, enum, &a[0], &out, &detail)
		result = T(out)
	case float64:
		var a [6]C.double
		for i, x := range args {
			a[i] = C.double(x)
		}
		var out C.double
		status = C.dispatch64(op, enum, &a[0], &out, &detail)
		result = T(out)
	}
	if status == C.RM_FLUIDFITTINGS_OK {
		return result, nil
	}
	err := statusError(int32(status), C.GoString(&detail.field[0]), C.GoString(&detail.reason[0]))
	if err != nil {
		return 0, err
	}
	return result, nil
}

func statusError(status int32, name, reason string) error {
	switch status & 255 {
	case C.RM_FLUIDFITTINGS_OK:
		return nil
	case C.RM_FLUIDFITTINGS_INVALID_INPUT:
		// field preserves the Rust name even when it differs from the C argument at status/256-1.
		return &pure.InvalidInputError{Name: name, Reason: reason}
	case C.RM_FLUIDFITTINGS_NO_VALUE:
		return &pure.NoValueError{Reason: reason}
	case C.RM_FLUIDFITTINGS_NO_CONVERGENCE:
		return &pure.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("cgo status %d (%s)", int32(status), C.GoString(C.rm_fluidfittings_error_kind_name(C.int32_t(status))))
	}
}

func constant[T float32 | float64](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

func tapCode(taps pure.Taps) C.int32_t {
	if taps < pure.TapsCorner || taps > pure.TapsDAndHalfD {
		return -1
	}
	return C.int32_t(taps)
}

func meterCode(meter pure.Meter) C.int32_t {
	switch meter.Kind {
	case pure.MeterOrifice:
		return tapCode(meter.Taps)
	case pure.MeterIsa1932Nozzle:
		return C.RM_FLUIDFITTINGS_METER_ISA_1932_NOZZLE
	case pure.MeterLongRadiusNozzle:
		return C.RM_FLUIDFITTINGS_METER_LONG_RADIUS_NOZZLE
	case pure.MeterVenturiNozzle:
		return C.RM_FLUIDFITTINGS_METER_VENTURI_NOZZLE
	default:
		return -1
	}
}

// CvToKv calls the Rust cv_to_kv calculation in float64.
func CvToKv(cv float64) (float64, error) {
	return calculate[float64](C.op_cv_to_kv, 0, cv)
}

// CvToKvF32 calls the Rust cv_to_kv calculation in float32.
func CvToKvF32(cv float32) (float32, error) {
	return calculate[float32](C.op_cv_to_kv, 0, cv)
}

// KvToCv calls the Rust kv_to_cv calculation in float64.
func KvToCv(kv float64) (float64, error) {
	return calculate[float64](C.op_kv_to_cv, 0, kv)
}

// KvToCvF32 calls the Rust kv_to_cv calculation in float32.
func KvToCvF32(kv float32) (float32, error) {
	return calculate[float32](C.op_kv_to_cv, 0, kv)
}

// KToKv calls the Rust k_to_kv calculation in float64.
func KToKv(k, d float64) (float64, error) {
	return calculate[float64](C.op_k_to_kv, 0, k, d)
}

// KToKvF32 calls the Rust k_to_kv calculation in float32.
func KToKvF32(k, d float32) (float32, error) {
	return calculate[float32](C.op_k_to_kv, 0, k, d)
}

// KvToK calls the Rust kv_to_k calculation in float64.
func KvToK(kv, d float64) (float64, error) {
	return calculate[float64](C.op_kv_to_k, 0, kv, d)
}

// KvToKF32 calls the Rust kv_to_k calculation in float32.
func KvToKF32(kv, d float32) (float32, error) {
	return calculate[float32](C.op_kv_to_k, 0, kv, d)
}

// KToCv calls the Rust k_to_cv calculation in float64.
func KToCv(k, d float64) (float64, error) {
	return calculate[float64](C.op_k_to_cv, 0, k, d)
}

// KToCvF32 calls the Rust k_to_cv calculation in float32.
func KToCvF32(k, d float32) (float32, error) {
	return calculate[float32](C.op_k_to_cv, 0, k, d)
}

// CvToK calls the Rust cv_to_k calculation in float64.
func CvToK(cv, d float64) (float64, error) {
	return calculate[float64](C.op_cv_to_k, 0, cv, d)
}

// CvToKF32 calls the Rust cv_to_k calculation in float32.
func CvToKF32(cv, d float32) (float32, error) {
	return calculate[float32](C.op_cv_to_k, 0, cv, d)
}

// ChangeKBasis calls the Rust change_k_basis calculation in float64.
func ChangeKBasis(k1, d1, d2 float64) (float64, error) {
	return calculate[float64](C.op_change_k_basis, 0, k1, d1, d2)
}

// ChangeKBasisF32 calls the Rust change_k_basis calculation in float32.
func ChangeKBasisF32(k1, d1, d2 float32) (float32, error) {
	return calculate[float32](C.op_change_k_basis, 0, k1, d1, d2)
}

// PressureDrop calls the Rust pressure_drop calculation in float64.
func PressureDrop(k, rho, v float64) (float64, error) {
	return calculate[float64](C.op_pressure_drop, 0, k, rho, v)
}

// PressureDropF32 calls the Rust pressure_drop calculation in float32.
func PressureDropF32(k, rho, v float32) (float32, error) {
	return calculate[float32](C.op_pressure_drop, 0, k, rho, v)
}

// KFromPressureDrop calls the Rust k_from_pressure_drop calculation in float64.
func KFromPressureDrop(dp, rho, v float64) (float64, error) {
	return calculate[float64](C.op_k_from_pressure_drop, 0, dp, rho, v)
}

// KFromPressureDropF32 calls the Rust k_from_pressure_drop calculation in float32.
func KFromPressureDropF32(dp, rho, v float32) (float32, error) {
	return calculate[float32](C.op_k_from_pressure_drop, 0, dp, rho, v)
}

// ExpansionSudden calls the Rust expansion_sudden calculation in float64.
func ExpansionSudden(d1, d2 float64) (float64, error) {
	return calculate[float64](C.op_expansion_sudden, 0, d1, d2)
}

// ExpansionSuddenF32 calls the Rust expansion_sudden calculation in float32.
func ExpansionSuddenF32(d1, d2 float32) (float32, error) {
	return calculate[float32](C.op_expansion_sudden, 0, d1, d2)
}

// EntranceSharp calls the Rust entrance_sharp calculation in float64.
func EntranceSharp() float64 {
	return constant(calculate[float64](C.op_entrance_sharp, 0))
}

// EntranceSharpF32 calls the Rust entrance_sharp calculation in float32.
func EntranceSharpF32() float32 {
	return constant(calculate[float32](C.op_entrance_sharp, 0))
}

// ExitNormal calls the Rust exit_normal calculation in float64.
func ExitNormal() float64 {
	return constant(calculate[float64](C.op_exit_normal, 0))
}

// ExitNormalF32 calls the Rust exit_normal calculation in float32.
func ExitNormalF32() float32 {
	return constant(calculate[float32](C.op_exit_normal, 0))
}

// EntranceRounded calls the Rust entrance_rounded calculation in float64.
func EntranceRounded(d, rc float64) (float64, error) {
	return calculate[float64](C.op_entrance_rounded, 0, d, rc)
}

// EntranceRoundedF32 calls the Rust entrance_rounded calculation in float32.
func EntranceRoundedF32(d, rc float32) (float32, error) {
	return calculate[float32](C.op_entrance_rounded, 0, d, rc)
}

// EntranceAngled calls the Rust entrance_angled calculation in float64.
func EntranceAngled(angle float64) (float64, error) {
	return calculate[float64](C.op_entrance_angled, 0, angle)
}

// EntranceAngledF32 calls the Rust entrance_angled calculation in float32.
func EntranceAngledF32(angle float32) (float32, error) {
	return calculate[float32](C.op_entrance_angled, 0, angle)
}

// EntranceBeveled calls the Rust entrance_beveled calculation in float64.
func EntranceBeveled(d, l, angle float64) (float64, error) {
	return calculate[float64](C.op_entrance_beveled, 0, d, l, angle)
}

// EntranceBeveledF32 calls the Rust entrance_beveled calculation in float32.
func EntranceBeveledF32(d, l, angle float32) (float32, error) {
	return calculate[float32](C.op_entrance_beveled, 0, d, l, angle)
}

// EntranceDistance calls the Rust entrance_distance calculation in float64.
func EntranceDistance(d, t float64) (float64, error) {
	return calculate[float64](C.op_entrance_distance, 0, d, t)
}

// EntranceDistanceF32 calls the Rust entrance_distance calculation in float32.
func EntranceDistanceF32(d, t float32) (float32, error) {
	return calculate[float32](C.op_entrance_distance, 0, d, t)
}

// ContractionSudden calls the Rust contraction_sudden calculation in float64.
func ContractionSudden(d1, d2 float64) (float64, error) {
	return calculate[float64](C.op_contraction_sudden, 0, d1, d2)
}

// ContractionSuddenF32 calls the Rust contraction_sudden calculation in float32.
func ContractionSuddenF32(d1, d2 float32) (float32, error) {
	return calculate[float32](C.op_contraction_sudden, 0, d1, d2)
}

// ContractionRounded calls the Rust contraction_rounded calculation in float64.
func ContractionRounded(d1, d2, rc float64) (float64, error) {
	return calculate[float64](C.op_contraction_rounded, 0, d1, d2, rc)
}

// ContractionRoundedF32 calls the Rust contraction_rounded calculation in float32.
func ContractionRoundedF32(d1, d2, rc float32) (float32, error) {
	return calculate[float32](C.op_contraction_rounded, 0, d1, d2, rc)
}

// ContractionConical calls the Rust contraction_conical calculation in float64.
func ContractionConical(d1, d2, angle, fd float64) (float64, error) {
	return calculate[float64](C.op_contraction_conical, 0, d1, d2, angle, fd)
}

// ContractionConicalF32 calls the Rust contraction_conical calculation in float32.
func ContractionConicalF32(d1, d2, angle, fd float32) (float32, error) {
	return calculate[float32](C.op_contraction_conical, 0, d1, d2, angle, fd)
}

// DiffuserConical calls the Rust diffuser_conical calculation in float64.
func DiffuserConical(d1, d2, angle, fd float64) (float64, error) {
	return calculate[float64](C.op_diffuser_conical, 0, d1, d2, angle, fd)
}

// DiffuserConicalF32 calls the Rust diffuser_conical calculation in float32.
func DiffuserConicalF32(d1, d2, angle, fd float32) (float32, error) {
	return calculate[float32](C.op_diffuser_conical, 0, d1, d2, angle, fd)
}

// ContractionBeveled calls the Rust contraction_beveled calculation in float64.
func ContractionBeveled(d1, d2, l, angle float64) (float64, error) {
	return calculate[float64](C.op_contraction_beveled, 0, d1, d2, l, angle)
}

// ContractionBeveledF32 calls the Rust contraction_beveled calculation in float32.
func ContractionBeveledF32(d1, d2, l, angle float32) (float32, error) {
	return calculate[float32](C.op_contraction_beveled, 0, d1, d2, l, angle)
}

// DiffuserCurved calls the Rust diffuser_curved calculation in float64.
func DiffuserCurved(d1, d2, l float64) (float64, error) {
	return calculate[float64](C.op_diffuser_curved, 0, d1, d2, l)
}

// DiffuserCurvedF32 calls the Rust diffuser_curved calculation in float32.
func DiffuserCurvedF32(d1, d2, l float32) (float32, error) {
	return calculate[float32](C.op_diffuser_curved, 0, d1, d2, l)
}

// DiffuserPipeReducer calls the Rust diffuser_pipe_reducer calculation in float64.
func DiffuserPipeReducer(d1, d2, l, fd1, fd2 float64) (float64, error) {
	return calculate[float64](C.op_diffuser_pipe_reducer, 0, d1, d2, l, fd1, fd2)
}

// DiffuserPipeReducerF32 calls the Rust diffuser_pipe_reducer calculation in float32.
func DiffuserPipeReducerF32(d1, d2, l, fd1, fd2 float32) (float32, error) {
	return calculate[float32](C.op_diffuser_pipe_reducer, 0, d1, d2, l, fd1, fd2)
}

// EntranceBeveledOrifice calls the Rust entrance_beveled_orifice calculation in float64.
func EntranceBeveledOrifice(d, dO, l, angle float64) (float64, error) {
	return calculate[float64](C.op_entrance_beveled_orifice, 0, d, dO, l, angle)
}

// EntranceBeveledOrificeF32 calls the Rust entrance_beveled_orifice calculation in float32.
func EntranceBeveledOrificeF32(d, dO, l, angle float32) (float32, error) {
	return calculate[float32](C.op_entrance_beveled_orifice, 0, d, dO, l, angle)
}

// OrificeQuarterCircleCoefficient calls the Rust orifice_quarter_circle_coefficient calculation in float64.
func OrificeQuarterCircleCoefficient(d, dO float64) (float64, error) {
	return calculate[float64](C.op_orifice_quarter_circle_coefficient, 0, d, dO)
}

// OrificeQuarterCircleCoefficientF32 calls the Rust orifice_quarter_circle_coefficient calculation in float32.
func OrificeQuarterCircleCoefficientF32(d, dO float32) (float32, error) {
	return calculate[float32](C.op_orifice_quarter_circle_coefficient, 0, d, dO)
}

// OrificeCoefficientFromLoss calls the Rust orifice_coefficient_from_loss calculation in float64.
func OrificeCoefficientFromLoss(d, dO, k float64) (float64, error) {
	return calculate[float64](C.op_orifice_coefficient_from_loss, 0, d, dO, k)
}

// OrificeCoefficientFromLossF32 calls the Rust orifice_coefficient_from_loss calculation in float32.
func OrificeCoefficientFromLossF32(d, dO, k float32) (float32, error) {
	return calculate[float32](C.op_orifice_coefficient_from_loss, 0, d, dO, k)
}

// BendRounded calls the Rust bend_rounded calculation in float64.
func BendRounded(d, rc, angle, fd float64) (float64, error) {
	return calculate[float64](C.op_bend_rounded, 0, d, rc, angle, fd)
}

// BendRoundedF32 calls the Rust bend_rounded calculation in float32.
func BendRoundedF32(d, rc, angle, fd float32) (float32, error) {
	return calculate[float32](C.op_bend_rounded, 0, d, rc, angle, fd)
}

// BendMiter calls the Rust bend_miter calculation in float64.
func BendMiter(angle float64) (float64, error) {
	return calculate[float64](C.op_bend_miter, 0, angle)
}

// BendMiterF32 calls the Rust bend_miter calculation in float32.
func BendMiterF32(angle float32) (float32, error) {
	return calculate[float32](C.op_bend_miter, 0, angle)
}

// OrificeExpansibility calls the Rust orifice_expansibility calculation in float64.
func OrificeExpansibility(d, do, p1, p2, kappa float64) (float64, error) {
	return calculate[float64](C.op_orifice_expansibility, 0, d, do, p1, p2, kappa)
}

// OrificeExpansibilityF32 calls the Rust orifice_expansibility calculation in float32.
func OrificeExpansibilityF32(d, do, p1, p2, kappa float32) (float32, error) {
	return calculate[float32](C.op_orifice_expansibility, 0, d, do, p1, p2, kappa)
}

// OrificePressureLoss calls the Rust orifice_pressure_loss calculation in float64.
func OrificePressureLoss(d, do, c, dp float64) (float64, error) {
	return calculate[float64](C.op_orifice_pressure_loss, 0, d, do, c, dp)
}

// OrificePressureLossF32 calls the Rust orifice_pressure_loss calculation in float32.
func OrificePressureLossF32(d, do, c, dp float32) (float32, error) {
	return calculate[float32](C.op_orifice_pressure_loss, 0, d, do, c, dp)
}

// OrificeLossCoefficient calls the Rust orifice_loss_coefficient calculation in float64.
func OrificeLossCoefficient(d, do, c float64) (float64, error) {
	return calculate[float64](C.op_orifice_loss_coefficient, 0, d, do, c)
}

// OrificeLossCoefficientF32 calls the Rust orifice_loss_coefficient calculation in float32.
func OrificeLossCoefficientF32(d, do, c float32) (float32, error) {
	return calculate[float32](C.op_orifice_loss_coefficient, 0, d, do, c)
}

// Isa1932NozzleCoefficient calls the Rust isa_1932_nozzle_coefficient calculation in float64.
func Isa1932NozzleCoefficient(d, do, reD float64) (float64, error) {
	return calculate[float64](C.op_isa_1932_nozzle_coefficient, 0, d, do, reD)
}

// Isa1932NozzleCoefficientF32 calls the Rust isa_1932_nozzle_coefficient calculation in float32.
func Isa1932NozzleCoefficientF32(d, do, reD float32) (float32, error) {
	return calculate[float32](C.op_isa_1932_nozzle_coefficient, 0, d, do, reD)
}

// LongRadiusNozzleCoefficient calls the Rust long_radius_nozzle_coefficient calculation in float64.
func LongRadiusNozzleCoefficient(d, do, reD float64) (float64, error) {
	return calculate[float64](C.op_long_radius_nozzle_coefficient, 0, d, do, reD)
}

// LongRadiusNozzleCoefficientF32 calls the Rust long_radius_nozzle_coefficient calculation in float32.
func LongRadiusNozzleCoefficientF32(d, do, reD float32) (float32, error) {
	return calculate[float32](C.op_long_radius_nozzle_coefficient, 0, d, do, reD)
}

// VenturiNozzleCoefficient calls the Rust venturi_nozzle_coefficient calculation in float64.
func VenturiNozzleCoefficient(d, do float64) (float64, error) {
	return calculate[float64](C.op_venturi_nozzle_coefficient, 0, d, do)
}

// VenturiNozzleCoefficientF32 calls the Rust venturi_nozzle_coefficient calculation in float32.
func VenturiNozzleCoefficientF32(d, do float32) (float32, error) {
	return calculate[float32](C.op_venturi_nozzle_coefficient, 0, d, do)
}

// NozzleExpansibility calls the Rust nozzle_expansibility calculation in float64.
func NozzleExpansibility(d, do, p1, p2, kappa float64) (float64, error) {
	return calculate[float64](C.op_nozzle_expansibility, 0, d, do, p1, p2, kappa)
}

// NozzleExpansibilityF32 calls the Rust nozzle_expansibility calculation in float32.
func NozzleExpansibilityF32(d, do, p1, p2, kappa float32) (float32, error) {
	return calculate[float32](C.op_nozzle_expansibility, 0, d, do, p1, p2, kappa)
}

// OrificeCoefficient calls the Rust orifice_coefficient calculation in float64.
func OrificeCoefficient(d, do, reD float64, taps pure.Taps) (float64, error) {
	return calculate[float64](C.op_orifice_coefficient, tapCode(taps), d, do, reD)
}

// OrificeCoefficientF32 calls the Rust orifice_coefficient calculation in float32.
func OrificeCoefficientF32(d, do, reD float32, taps pure.Taps) (float32, error) {
	return calculate[float32](C.op_orifice_coefficient, tapCode(taps), d, do, reD)
}

// MassFlow calls the Rust mass_flow calculation in float64.
func MassFlow(meter pure.Meter, d, do, dp, rho, mu, epsilon float64) (float64, error) {
	return calculate[float64](C.op_mass_flow, meterCode(meter), d, do, dp, rho, mu, epsilon)
}

// MassFlowF32 calls the Rust mass_flow calculation in float32.
func MassFlowF32(meter pure.Meter, d, do, dp, rho, mu, epsilon float32) (float32, error) {
	return calculate[float32](C.op_mass_flow, meterCode(meter), d, do, dp, rho, mu, epsilon)
}

// DifferentialPressure calls the Rust differential_pressure calculation in float64.
func DifferentialPressure(meter pure.Meter, d, do, qm, rho, mu, epsilon float64) (float64, error) {
	return calculate[float64](C.op_differential_pressure, meterCode(meter), d, do, qm, rho, mu, epsilon)
}

// DifferentialPressureF32 calls the Rust differential_pressure calculation in float32.
func DifferentialPressureF32(meter pure.Meter, d, do, qm, rho, mu, epsilon float32) (float32, error) {
	return calculate[float32](C.op_differential_pressure, meterCode(meter), d, do, qm, rho, mu, epsilon)
}
