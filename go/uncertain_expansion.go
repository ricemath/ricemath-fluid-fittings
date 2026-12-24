package fluidfittings

// ExpansionSuddenU is ExpansionSudden with an uncertainty for each input.
func ExpansionSuddenU[T Float](d1, d2 Measured[T]) (Uncertain[T], error) {
	v, s := split(d1, d2)
	return ExpansionSuddenPropagate(v, s, nil)
}

// ExpansionSuddenPropagate is ExpansionSudden with the full gradient [dd1, dd2].
func ExpansionSuddenPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := []Limit{Above("d1", 0), Above("d2", 0)}
	if len(values) == 2 {
		// d1 <= d2 is a limit of d1 at the nominal d2.
		limits[0].Hi, limits[0].HasHi = float64(values[1]), true
	}
	return run(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return ExpansionSudden(v[0], v[1]) },
		func(x []float64) []float64 {
			a, b := x[0], x[1]
			om := 1.0 - a*a/(b*b)
			return []float64{-4.0 * om * a / (b * b), 4.0 * om * a * a / (b * b * b)}
		})
}
