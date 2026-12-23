package fluidfittings

import "math"

// dk is a constant with n zero partial derivatives.
func dk(n int, v float64) Dual { return Dual{V: v, D: make([]float64, n)} }

// dvars returns one variable for each entry of x, with a unit derivative.
func dvars(x []float64) []Dual {
	out := make([]Dual, len(x))
	for i, v := range x {
		out[i] = dk(len(x), v)
		out[i].D[i] = 1
	}
	return out
}

func (d Dual) zip(o Dual, v float64, f func(a, b float64) float64) Dual {
	out := Dual{V: v, D: make([]float64, len(d.D))}
	for i := range out.D {
		out.D[i] = f(d.D[i], o.D[i])
	}
	return out
}

func (d Dual) chain(f, df float64) Dual { return Dual{V: f, D: scaled(d.D, df)} }

// Add returns d + o.
func (d Dual) Add(o Dual) Dual {
	return d.zip(o, d.V+o.V, func(a, b float64) float64 { return a + b })
}

// Sub returns d - o.
func (d Dual) Sub(o Dual) Dual {
	return d.zip(o, d.V-o.V, func(a, b float64) float64 { return a - b })
}

// Mul returns d * o.
func (d Dual) Mul(o Dual) Dual {
	a, b := d.V, o.V
	return d.zip(o, a*b, func(da, db float64) float64 { return da*b + a*db })
}

// Div returns d / o.
func (d Dual) Div(o Dual) Dual {
	a, b := d.V, o.V
	return d.zip(o, a/b, func(da, db float64) float64 { return (da*b - a*db) / (b * b) })
}

// AddK returns d + k for a constant k.
func (d Dual) AddK(k float64) Dual { return d.Add(dk(len(d.D), k)) }

// SubK returns d - k for a constant k.
func (d Dual) SubK(k float64) Dual { return d.Sub(dk(len(d.D), k)) }

// MulK returns d * k for a constant k.
func (d Dual) MulK(k float64) Dual { return d.Mul(dk(len(d.D), k)) }

// DivK returns d / k for a constant k.
func (d Dual) DivK(k float64) Dual { return d.Div(dk(len(d.D), k)) }

// KSub returns k - d for a constant k.
func (d Dual) KSub(k float64) Dual { return dk(len(d.D), k).Sub(d) }

// KDiv returns k / d for a constant k.
func (d Dual) KDiv(k float64) Dual { return dk(len(d.D), k).Div(d) }

// Neg returns -d.
func (d Dual) Neg() Dual { return dk(len(d.D), 0).Sub(d) }

// Sqrt returns the square root of d.
func (d Dual) Sqrt() Dual {
	r := math.Sqrt(d.V)
	return d.chain(r, 0.5/r)
}

// Sin returns the sine of d (radians).
func (d Dual) Sin() Dual { return d.chain(math.Sin(d.V), math.Cos(d.V)) }

// Cos returns the cosine of d (radians).
func (d Dual) Cos() Dual { return d.chain(math.Cos(d.V), -math.Sin(d.V)) }

// Tan returns the tangent of d (radians).
func (d Dual) Tan() Dual {
	t := math.Tan(d.V)
	return d.chain(t, 1.0+t*t)
}

// Powf returns d to the constant power e.
func (d Dual) Powf(e float64) Dual {
	return d.chain(math.Pow(d.V, e), e*math.Pow(d.V, e-1.0))
}

// Pow returns d to the power e, where e is a dual.
func (d Dual) Pow(e Dual) Dual {
	p := math.Pow(d.V, e.V)
	ln := math.Log(d.V)
	out := Dual{V: p, D: make([]float64, len(d.D))}
	for i := range out.D {
		out.D[i] = p * (e.D[i]*ln + e.V*d.D[i]/d.V)
	}
	return out
}

// runSeams is run with the seam rules of PropagateSeams.
func runSeams[T Float](
	values, stdDevs []T, corr [][]float64, limits []Limit,
	plain func(v []T) (T, error), seams []Seam, eval Eval,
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
	return PropagateSeams(p, err, in, corr, limits, seams, eval)
}
