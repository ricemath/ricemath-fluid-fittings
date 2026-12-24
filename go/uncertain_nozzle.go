package fluidfittings

import "math"

// throatLimit is 0 < d_o <= d at the nominal pipe diameter d.
func throatLimit(d float64) Limit {
	l := Above("d_o", 0)
	l.Hi, l.HasHi = d, true
	return l
}

// pipeLimit is d >= d_o at the nominal throat diameter d_o.
func pipeLimit(dO float64) Limit { return Above("d", dO) }

// IsaNozzleLimits returns the limits of d and d_o for the nominal values.
func nozzleLimits[T Float](values []T) []Limit {
	if len(values) < 2 {
		return []Limit{Above("d", 0), throatLimit(0)}
	}
	return []Limit{pipeLimit(float64(values[1])), throatLimit(float64(values[0]))}
}

// Isa1932NozzleCoefficientU is Isa1932NozzleCoefficient with an uncertainty for each input.
func Isa1932NozzleCoefficientU[T Float](d, dO, reD Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, reD)
	return Isa1932NozzleCoefficientPropagate(v, s, nil)
}

// Isa1932NozzleCoefficientPropagate is Isa1932NozzleCoefficient with the full
// gradient [dd, dd_o, dre_d].
func Isa1932NozzleCoefficientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := append(nozzleLimits(values), Above("re_d", 0))
	return run(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return Isa1932NozzleCoefficient(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			d, dO, reD := x[0], x[1], x[2]
			b := dO / d
			q := math.Pow(1.0e6/reD, 1.15)
			slope := 0.00175*b*b - 0.0033*math.Pow(b, 4.15)
			db := -0.2262*4.1*math.Pow(b, 3.1) -
				(0.0035*b-0.0033*4.15*math.Pow(b, 3.15))*q
			return []float64{-db * b / d, db / d, slope * 1.15 * q / reD}
		})
}

// LongRadiusNozzleCoefficientU is LongRadiusNozzleCoefficient with an uncertainty for each input.
func LongRadiusNozzleCoefficientU[T Float](d, dO, reD Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, reD)
	return LongRadiusNozzleCoefficientPropagate(v, s, nil)
}

// LongRadiusNozzleCoefficientPropagate is LongRadiusNozzleCoefficient with the
// full gradient [dd, dd_o, dre_d].
func LongRadiusNozzleCoefficientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := append(nozzleLimits(values), Above("re_d", 0))
	return run(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return LongRadiusNozzleCoefficient(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			d, dO, reD := x[0], x[1], x[2]
			b := dO / d
			r := math.Sqrt(b * 1.0e6 / reD)
			db := -0.00653 * r / (2.0 * b)
			return []float64{-db * b / d, db / d, 0.00653 * r / (2.0 * reD)}
		})
}

// VenturiNozzleCoefficientU is VenturiNozzleCoefficient with an uncertainty for each input.
func VenturiNozzleCoefficientU[T Float](d, dO Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO)
	return VenturiNozzleCoefficientPropagate(v, s, nil)
}

// VenturiNozzleCoefficientPropagate is VenturiNozzleCoefficient with the full
// gradient [dd, dd_o].
func VenturiNozzleCoefficientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, nozzleLimits(values),
		func(v []T) (T, error) { return VenturiNozzleCoefficient(v[0], v[1]) },
		func(x []float64) []float64 {
			d, dO := x[0], x[1]
			b := dO / d
			db := -0.196 * 4.5 * math.Pow(b, 3.5)
			return []float64{-db * b / d, db / d}
		})
}

func p1Limit(p2 float64) Limit { return Above("p1", math.Max(p2, 0)) }

func p2Limit(p1 float64) Limit {
	l := Above("p2", 0)
	l.Hi, l.HasHi = p1, true
	return l
}

// expansibilitySlopes returns the slopes of an expansibility eps with respect
// to beta, p1, p2 and kappa.
func expansibilitySlopes(eps, b, p1, p2, k float64) (dBeta, dP1, dP2, dKappa float64) {
	u := (p1 - p2) / p1
	b4 := b * b * b * b
	om4 := 1.0 - b4
	var sBeta, sU, sKappa float64
	if u < 1e-7 {
		sU = -1.5/k - 2.0*b4/(k*om4)
	} else {
		t := math.Log1p(-u)
		g := math.Exp(2.0 * t / k)
		sBeta = -4.0*b*b*b/om4 + 4.0*b*b*b*g/(1.0-b4*g)
		den := 1.0 - b4*g
		h := math.Exp(t * (k - 1.0) / k)
		w := -math.Expm1(t * (k - 1.0) / k)
		dt := 2.0/k + 2.0*b4*g/(k*den) - h*(k-1.0)/(k*w)
		sU = -dt/(1.0-u) - 1.0/u
		sKappa = 1.0/k - 1.0/(k-1.0) - 2.0*t/(k*k) - b4*g*2.0*t/(k*k)/den - h*t/(k*k*w)
	}
	half := eps / 2.0
	return half * sBeta, half * sU * p2 / (p1 * p1), -half * sU / p1, half * sKappa
}

// NozzleExpansibilityU is NozzleExpansibility with an uncertainty for each input.
func NozzleExpansibilityU[T Float](d, dO, p1, p2, kappa Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, p1, p2, kappa)
	return NozzleExpansibilityPropagate(v, s, nil)
}

// NozzleExpansibilityPropagate is NozzleExpansibility with the full gradient
// [dd, dd_o, dp1, dp2, dkappa].
func NozzleExpansibilityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	limits := nozzleLimits(values)
	if len(values) == 5 {
		limits = append(limits, p1Limit(float64(values[3])), p2Limit(float64(values[2])), Above("kappa", 1))
	}
	return run(values, stdDevs, corr, limits,
		func(v []T) (T, error) { return NozzleExpansibility(v[0], v[1], v[2], v[3], v[4]) },
		func(x []float64) []float64 {
			d, dO, p1, p2, kappa := x[0], x[1], x[2], x[3], x[4]
			eps, err := NozzleExpansibility(d, dO, p1, p2, kappa)
			if err != nil {
				eps = 1.0
			}
			de, dp1, dp2, dk := expansibilitySlopes(eps, dO/d, p1, p2, kappa)
			return []float64{-de * (dO / d) / d, de / d, dp1, dp2, dk}
		})
}
