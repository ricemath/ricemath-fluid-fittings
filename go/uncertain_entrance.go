package fluidfittings

import "math"

func evalEntranceRounded(x []float64, mask uint) Dual {
	if mask&1 != 0 {
		return dk(2, 0.03)
	}
	v := dvars(x)
	d, rc := v[0], v[1]
	r := rc.Div(d)
	om := r.KSub(1)
	s := om.MulK(0.30).Div(r.Sqrt().AddK(1.0)).Add(om.MulK(0.70))
	s2 := s.Mul(s)
	l1 := s2.Mul(s2).MulK(0.622)
	lam := l1.AddK(1.0)
	return r.MulK(0.569).KSub(1).Mul(lam).Mul(lam).MulK(0.0696).Add(l1.Mul(l1))
}

var seamsEntranceRounded = []Seam{{
	Name: "rc",
	Q:    func(x []float64) Dual { v := dvars(x); return v[1].Div(v[0]) },
	C:    1.0,
	Project: func(x []float64) []float64 {
		return []float64{x[0], x[0]}
	},
}}

// EntranceRoundedU is EntranceRounded with an uncertainty for each input.
func EntranceRoundedU[T Float](d, rc Measured[T]) (Uncertain[T], error) {
	v, s := split(d, rc)
	return EntranceRoundedPropagate(v, s, nil)
}

// EntranceRoundedPropagate is EntranceRounded with the full gradient [dd, drc].
func EntranceRoundedPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return runSeams(values, stdDevs, corr, []Limit{Above("d", 0), Above("rc", 0)},
		func(v []T) (T, error) { return EntranceRounded(v[0], v[1]) },
		seamsEntranceRounded, evalEntranceRounded)
}

func evalEntranceAngled(x []float64, _ uint) Dual {
	angle := dvars(x)[0]
	c := angle.MulK(math.Pi / 180.0).Cos()
	return c.Mul(c.MulK(0.20).AddK(0.30)).AddK(0.57)
}

// EntranceAngledU is EntranceAngled with an uncertainty for the angle.
func EntranceAngledU[T Float](angle Measured[T]) (Uncertain[T], error) {
	v, s := split(angle)
	return EntranceAngledPropagate(v, s, nil)
}

// EntranceAngledPropagate is EntranceAngled with the full gradient [dangle].
func EntranceAngledPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return runSeams(values, stdDevs, corr, []Limit{angleLimit("angle", 90)},
		func(v []T) (T, error) { return EntranceAngled(v[0]) },
		nil, evalEntranceAngled)
}

func evalEntranceBeveled(x []float64, _ uint) Dual {
	v := dvars(x)
	d, l, angle := v[0], v[1], v[2]
	xr := l.Div(d)
	a := angle.DivK(90.0)
	cb := a.KSub(1).Mul(a.Pow(xr.AddK(1.0).KDiv(1.0)))
	expo := xr.Powf(0.25).KSub(1).DivK(2.0)
	l1 := cb.Mul(xr.Pow(expo)).MulK(1.5).KSub(1).MulK(0.622)
	lam := l1.AddK(1.0)
	return cb.Mul(xr).KSub(1).Mul(lam).Mul(lam).MulK(0.0696).Add(l1.Mul(l1))
}

// EntranceBeveledU is EntranceBeveled with an uncertainty for each input.
func EntranceBeveledU[T Float](d, l, angle Measured[T]) (Uncertain[T], error) {
	v, s := split(d, l, angle)
	return EntranceBeveledPropagate(v, s, nil)
}

// EntranceBeveledPropagate is EntranceBeveled with the full gradient [dd, dl, dangle].
func EntranceBeveledPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return runSeams(values, stdDevs, corr,
		[]Limit{Above("d", 0), Above("l", 0), angleLimit("angle", 90)},
		func(v []T) (T, error) { return EntranceBeveled(v[0], v[1], v[2]) },
		nil, evalEntranceBeveled)
}

func evalEntranceBeveledOrifice(x []float64, _ uint) Dual {
	v := dvars(x)
	d, dO, l, angle := v[0], v[1], v[2], v[3]
	b := dO.Div(d)
	t := l.Div(dO)
	g := angle.DivK(90.0)
	cb := g.KSub(1).Mul(g.Pow(t.AddK(1.0).KDiv(1.0)))
	expo := t.Powf(0.25).KSub(1).DivK(2.0)
	lam := cb.Mul(t.Pow(expo)).KSub(1).MulK(0.622).AddK(1.0)
	delta := lam.Sub(b.Mul(b))
	return cb.Mul(t).KSub(1).Mul(lam).Mul(lam).MulK(0.0696).Add(delta.Mul(delta))
}

// EntranceBeveledOrificeU is EntranceBeveledOrifice with an uncertainty for each input.
func EntranceBeveledOrificeU[T Float](d, dO, l, angle Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, l, angle)
	return EntranceBeveledOrificePropagate(v, s, nil)
}

// EntranceBeveledOrificePropagate is EntranceBeveledOrifice with the full
// gradient [dd, dd_o, dl, dangle].
func EntranceBeveledOrificePropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := []Limit{Above("d", 0), Above("d_o", 0), Above("l", 0), angleLimit("angle", 90)}
	if len(values) == 4 {
		limits[0].Lo, limits[0].HasLo = float64(values[1]), true
		limits[1].Hi, limits[1].HasHi = float64(values[0]), true
	}
	return runSeams(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return EntranceBeveledOrifice(v[0], v[1], v[2], v[3]) },
		nil, evalEntranceBeveledOrifice)
}

func evalEntranceDistance(x []float64, mask uint) Dual {
	if mask&1 != 0 {
		return dk(2, 0.57)
	}
	v := dvars(x)
	r := v[1].Div(v[0])
	return dk(2, 1.12).Add(r.Mul(dk(2, -22.0).Add(r.Mul(dk(2, 216.0).Add(r.MulK(80.0))))))
}

var seamsEntranceDistance = []Seam{{
	Name: "t",
	Q:    func(x []float64) Dual { v := dvars(x); return v[1].Div(v[0]) },
	C:    0.05,
	Project: func(x []float64) []float64 {
		return []float64{x[0], x[0] * 0.05}
	},
}}

// EntranceDistanceU is EntranceDistance with an uncertainty for each input.
func EntranceDistanceU[T Float](d, t Measured[T]) (Uncertain[T], error) {
	v, s := split(d, t)
	return EntranceDistancePropagate(v, s, nil)
}

// EntranceDistancePropagate is EntranceDistance with the full gradient [dd, dt].
func EntranceDistancePropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return runSeams(values, stdDevs, corr, []Limit{Above("d", 0), Above("t", 0)},
		func(v []T) (T, error) { return EntranceDistance(v[0], v[1]) },
		seamsEntranceDistance, evalEntranceDistance)
}
