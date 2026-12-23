package fluidfittings

// run is the shared body of the Propagate form of every in-scope function.
// plain computes the plain call from the nominal values.
func run[T Float](
	values, stdDevs []T, corr [][]float64, limits []Limit,
	plain func(v []T) (T, error), grad func(x []float64) []float64,
) (Uncertain[T], error) {
	n := len(limits)
	if len(values) != n || len(stdDevs) != n {
		return Uncertain[T]{}, &InvalidInputError{Name: "values", Reason: "values and std_devs need one entry for each input"}
	}
	in := make([]Measured[T], n)
	for i := range in {
		in[i] = Measured[T]{Value: values[i], StdDev: stdDevs[i]}
	}
	p, err := plain(values)
	return Propagate(p, err, in, corr, limits, grad)
}

// split returns the values and the standard deviations of the inputs.
func split[T Float](ms ...Measured[T]) (values, stdDevs []T) {
	values, stdDevs = make([]T, len(ms)), make([]T, len(ms))
	for i, m := range ms {
		values[i], stdDevs[i] = m.Value, m.StdDev
	}
	return values, stdDevs
}

// angleLimit is the range (0, hi] of an angle in degrees.
func angleLimit(name string, hi float64) Limit {
	l := Above(name, 0)
	l.Hi, l.HasHi = hi, true
	return l
}
