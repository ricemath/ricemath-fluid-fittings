package fluidfittings

import "math"

func flowLimits(name string, d, dO float64) []Limit {
	eps := Above("epsilon", 0)
	eps.Hi, eps.HasHi = 1.0, true
	return []Limit{
		Above("d", dO), plateLimit(d), Above(name, 0), Above("rho", 0), Above("mu", 0), eps,
	}
}

// meterSlopes returns the coefficient and its slopes in d, d_o and Re.
func meterSlopes(meter Meter, d, dO, re float64, small bool) (coef float64, slopes []float64) {
	b := dO / d
	nan := math.NaN()
	switch meter.Kind {
	case MeterOrifice:
		c, err := OrificeCoefficient(d, dO, re, meter.Taps)
		if err != nil {
			c = nan
		}
		return c, coefficientSlopes(d, dO, re, meter.Taps, small)
	case MeterIsa1932Nozzle:
		q := math.Pow(1.0e6/re, 1.15)
		slope := 0.00175*b*b - 0.0033*math.Pow(b, 4.15)
		db := -0.2262*4.1*math.Pow(b, 3.1) - (0.0035*b-0.0033*4.15*math.Pow(b, 3.15))*q
		c, err := Isa1932NozzleCoefficient(d, dO, re)
		if err != nil {
			c = nan
		}
		return c, []float64{-db * b / d, db / d, slope * 1.15 * q / re}
	case MeterLongRadiusNozzle:
		r := math.Sqrt(b * 1.0e6 / re)
		db := -0.00653 * r / (2.0 * b)
		c, err := LongRadiusNozzleCoefficient(d, dO, re)
		if err != nil {
			c = nan
		}
		return c, []float64{-db * b / d, db / d, 0.00653 * r / (2.0 * re)}
	case MeterVenturiNozzle:
		return venturiSlopes(d, dO)
	default:
		return venturiSlopes(d, dO)
	}
}

// venturiSlopes returns the Venturi nozzle coefficient and its slopes.
func venturiSlopes(d, dO float64) (coef float64, slopes []float64) {
	b := dO / d
	db := -0.196 * 4.5 * math.Pow(b, 3.5)
	c, err := VenturiNozzleCoefficient(d, dO)
	if err != nil {
		c = math.NaN()
	}
	return c, []float64{-db * b / d, db / d, 0.0}
}

func flowSlopes(meter Meter, x []float64, mass, small bool) []float64 {
	d, dO, load, rho, mu, eps := x[0], x[1], x[2], x[3], x[4], x[5]
	b := dO / d
	b3 := b * b * b
	om4 := 1.0 - b*b3
	// Log slopes of h = eps pi/4 d_o^2 / sqrt(om4) for d and d_o.
	hD := -2.0 * b * b3 / (d * om4)
	hDo := 2.0/dO + 2.0*b3/(d*om4)
	if mass {
		q, err := MassFlow(meter, d, dO, load, rho, mu, eps)
		if err != nil {
			q = math.NaN()
		}
		re := 4.0 * q / (math.Pi * d * mu)
		c, s := meterSlopes(meter, d, dO, re, small)
		cd, cdo, cre := s[0], s[1], s[2]
		w := q / c
		den := 1.0 - w*cre*re/q
		cdTot := cd - cre*re/d
		cmuTot := -cre * re / mu
		return []float64{
			(w*hD*c + w*cdTot) / den,
			(w*hDo*c + w*cdo) / den,
			w * c / (2.0 * load) / den,
			w * c / (2.0 * rho) / den,
			w * cmuTot / den,
			w * c / eps / den,
		}
	}
	re := 4.0 * load / (math.Pi * d * mu)
	c, s := meterSlopes(meter, d, dO, re, small)
	cd, cdo, cre := s[0], s[1], s[2]
	h := eps * (math.Pi * 0.25) * dO * dO / math.Sqrt(om4)
	f := c * h
	p := (load / f) * (load / f) / (2.0 * rho)
	return []float64{
		p * (-2.0*(cd-cre*re/d)/c - 2.0*hD),
		p * (-2.0*cdo/c - 2.0*hDo),
		p * (2.0/load - 2.0*cre*re/(load*c)),
		-p / rho,
		p * 2.0 * cre * re / (c * mu),
		-2.0 * p / eps,
	}
}

func flowPropagate[T Float](
	plain func(v []T) (T, error), meter Meter, name string, mass bool,
	values, stdDevs []T, corr [][]float64,
) (Uncertain[T], error) {
	if len(values) != 6 || len(stdDevs) != 6 {
		return Uncertain[T]{}, &InvalidInputError{Name: "values", Reason: "values and std_devs need one entry for each input"}
	}
	u := make([]float64, 6)
	for i, s := range stdDevs {
		u[i] = float64(s)
	}
	near := false
	out, err := run(values, stdDevs, corr, flowLimits(name, float64(values[0]), float64(values[1])), plain,
		func(x []float64) []float64 {
			if meter.Kind != MeterOrifice {
				return flowSlopes(meter, x, mass, false)
			}
			g, n := seamGradientD(x[0], u[0], u, corr, func(small bool) []float64 {
				return flowSlopes(meter, x, mass, small)
			})
			near = n
			return g
		})
	if err == nil && near && out.Warning == nil {
		out.Warning = &Warning{Kind: WarningNearLimit, Input: "d"}
	}
	return out, err
}

// MassFlowU is MassFlow with an uncertainty for each input. The meter is fixed.
func MassFlowU[T Float](meter Meter, d, dO, dp, rho, mu, epsilon Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, dp, rho, mu, epsilon)
	return MassFlowPropagate(meter, v, s, nil)
}

// MassFlowPropagate is MassFlow with the full gradient
// [dd, dd_o, ddp, drho, dmu, depsilon]. The slopes are the implicit slopes of
// the fixed-point equation at the converged mass flow.
func MassFlowPropagate[T Float](meter Meter, values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return flowPropagate(func(v []T) (T, error) { return MassFlow(meter, v[0], v[1], v[2], v[3], v[4], v[5]) },
		meter, "dp", true, values, stdDevs, corr)
}

// DifferentialPressureU is DifferentialPressure with an uncertainty for each input.
func DifferentialPressureU[T Float](meter Meter, d, dO, qm, rho, mu, epsilon Measured[T]) (Uncertain[T], error) {
	v, s := split(d, dO, qm, rho, mu, epsilon)
	return DifferentialPressurePropagate(meter, v, s, nil)
}

// DifferentialPressurePropagate is DifferentialPressure with the full gradient
// [dd, dd_o, dqm, drho, dmu, depsilon].
func DifferentialPressurePropagate[T Float](meter Meter, values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return flowPropagate(func(v []T) (T, error) { return DifferentialPressure(meter, v[0], v[1], v[2], v[3], v[4], v[5]) },
		meter, "qm", false, values, stdDevs, corr)
}
