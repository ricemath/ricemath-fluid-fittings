package fluidfittings

import "math"

func polyM(b Dual) (m, om5 Dual) {
	om2 := b.Mul(b).KSub(1)
	om5 = b.Powf(5.0).KSub(1)
	return om2.MulK(0.215).Add(om5.MulK(0.785)), om5
}

// ratioLimits sets d1 >= d2 and d2 <= d1 at the nominal values.
func ratioLimits[T Float](limits []Limit, values []T) []Limit {
	if len(values) >= 2 {
		limits[0].Lo, limits[0].HasLo = float64(values[1]), true
		limits[1].Hi, limits[1].HasHi = float64(values[0]), true
	}
	return limits
}

func evalContractionSudden(x []float64, _ uint) Dual {
	v := dvars(x)
	m, om5 := polyM(v[1].Div(v[0]))
	l1 := m.MulK(0.622)
	lam := l1.AddK(1.0)
	return om5.Mul(lam).Mul(lam).MulK(0.0696).Add(l1.Mul(l1))
}

// ContractionSuddenU is ContractionSudden with an uncertainty for each input.
func ContractionSuddenU[T Float](d1, d2 Measured[T]) (Uncertain[T], error) {
	v, s := split(d1, d2)
	return ContractionSuddenPropagate(v, s, nil)
}

// ContractionSuddenPropagate is ContractionSudden with the full gradient [dd1, dd2].
func ContractionSuddenPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := ratioLimits([]Limit{Above("d1", 0), Above("d2", 0)}, values)
	return runSeams(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return ContractionSudden(v[0], v[1]) },
		nil, evalContractionSudden)
}

func evalContractionRounded(x []float64, _ uint) Dual {
	v := dvars(x)
	d1, d2, rc := v[0], v[1], v[2]
	b := d2.Div(d1)
	m, om5 := polyM(b)
	r := rc.Div(d2)
	q := r.KSub(1).Div(r.Sqrt().AddK(1.0))
	s := q.MulK(0.30).Add(r.KSub(1).MulK(0.70))
	s2 := s.Mul(s)
	l1 := s2.Mul(s2).Mul(m).MulK(0.622)
	w := b.KSub(1).Add(b.Mul(q))
	lam := l1.AddK(1.0)
	return w.Mul(r.MulK(0.569).KSub(1)).Mul(om5).Mul(lam).Mul(lam).MulK(0.0696).Add(l1.Mul(l1))
}

// ContractionRoundedU is ContractionRounded with an uncertainty for each input.
func ContractionRoundedU[T Float](d1, d2, rc Measured[T]) (Uncertain[T], error) {
	v, s := split(d1, d2, rc)
	return ContractionRoundedPropagate(v, s, nil)
}

// ContractionRoundedPropagate is ContractionRounded with the full gradient [dd1, dd2, drc].
func ContractionRoundedPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := ratioLimits([]Limit{Above("d1", 0), Above("d2", 0), Above("rc", 0)}, values)
	if len(values) == 3 {
		limits[2].Hi, limits[2].HasHi = float64(values[1]), true
	}
	return runSeams(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return ContractionRounded(v[0], v[1], v[2]) },
		nil, evalContractionRounded)
}

func evalContractionConical(x []float64, _ uint) Dual {
	v := dvars(x)
	d1, d2, angle, fd := v[0], v[1], v[2], v[3]
	b := d2.Div(d1)
	m, om5 := polyM(b)
	sh := angle.MulK(math.Pi / 360.0).Sin()
	l1 := angle.DivK(180.0).Powf(0.8).Mul(m).MulK(0.622)
	lam := l1.AddK(1.0)
	return sh.Mul(om5).Mul(lam).Mul(lam).MulK(0.0696).Add(l1.Mul(l1)).
		Add(fd.Mul(b.Powf(4.0).KSub(1)).Div(sh.MulK(8.0)))
}

// ContractionConicalU is ContractionConical with an uncertainty for each input.
func ContractionConicalU[T Float](d1, d2, angle, fd Measured[T]) (Uncertain[T], error) {
	v, s := split(d1, d2, angle, fd)
	return ContractionConicalPropagate(v, s, nil)
}

// ContractionConicalPropagate is ContractionConical with the full gradient
// [dd1, dd2, dangle, dfd].
func ContractionConicalPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := ratioLimits([]Limit{Above("d1", 0), Above("d2", 0), angleLimit("angle", 180), Above("fd", 0)}, values)
	return runSeams(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return ContractionConical(v[0], v[1], v[2], v[3]) },
		nil, evalContractionConical)
}

func evalContractionBeveled(x []float64, mask uint) Dual {
	if mask&1 == 0 {
		return dk(4, 0.0)
	}
	v := dvars(x)
	d1, d2, l, angle := v[0], v[1], v[2], v[3]
	b := d2.Div(d1)
	m, om5 := polyM(b)
	half := angle.MulK(math.Pi / 360.0)
	cb := l.Div(d2).MulK(2.0).Mul(b).Mul(half.Tan()).Div(b.KSub(1))
	power := angle.DivK(180.0).Powf(0.8)
	l1 := cb.Mul(power.SubK(1)).AddK(1.0).Mul(m).MulK(0.622)
	lead := cb.Mul(half.Sin().SubK(1)).AddK(1.0).MulK(0.0696)
	lam := l1.AddK(1.0)
	return lead.Mul(om5).Mul(lam).Mul(lam).Add(l1.Mul(l1))
}

var seamsContractionBeveled = []Seam{{
	Name: "d2",
	Q:    func(x []float64) Dual { v := dvars(x); return v[1].Div(v[0]).Neg() },
	C:    -1.0,
	Project: func(x []float64) []float64 {
		return []float64{x[0], x[0] * (1.0 - 1e-6), x[2], x[3]}
	},
}}

// ContractionBeveledU is ContractionBeveled with an uncertainty for each input.
func ContractionBeveledU[T Float](d1, d2, l, angle Measured[T]) (Uncertain[T], error) {
	v, s := split(d1, d2, l, angle)
	return ContractionBeveledPropagate(v, s, nil)
}

// ContractionBeveledPropagate is ContractionBeveled with the full gradient
// [dd1, dd2, dl, dangle].
func ContractionBeveledPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := ratioLimits([]Limit{Above("d1", 0), Above("d2", 0), Above("l", 0), angleLimit("angle", 180)}, values)
	return runSeams(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return ContractionBeveled(v[0], v[1], v[2], v[3]) },
		seamsContractionBeveled, evalContractionBeveled)
}
