package fluidfittings

import "math"

// Limit is the range of one input. A bound that is not set is open.
type Limit struct {
	Name         string
	Lo, Hi       float64
	HasLo, HasHi bool
}

// Above returns a range with a lower bound only.
func Above(name string, lo float64) Limit { return Limit{Name: name, Lo: lo, HasLo: true} }

// Free returns a range without bounds.
func Free(name string) Limit { return Limit{Name: name} }

// checkCorrelation checks symmetry, unit diagonal, entries in [-1, 1] and
// positive semidefiniteness (Cholesky with a tolerance).
func checkCorrelation(r [][]float64, n int) error {
	bad := func(reason string) error { return &CorrelationError{Reason: reason} }
	if len(r) != n {
		return bad("has the wrong size")
	}
	for i, row := range r {
		if len(row) != n {
			return bad("has the wrong size")
		}
		for j, x := range row {
			if math.IsNaN(x) || math.IsInf(x, 0) || math.Abs(x) > 1+1e-12 {
				return bad("has an entry that is not in [-1, 1]")
			}
			if math.Abs(x-r[j][i]) > 1e-12 && len(r[j]) == n {
				return bad("is not symmetric")
			}
			if i == j && math.Abs(x-1) > 1e-12 {
				return bad("has a diagonal other than 1")
			}
		}
	}
	return checkSemidefinite(r, n)
}

// checkSemidefinite runs a Cholesky factorisation with a tolerance: a zero
// pivot needs a zero rest of its column.
func checkSemidefinite(r [][]float64, n int) error {
	bad := func(reason string) error { return &CorrelationError{Reason: reason} }
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -1e-10 {
			return bad("is not positive semidefinite")
		}
		piv := 0.0
		if d > 1e-12 {
			piv = math.Sqrt(d)
		}
		for i := j; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			switch {
			case piv > 0:
				l[i][j] = s / piv
			case math.Abs(s) > 1e-9:
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}

// correlationAt returns the pair correlation, using identity when corr is nil.
func correlationAt(corr [][]float64, i, j int) float64 {
	if corr != nil {
		return corr[i][j]
	}
	if i == j {
		return 1
	}
	return 0
}

// stdOf is the standard deviation of the linear form with gradient g:
// variance = sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. A nil corr is
// the identity matrix. An input with u = 0 (exact) contributes nothing.
func stdOf(g, u []float64, corr [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			r := correlationAt(corr, i, j)
			if u[i] == 0 || u[j] == 0 || r == 0 {
				continue
			}
			v += g[i] * g[j] * u[i] * u[j] * r
		}
	}
	if !math.IsNaN(v) && !math.IsInf(v, 0) {
		return math.Sqrt(math.Max(v, 0))
	}
	m := 0.0
	for i := range g {
		m = math.Max(m, math.Abs(g[i]*u[i]))
	}
	if math.IsNaN(m) || math.IsInf(m, 0) || m == 0 {
		return math.NaN()
	}
	scaled := 0.0
	for i := range g {
		for j := range g {
			r := correlationAt(corr, i, j)
			if u[i] == 0 || u[j] == 0 || r == 0 {
				continue
			}
			scaled += (g[i] * u[i] / m) * (g[j] * u[j] / m) * r
		}
	}
	return m * math.Sqrt(math.Max(scaled, 0))
}

func allFinite(v []float64) bool {
	for _, x := range v {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return false
		}
	}
	return true
}

// Propagate is the shared tail of every uncertain function with one output.
//
// plain and plainErr are the result of the plain call on the nominal values;
// they fix the bits of the value and the range checks of the nominal values.
// limits names the inputs and their ranges (one per input). corr is the
// correlation matrix, or nil for the identity. grad returns the exact
// gradient in float64 at the nominal values.
//
// The error is a *StdDevError, a *CorrelationError, the plain error, or the
// *UnavailableError of an output without a correct standard deviation (in
// that case the result also has NaN and the same Err). An input whose
// interval of two standard deviations crosses a limit gives the full result,
// a nil error and a near_limit Warning.
func Propagate[T Float](
	plain T, plainErr error,
	inputs []Measured[T], corr [][]float64, limits []Limit,
	grad func(x []float64) []float64,
) (Uncertain[T], error) {
	n := len(inputs)
	if len(limits) != n {
		return Uncertain[T]{}, &InvalidInputError{Name: "limits", Reason: "one limit for each input"}
	}
	for i, m := range inputs {
		if err := m.Validate(limits[i].Name); err != nil {
			return Uncertain[T]{}, err
		}
	}
	if corr != nil {
		if err := checkCorrelation(corr, n); err != nil {
			return Uncertain[T]{}, err
		}
	}
	if plainErr != nil {
		return Uncertain[T]{}, plainErr
	}
	x := make([]float64, n)
	u := make([]float64, n)
	exact := true
	for i, m := range inputs {
		x[i], u[i] = float64(m.Value), float64(m.StdDev)
		exact = exact && u[i] == 0
	}
	g := grad(x)
	sd := stdOf(g, u, corr)
	if math.IsNaN(sd) || math.IsInf(sd, 0) || !allFinite(g) {
		if exact {
			return Uncertain[T]{Value: plain}, nil
		}
		out := unavailable[T]("the slope is not finite")
		return out, out.Err
	}
	warning := nearLimit(x, u, limits)
	gradient := make([]T, n)
	for i, d := range g {
		gradient[i] = fromF64[T](d)
	}
	return Uncertain[T]{Value: plain, StdDev: fromF64[T](sd), Gradient: gradient, Warning: warning}, nil
}

// nearLimit returns the warning for the first input whose interval of two
// standard deviations crosses a limit of its range. An exact input has none.
func nearLimit(x, u []float64, limits []Limit) *Warning {
	for i := range x {
		if u[i] <= 0 {
			continue
		}
		low := limits[i].HasLo && x[i]-2*u[i] < limits[i].Lo
		high := limits[i].HasHi && x[i]+2*u[i] > limits[i].Hi
		if low || high {
			return &Warning{Kind: WarningNearLimit, Input: limits[i].Name}
		}
	}
	return nil
}
