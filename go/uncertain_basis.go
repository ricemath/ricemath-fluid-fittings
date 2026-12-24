package fluidfittings

// ChangeKBasisU is ChangeKBasis with an uncertainty for each input.
func ChangeKBasisU[T Float](k1, d1, d2 Measured[T]) (Uncertain[T], error) {
	v, s := split(k1, d1, d2)
	return ChangeKBasisPropagate(v, s, nil)
}

// ChangeKBasisPropagate is ChangeKBasis with the full gradient [dk1, dd1, dd2]
// and an optional correlation matrix (nil is the identity).
func ChangeKBasisPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{Above("k1", 0), Above("d1", 0), Above("d2", 0)},
		func(v []T) (T, error) { return ChangeKBasis(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			k, a, b := x[0], x[1], x[2]
			r4 := (b / a) * (b / a) * (b / a) * (b / a)
			return []float64{r4, -4.0 * k * r4 / a, 4.0 * k * r4 / b}
		})
}

// PressureDropU is PressureDrop with an uncertainty for each input.
func PressureDropU[T Float](k, rho, v Measured[T]) (Uncertain[T], error) {
	x, s := split(k, rho, v)
	return PressureDropPropagate(x, s, nil)
}

// PressureDropPropagate is PressureDrop with the full gradient [dk, drho, dv].
func PressureDropPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{Above("k", 0), Above("rho", 0), Free("v")},
		func(v []T) (T, error) { return PressureDrop(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			k, rho, v := x[0], x[1], x[2]
			return []float64{rho * v * v * 0.5, k * v * v * 0.5, k * rho * v}
		})
}

// KFromPressureDropU is KFromPressureDrop with an uncertainty for each input.
func KFromPressureDropU[T Float](dp, rho, v Measured[T]) (Uncertain[T], error) {
	x, s := split(dp, rho, v)
	return KFromPressureDropPropagate(x, s, nil)
}

// KFromPressureDropPropagate is KFromPressureDrop with the full gradient [ddp, drho, dv].
func KFromPressureDropPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{Above("dp", 0), Above("rho", 0), Free("v")},
		func(v []T) (T, error) { return KFromPressureDrop(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			dp, rho, v := x[0], x[1], x[2]
			q := rho * v * v
			return []float64{2.0 / q, -2.0 * dp / (rho * q), -4.0 * dp / (rho * v * v * v)}
		})
}
