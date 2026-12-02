package fluidfittings

// ChangeKBasis returns dimensionless K2 = k1*(d2/d1)^4. Diameters use one
// common length unit. InvalidInputError names the first invalid argument:
// k1 must be finite and nonnegative; d1 and d2 finite and positive.
// NoValueError indicates a nonfinite result.
func ChangeKBasis[T Float](k1 T, d1 T, d2 T) (T, error) {
	if err := checkNonNegative("k1", k1); err != nil {
		return 0, err
	}
	if err := checkPositive("d1", d1); err != nil {
		return 0, err
	}
	if err := checkPositive("d2", d2); err != nil {
		return 0, err
	}
	r := d2 / d1
	s := r * r
	return value(k1 * (s * s))
}

// PressureDrop returns dp = k*rho*v^2/2 in Pa, with rho in kg/m³ and v in m/s.
// InvalidInputError names the first invalid argument: k must be finite and
// nonnegative, rho finite and positive, and v finite (either sign or zero).
// NoValueError indicates a nonfinite result.
func PressureDrop[T Float](k T, rho T, v T) (T, error) {
	if err := checkNonNegative("k", k); err != nil {
		return 0, err
	}
	if err := checkPositive("rho", rho); err != nil {
		return 0, err
	}
	if err := checkFinite("v", v); err != nil {
		return 0, err
	}
	return value(k * rho * (v * v) * T(0.5))
}

// KFromPressureDrop returns dimensionless K = 2*dp/(rho*v^2), with dp in Pa,
// rho in kg/m³ and v in m/s. InvalidInputError names the first invalid argument:
// dp must be finite and nonnegative, rho finite and positive, v finite and nonzero.
// NoValueError indicates a nonfinite result.
func KFromPressureDrop[T Float](dp T, rho T, v T) (T, error) {
	if err := checkNonNegative("dp", dp); err != nil {
		return 0, err
	}
	if err := checkPositive("rho", rho); err != nil {
		return 0, err
	}
	if err := checkFinite("v", v); err != nil {
		return 0, err
	}
	if abs(v) <= 0 {
		return 0, &InvalidInputError{Name: "v", Reason: "must not be 0"}
	}
	return value(dp * T(2) / (rho * (v * v)))
}
