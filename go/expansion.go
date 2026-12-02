package fluidfittings

// ExpansionSudden returns dimensionless upstream-velocity K=(1-(d1/d2)^2)^2
// for a sudden expansion, using a cancellation-safe diameter difference.
// Diameters share a length unit. InvalidInputError checks finite positive d1,
// then d2, then d1<=d2. NoValueError means a nonfinite result.
func ExpansionSudden[T Float](d1 T, d2 T) (T, error) {
	if err := checkPositive("d1", d1); err != nil {
		return 0, err
	}
	if err := checkPositive("d2", d2); err != nil {
		return 0, err
	}
	if d1 > d2 {
		return 0, &InvalidInputError{Name: "d1", Reason: "must not be larger than the other diameter"}
	}
	r := contractionRatio[T]{beta: d1 / d2, oneMinus: (d2 - d1) / d2}
	om2 := r.oneMinusPow(2)
	return value(om2 * om2)
}
