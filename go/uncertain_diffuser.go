package fluidfittings

import "math"

func evalDiffuserConical(x []float64, mask uint) Dual {
	v := dvars(x)
	d1, d2, angle, fd := v[0], v[1], v[2], v[3]
	b := d1.Div(d2)
	om2 := b.Mul(b).KSub(1)
	e := om2.Mul(om2)
	h := angle.MulK(math.Pi / 360.0)
	fr := fd.Mul(b.Powf(4.0).KSub(1)).Div(h.Sin().MulK(8.0))
	b4 := b.Powf(4.0)
	highBeta := mask&4 != 0
	switch {
	case mask&2 != 0:
		root := angle.SubK(60.0).DivK(120.0).Sqrt()
		var g Dual
		if highBeta {
			g = root.MulK(0.20).KSub(1.205)
		} else {
			t := b4.KSub(0.0625).MulK(3.28)
			g = t.KSub(1.205).Sub(b4.Mul(b).Mul(b).Mul(root).MulK(12.8))
		}
		return g.Mul(e)
	case mask&1 != 0:
		g := angle.SubK(15.0).MulK(math.Pi / 90.0).Sin().Sqrt().MulK(1.366).SubK(0.170)
		if !highBeta {
			g = g.Sub(b4.KSub(0.0625).Mul(angle.SubK(20.0).DivK(40.0).Sqrt()).MulK(3.28))
		}
		return g.Mul(e).Add(fr)
	default:
		return h.Tan().Powf(1.75).Mul(e).MulK(8.30).Add(fr)
	}
}

var seamsDiffuserConical = []Seam{
	{
		Name:    "angle",
		Q:       func(x []float64) Dual { return dvars(x)[2] },
		C:       20.0,
		Project: func(x []float64) []float64 { return []float64{x[0], x[1], 20.0, x[3]} },
	},
	{
		Name:    "angle",
		Q:       func(x []float64) Dual { return dvars(x)[2] },
		C:       60.0,
		Project: func(x []float64) []float64 { return []float64{x[0], x[1], 60.0, x[3]} },
	},
	{
		Name:    "d1",
		Q:       func(x []float64) Dual { v := dvars(x); return v[0].Div(v[1]) },
		C:       0.5,
		Project: func(x []float64) []float64 { return []float64{x[1] * 0.5, x[1], x[2], x[3]} },
	},
}

// diffuserLimits sets d1 <= d2 at the nominal values.
func diffuserLimits[T Float](limits []Limit, values []T) []Limit {
	if len(values) >= 2 {
		limits[0].Hi, limits[0].HasHi = float64(values[1]), true
		limits[1].Lo, limits[1].HasLo = float64(values[0]), true
	}
	return limits
}

// DiffuserConicalU is DiffuserConical with an uncertainty for each input.
func DiffuserConicalU[T Float](d1, d2, angle, fd Measured[T]) (Uncertain[T], error) {
	v, s := split(d1, d2, angle, fd)
	return DiffuserConicalPropagate(v, s, nil)
}

// DiffuserConicalPropagate is DiffuserConical with the full gradient
// [dd1, dd2, dangle, dfd].
func DiffuserConicalPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := diffuserLimits([]Limit{Above("d1", 0), Above("d2", 0), angleLimit("angle", 180), Above("fd", 0)}, values)
	return runSeams(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return DiffuserConical(v[0], v[1], v[2], v[3]) },
		seamsDiffuserConical, evalDiffuserConical)
}

func evalDiffuserCurved(x []float64, _ uint) Dual {
	v := dvars(x)
	d1, d2, l := v[0], v[1], v[2]
	b := d1.Div(d2)
	t := l.Div(d1)
	t2 := t.Mul(t)
	phi := t.MulK(0.624).KSub(1.01).Add(t2.MulK(0.30)).Sub(t2.Mul(t).MulK(0.074)).Add(t2.Mul(t2).MulK(0.0070))
	om2 := b.Mul(b).KSub(1)
	return phi.Mul(b.Mul(b).MulK(1.3).KSub(1.43)).Mul(om2).Mul(om2)
}

// DiffuserCurvedU is DiffuserCurved with an uncertainty for each input.
func DiffuserCurvedU[T Float](d1, d2, l Measured[T]) (Uncertain[T], error) {
	v, s := split(d1, d2, l)
	return DiffuserCurvedPropagate(v, s, nil)
}

// DiffuserCurvedPropagate is DiffuserCurved with the full gradient [dd1, dd2, dl].
func DiffuserCurvedPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := diffuserLimits([]Limit{Above("d1", 0), Above("d2", 0), Above("l", 0)}, values)
	return runSeams(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return DiffuserCurved(v[0], v[1], v[2]) },
		nil, evalDiffuserCurved)
}

func evalDiffuserPipeReducer(x []float64, _ uint) Dual {
	v := dvars(x)
	d1, d2, l, fd1, fd2 := v[0], v[1], v[2], v[3], v[4]
	z := d2.Sub(d1).Div(l.MulK(1.2))
	b := d1.Div(d2)
	b2 := b.Mul(b)
	t1 := fd1.Mul(l).Div(d1).MulK(0.20)
	t2 := fd1.Mul(l).MulK(1.2).Mul(z.Mul(z).AddK(1.0).Sqrt()).Div(d2.MulK(8.0))
	t3 := fd2.Mul(l.Div(d2)).Mul(b2).Mul(b2).MulK(0.20)
	return t1.Add(t2).Add(t3)
}

// DiffuserPipeReducerU is DiffuserPipeReducer with an uncertainty for each input.
func DiffuserPipeReducerU[T Float](d1, d2, l, fd1, fd2 Measured[T]) (Uncertain[T], error) {
	v, s := split(d1, d2, l, fd1, fd2)
	return DiffuserPipeReducerPropagate(v, s, nil)
}

// DiffuserPipeReducerPropagate is DiffuserPipeReducer with the full gradient
// [dd1, dd2, dl, dfd1, dfd2].
func DiffuserPipeReducerPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := diffuserLimits([]Limit{Above("d1", 0), Above("d2", 0), Above("l", 0), Above("fd1", 0), Above("fd2", 0)}, values)
	return runSeams(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return DiffuserPipeReducer(v[0], v[1], v[2], v[3], v[4]) },
		nil, evalDiffuserPipeReducer)
}
