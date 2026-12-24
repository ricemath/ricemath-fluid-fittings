package fluidfittings

import "math"

// orificeSeamD is the pipe diameter where the last term of the
// Reader-Harris/Gallagher coefficient starts (2.8 * 0.0254).
const orificeSeamD = 0.07112

func plateLimit(d float64) Limit {
	l := Above("d_o", 0)
	l.Hi, l.HasHi = d, true
	return l
}

// orificeLimits is d >= d_o and 0 < d_o <= d at the nominal values.
func orificeLimits[T Float](values []T) []Limit {
	if len(values) < 2 {
		return []Limit{Above("d", 0), plateLimit(0)}
	}
	return []Limit{pipeLimit(float64(values[1])), plateLimit(float64(values[0]))}
}

// seamGradientD chooses the gradient near the seam in d: within two standard
// deviations of d the side with the larger variance wins.
func seamGradientD(d, sd float64, u []float64, corr [][]float64, grad func(small bool) []float64) ([]float64, bool) {
	if sd > 0 && math.Abs(d-orificeSeamD) <= 2*sd {
		small, large := grad(true), grad(false)
		if stdOf(small, u, corr) >= stdOf(large, u, corr) {
			return small, true
		}
		return large, true
	}
	return grad(d < orificeSeamD), false
}

// tapLengths returns the tap distances and their slopes in d.
func tapLengths(taps Taps, d float64) (l1, l2, dl1, dl2 float64) {
	switch taps {
	case TapsCorner:
		return 0, 0, 0, 0
	case TapsDAndHalfD:
		return 1.0, 0.47, 0, 0
	case TapsFlange:
		l := 0.0254 / d
		return l, l, -l / d, -l / d
	}
	return 0, 0, 0, 0
}

func coefficientSlopes(d, dO, re float64, taps Taps, small bool) []float64 {
	b := dO / d
	l1, l2, dl1, dl2 := tapLengths(taps, d)
	a := math.Pow(19_000.0*b/re, 0.8)
	aB := 0.8 * a / b
	aRe := -0.8 * a / re
	// Terms 1 and 2.
	cB := 0.0522*b - 1.728*math.Pow(b, 7.0)
	t2 := 0.000_521 * math.Pow(1.0e6*b/re, 0.7)
	cB += 0.7 * t2 / b
	cRe := -0.7 * t2 / re
	// Term 3.
	bb := 0.0188 + 0.0063*a
	pw := math.Pow(b, 3.5)
	qq := math.Pow(1.0e6/re, 0.3)
	cB += 0.0063*aB*pw*qq + bb*3.5*pw/b*qq
	cRe += 0.0063*aRe*pw*qq - bb*pw*0.3*qq/re
	// Term 4.
	tap := 0.043 + 0.08*math.Exp(-10.0*l1) - 0.123*math.Exp(-7.0*l1)
	tapL := -0.8*math.Exp(-10.0*l1) + 0.861*math.Exp(-7.0*l1)
	f := 1.0 - 0.11*a
	b4 := math.Pow(b, 4.0)
	om4 := 1.0 - b4
	g := b4 / om4
	gB := 4.0 * math.Pow(b, 3.0) / (om4 * om4)
	cB += tap*(-0.11*aB)*g + tap*f*gB
	cRe += tap * (-0.11 * aRe) * g
	cL1 := tapL * f * g
	// Term 5.
	m2 := 2.0 * l2 / (1.0 - b)
	e := m2 - 0.8*math.Pow(m2, 1.1)
	eM := 1.0 - 0.88*math.Pow(m2, 0.1)
	m2B := 2.0 * l2 / ((1.0 - b) * (1.0 - b))
	m2L := 2.0 / (1.0 - b)
	cB += -0.031 * (eM*m2B*math.Pow(b, 1.3) + e*1.3*math.Pow(b, 0.3))
	cL2 := -0.031 * eM * m2L * math.Pow(b, 1.3)
	// Term 6, below the seam.
	cDExplicit := 0.0
	if small {
		cB += -0.011 * (2.8 - d/0.0254)
		cDExplicit = -0.011 * (0.75 - b) / 0.0254
	}
	return []float64{-cB*b/d + cDExplicit + cL1*dl1 + cL2*dl2, cB / d, cRe}
}

