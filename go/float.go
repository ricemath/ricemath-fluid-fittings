package fluidfittings

import "math"

// abs is exact and sqrt is correctly rounded, including for float32, matching
// libm bits. The other math wrappers use algorithms other than Rust libm;
// float32 is computed in float64 then rounded, with agreement measured by fixtures.
func abs[T Float](x T) T  { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T  { return T(math.Exp(float64(x))) }

//nolint:revive // Match the Rust trait method named by the port contract.
func exp_m1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T     { return T(math.Log(float64(x))) }

//nolint:revive // Match the Rust trait method named by the port contract.
func ln_1p[T Float](x T) T         { return T(math.Log1p(float64(x))) }
func powf[T Float](x, e T) T       { return T(math.Pow(float64(x), float64(e))) }
func sin[T Float](x T) T           { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T           { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T           { return T(math.Tan(float64(x))) }
func fromF64[T Float](v float64) T { return T(v) }
func is32[T Float]() bool          { return fromF64[T](1+0x1p-30) == 1 }
func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func isFinite[T Float](v T) bool { return !math.IsNaN(float64(v)) && !math.IsInf(float64(v), 0) }
func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
}

func checkNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and at least 0"}
}

func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite"}
}

func value[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
}
