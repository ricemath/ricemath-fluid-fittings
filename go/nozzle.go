package fluidfittings

func strictThroat[T Float](d, do T) (contractionRatio[T], error) {
	if err := checkPositive("d_o", do); err != nil {
		return contractionRatio[T]{}, err
	}
	if err := checkPositive("d", d); err != nil {
		return contractionRatio[T]{}, err
	}
	if do > d {
		return contractionRatio[T]{}, &InvalidInputError{Name: "d_o", Reason: "must not be larger than the other diameter"}
	}
	if do >= d {
		return contractionRatio[T]{}, &InvalidInputError{Name: "d_o", Reason: "must be smaller than the pipe diameter"}
	}
	return contractionRatio[T]{beta: do / d, oneMinus: (d - do) / d}, nil
}

// Isa1932NozzleCoefficient returns dimensionless C=0.9900-0.2262*b^4.1
// -(0.00175*b^2-0.0033*b^4.15)*(1e6/reD)^1.15, where b=do/d.
// Diameters share a length unit; reD is the dimensionless pipe Reynolds number.
// InvalidInputError checks finite positive d_o, d, then d_o<d, then positive re_d;
// NoValueError means a nonfinite result. Input names do and reD map to d_o and re_d.
// Recalled validity: 0.3<=b<=0.8, 2e4<=reD<=1e7; not checked.
func Isa1932NozzleCoefficient[T Float](d T, do T, reD T) (T, error) {
	throat, err := strictThroat(d, do)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("re_d", reD); err != nil {
		return 0, err
	}
	b := throat.beta
	b2 := b * b
	slope := T(T(0.00175)*b2) - T(T(0.0033)*powf(b, T(4.15)))
	correction := slope * powf(T(1e6)/reD, T(1.15))
	return value(T(0.9900) - T(T(0.2262)*powf(b, T(4.1))) - correction)
}

// LongRadiusNozzleCoefficient returns dimensionless C=0.9965-0.00653*sqrt(b*1e6/reD),
// where b=do/d. Diameters share a length unit; reD is the unitless pipe Reynolds number.
// InvalidInputError checks finite positive d_o, d, then d_o<d, then finite positive
// re_d (input names do and reD). NoValueError means a nonfinite result.
// Recalled validity: 0.2<=b<=0.8, 1e4<=reD<=1e7; not checked.
func LongRadiusNozzleCoefficient[T Float](d T, do T, reD T) (T, error) {
	throat, err := strictThroat(d, do)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("re_d", reD); err != nil {
		return 0, err
	}
	root := sqrt(throat.beta * T(1e6) / reD)
	return value(T(0.9965) - T(T(0.00653)*root))
}

// VenturiNozzleCoefficient returns dimensionless C=0.9858-0.196*(do/d)^4.5.
// Diameters share a length unit. InvalidInputError checks finite positive
// do (named d_o), then d, then do<d. NoValueError means a nonfinite result.
// Recalled validity: 0.316<=do/d<=0.775, 1.5e5<=Re_D<=2e6; not checked.
func VenturiNozzleCoefficient[T Float](d T, do T) (T, error) {
	throat, err := strictThroat(d, do)
	if err != nil {
		return 0, err
	}
	return value(T(0.9858) - T(T(0.196)*powf(throat.beta, T(4.5))))
}

// NozzleExpansibility returns dimensionless eps=sqrt(k*g/(k-1)*
// (1-b^4)/(1-b^4*g)*(w/u)), where b=do/d, u=(p1-p2)/p1,
// t=log1p(-u), g=exp(2*t/k), w=-expm1(t*(k-1)/k), and k=kappa.
// Equal pressures give exactly 1. Diameters share a length unit; pressures
// are in Pa; kappa is dimensionless. InvalidInputError checks finite positive
// do (named d_o), then d, do<d, finite positive p1, p2, p2<=p1, then finite
// kappa>1. NoValueError means a nonfinite result. Recalled p2/p1>=0.75 is not checked.
func NozzleExpansibility[T Float](d T, do T, p1 T, p2 T, kappa T) (T, error) {
	throat, err := strictThroat(d, do)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("p1", p1); err != nil {
		return 0, err
	}
	if err := checkPositive("p2", p2); err != nil {
		return 0, err
	}
	if p2 > p1 {
		return 0, &InvalidInputError{Name: "p2", Reason: "must not be larger than p1"}
	}
	if !isFinite(kappa) || kappa <= 1 {
		return 0, &InvalidInputError{Name: "kappa", Reason: "must be finite and greater than 1"}
	}
	if abs(p1-p2) <= 0 {
		return value(T(1))
	}
	b2 := throat.beta * throat.beta
	b4 := b2 * b2
	om4 := throat.oneMinusPow(4)
	u := (p1 - p2) / p1
	t := ln1p(-u)
	g := exp(T(2) * t / kappa)
	w := -expM1(t * (kappa - T(1)) / kappa)
	frac := om4 / (T(1) - T(b4*g))
	return value(sqrt(kappa * g / (kappa - T(1)) * frac * (w / u)))
}