// OrificeCoefficientU is OrificeCoefficient with an uncertainty for each
// input. The taps are fixed, not uncertain.
func OrificeCoefficientU[T Float](d, dO, reD Measured[T], taps Taps) (Uncertain[T], error) {
	v, s := split(d, dO, reD)
	return OrificeCoefficientPropagate(v, s, taps, nil)
}

// OrificeCoefficientPropagate is OrificeCoefficient with the full gradient
// [dd, dd_o, dre_d]. A pipe diameter within two standard deviations of the
// seam at 0.07112 gives a near_limit warning naming d.
func OrificeCoefficientPropagate[T Float](values, stdDevs []T, taps Taps, corr [][]float64) (Uncertain[T], error) {
	if len(values) != 3 || len(stdDevs) != 3 {
		return Uncertain[T]{}, &InvalidInputError{Name: "values", Reason: "values and std_devs need one entry for each input"}
	}
	u := make([]float64, 3)
	for i, s := range stdDevs {
		u[i] = float64(s)
	}
	near := false
	limits := append(orificeLimits(values), Above("re_d", 0))
	out, err := run(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return OrificeCoefficient(v[0], v[1], v[2], taps) },
		func(x []float64) []float64 {
			g, n := seamGradientD(x[0], u[0], u, corr, func(small bool) []float64 {
				return coefficientSlopes(x[0], x[1], x[2], taps, small)
			})
			near = n
			return g
		})
	if err == nil && near && out.Warning == nil {
		out.Warning = &Warning{Kind: WarningNearLimit, Input: "d"}
	}
	return out, err
}

func expansibilityPolySlope(b float64) float64 {
	return 1.024*b*b*b + 7.44*math.Pow(b, 7.0)
}

// OrificeExpansibilityU is OrificeExpansibility with an uncertainty for each input.
func OrificeExpansibilityU[T Float](d, dO, p1, p2, kappa Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, p1, p2, kappa)
	return OrificeExpansibilityPropagate(v, s, nil)
}

// OrificeExpansibilityPropagate is OrificeExpansibility with the full gradient
// [dd, dd_o, dp1, dp2, dkappa].
func OrificeExpansibilityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := orificeLimits(values)
	if len(values) == 5 {
		limits = append(limits, Above("p1", math.Max(float64(values[3]), 0)), p2Limit(float64(values[2])), Above("kappa", 0))
	}
	return run(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return OrificeExpansibility(v[0], v[1], v[2], v[3], v[4]) },
		func(x []float64) []float64 {
			d, dO, p1, p2, k := x[0], x[1], x[2], x[3], x[4]
			b := dO / d
			b4 := math.Pow(b, 4.0)
			poly := 0.351 + 0.256*b4 + 0.93*b4*b4
			l := math.Log(p2 / p1)
			e := math.Exp(l / k)
			w := 1.0 - e
			db := -expansibilityPolySlope(b) * w
			return []float64{-db * b / d, db / d, -poly * e / (k * p1), poly * e / (k * p2), -poly * e * l / (k * k)}
		})
}

// lossTerms returns 1 - b^4, q, c b^2, the slopes of those in beta and the
// slopes of q and c b^2 in c.
func lossTerms(b, c float64) (om4, q, cb float64, bSlopes [3]float64, cSlopes [2]float64) {
	b2 := b * b
	b3 := b2 * b
	om4 = 1.0 - b2*b2
	cb = c * b2
	q = math.Sqrt(om4 + cb*cb)
	qB := (-4.0*b3 + 4.0*c*c*b3) / (2.0 * q)
	qC := cb * b2 / q
	return om4, q, cb, [3]float64{-4.0 * b3, qB, 2.0 * c * b}, [2]float64{qC, b2}
}

