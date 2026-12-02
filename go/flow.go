package fluidfittings

import "math"

func flowThroat[T Float](d, do T) (T, error) {
	r, err := strictThroat(d, do)
	if err != nil {
		return 0, err
	}
	return r.oneMinusPow(4), nil
}

func checkFlowInputs[T Float](name string, x, rho, mu, eps T) error {
	for _, c := range []struct {
		name string
		v    T
	}{{name, x}, {"rho", rho}, {"mu", mu}, {"epsilon", eps}} {
		if err := checkPositive(c.name, c.v); err != nil {
			return err
		}
	}
	if eps > 1 {
		return &InvalidInputError{Name: "epsilon", Reason: "must not be greater than 1"}
	}
	return nil
}

func meterCoefficient[T Float](m Meter, d, do, re T) (T, error) {
	switch m.Kind {
	case MeterOrifice:
		return OrificeCoefficient(d, do, re, m.Taps)
	case MeterIsa1932Nozzle:
		return Isa1932NozzleCoefficient(d, do, re)
	case MeterLongRadiusNozzle:
		return LongRadiusNozzleCoefficient(d, do, re)
	case MeterVenturiNozzle:
		return VenturiNozzleCoefficient(d, do)
	}
	return VenturiNozzleCoefficient(d, do)
}

func flowFactor[T Float](do, eps, om4 T) T {
	pi := T(math.Pi)
	area := T(T(pi*T(0.25)) * do)
	return eps * T(area*do) / sqrt(om4)
}

func flowRe[T Float](q, d, mu T) T {
	pi := T(math.Pi)
	return (q * 4) / T(T(pi*d)*mu)
}

func flowConverged[T Float](q, qn T) bool {
	return abs(qn-q) <= T(T(4)*epsilon[T]())*qn
}

// MassFlow returns mass flow in kg/s: qm=C(Re_D)*eps*(pi/4)*do^2*sqrt(2*dp*rho)/sqrt(1-b^4),
// b=do/d, Re_D=4*qm/(pi*d*mu), solved by fixed point (at most 100 steps).
// d, do in m, dp in Pa, rho in kg/m^3, mu in Pa s, epsilon dimensionless.
// InvalidInputError checks d_o, d, d_o<d, dp, rho, mu, epsilon (0<epsilon<=1).
// Coefficient errors pass through. NoValueError means a nonfinite result;
// NoConvergenceError means no convergence in 100 steps.
func MassFlow[T Float](meter Meter, d T, do T, dp T, rho T, mu T, epsilon T) (T, error) {
	om4, err := flowThroat(d, do)
	if err != nil {
		return 0, err
	}
	if err := checkFlowInputs("dp", dp, rho, mu, epsilon); err != nil {
		return 0, err
	}
	w := flowFactor(do, epsilon, om4) * sqrt(T(T(2)*dp)*rho)
	q := w
	for range 100 {
		c, err := meterCoefficient(meter, d, do, flowRe(q, d, mu))
		if err != nil {
			return 0, err
		}
		qn := w * c
		if flowConverged(q, qn) {
			return value(qn)
		}
		q = qn
	}
	return 0, &NoConvergenceError{Reason: "the meter mass flow fixed point did not converge in 100 steps"}
}

// DifferentialPressure returns differential pressure in Pa: dp=(qm/(C(Re_D)*h))^2/(2*rho),
// h=eps*(pi/4)*do^2/sqrt(1-b^4), b=do/d, Re_D=4*qm/(pi*d*mu).
// d, do in m, qm in kg/s, rho in kg/m^3, mu in Pa s, epsilon dimensionless.
// InvalidInputError checks d_o, d, d_o<d, qm, rho, mu, epsilon (0<epsilon<=1).
// Coefficient errors pass through. NoValueError means a nonfinite result.
func DifferentialPressure[T Float](meter Meter, d T, do T, qm T, rho T, mu T, epsilon T) (T, error) {
	om4, err := flowThroat(d, do)
	if err != nil {
		return 0, err
	}
	if err := checkFlowInputs("qm", qm, rho, mu, epsilon); err != nil {
		return 0, err
	}
	h := flowFactor(do, epsilon, om4)
	c, err := meterCoefficient(meter, d, do, flowRe(qm, d, mu))
	if err != nil {
		return 0, err
	}
	v := qm / T(c*h)
	return value(T(v*v) / T(T(2)*rho))
}