// OrificePressureLossU is OrificePressureLoss with an uncertainty for each input.
func OrificePressureLossU[T Float](d, dO, c, dp Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, c, dp)
	return OrificePressureLossPropagate(v, s, nil)
}

// OrificePressureLossPropagate is OrificePressureLoss with the full gradient
// [dd, dd_o, dc, ddp].
func OrificePressureLossPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := append(orificeLimits(values), Above("c", 0), Above("dp", 0))
	return run(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return OrificePressureLoss(v[0], v[1], v[2], v[3]) },
		func(x []float64) []float64 {
			d, dO, c, dp := x[0], x[1], x[2], x[3]
			b := dO / d
			om4, q, cb, bs, cs := lossTerms(b, c)
			s := q + cb
			f := om4 / (s * s) * dp
			fb := dp * (bs[0]/(s*s) - 2.0*om4*(bs[1]+bs[2])/(s*s*s))
			fc := dp * (-2.0 * om4 * (cs[0] + cs[1]) / (s * s * s))
			return []float64{-fb * b / d, fb / d, fc, f / dp}
		})
}

// OrificeLossCoefficientU is OrificeLossCoefficient with an uncertainty for each input.
func OrificeLossCoefficientU[T Float](d, dO, c Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, c)
	return OrificeLossCoefficientPropagate(v, s, nil)
}

// OrificeLossCoefficientPropagate is OrificeLossCoefficient with the full
// gradient [dd, dd_o, dc].
func OrificeLossCoefficientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := append(orificeLimits(values), Above("c", 0))
	return run(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return OrificeLossCoefficient(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			d, dO, c := x[0], x[1], x[2]
			b := dO / d
			om4, q, cb, bs, cs := lossTerms(b, c)
			s := q + cb
			den := s * cb
			g := om4 / den
			gb := bs[0]/den - om4*((bs[1]+bs[2])*cb+s*bs[2])/(den*den)
			gc := -om4 * ((cs[0]+cs[1])*cb + s*cs[1]) / (den * den)
			return []float64{-2.0 * g * gb * b / d, 2.0 * g * gb / d, 2.0 * g * gc}
		})
}

// OrificeQuarterCircleCoefficientU is OrificeQuarterCircleCoefficient with an
// uncertainty for each input.
func OrificeQuarterCircleCoefficientU[T Float](d, dO Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO)
	return OrificeQuarterCircleCoefficientPropagate(v, s, nil)
}

// OrificeQuarterCircleCoefficientPropagate is OrificeQuarterCircleCoefficient
// with the full gradient [dd, dd_o].
func OrificeQuarterCircleCoefficientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, orificeLimits(values),
		func(v []T) (T, error) { return OrificeQuarterCircleCoefficient(v[0], v[1]) },
		func(x []float64) []float64 {
			d, dO := x[0], x[1]
			b := dO / d
			db := (4.5252*b-2.32316)*b + 0.3309
			return []float64{-db * b / d, db / d}
		})
}

// OrificeCoefficientFromLossU is OrificeCoefficientFromLoss with an uncertainty for each input.
func OrificeCoefficientFromLossU[T Float](d, dO, k Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, k)
	return OrificeCoefficientFromLossPropagate(v, s, nil)
}

// OrificeCoefficientFromLossPropagate is OrificeCoefficientFromLoss with the
// full gradient [dd, dd_o, dk].
func OrificeCoefficientFromLossPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := append(orificeLimits(values), Above("k", 0))
	return run(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return OrificeCoefficientFromLoss(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			d, dO, k := x[0], x[1], x[2]
			b := dO / d
			b4 := math.Pow(b, 4.0)
			c := math.Sqrt((1.0 - b4) / (b4 * (k + 2.0*math.Sqrt(k))))
			db := 0.5 * c * (-4.0*math.Pow(b, 3.0)/(1.0-b4) - 4.0/b)
			dk := -0.5 * c * (1.0 + 1.0/math.Sqrt(k)) / (k + 2.0*math.Sqrt(k))
			return []float64{-db * b / d, db / d, dk}
		})
}
