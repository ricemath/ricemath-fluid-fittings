package fluidfittings

import "math"

type contractionRatio[T Float] struct{ beta, oneMinus T }

func checkedContractionRatio[T Float](d1, d2 T) (contractionRatio[T], error) {
	if err := checkPositive("d2", d2); err != nil {
		return contractionRatio[T]{}, err
	}
	if err := checkPositive("d1", d1); err != nil {
		return contractionRatio[T]{}, err
	}
	if d2 > d1 {
		return contractionRatio[T]{}, &InvalidInputError{Name: "d2", Reason: "must not be larger than the other diameter"}
	}
	return contractionRatio[T]{beta: d2 / d1, oneMinus: (d1 - d2) / d1}, nil
}

func (r contractionRatio[T]) oneMinusPow(n int) T {
	sum := T(1)
	for i := 1; i < n; i++ {
		sum = T(sum*r.beta) + T(1)
	}
	return r.oneMinus * sum
}

func contractionPoly[T Float](r contractionRatio[T]) (T, T) {
	om2, om5 := r.oneMinusPow(2), r.oneMinusPow(5)
	return T(T(0.215)*om2) + T(0.785)*om5, om5
}

func contractionK[T Float](lead, om5, l1 T) T {
	lam := T(1) + l1
	return T(lead*om5*lam*lam) + l1*l1
}

// ContractionSudden returns dimensionless K referred to velocity in d2.
// For b = d2/d1, m = 0.215*(1-b^2)+0.785*(1-b^5), l1 = 0.622*m,
// K = 0.0696*(1-b^5)*(1+l1)^2+l1^2. Powers use cancellation-safe differences.
// Diameters use one length unit. InvalidInputError checks d2 then d1 for finite,
// positive values, then requires d2 <= d1. NoValueError indicates a nonfinite
// result. Equal diameters give zero; correlation validity is not checked.
func ContractionSudden[T Float](d1 T, d2 T) (T, error) {
	r, err := checkedContractionRatio(d1, d2)
	if err != nil {
		return 0, err
	}
	m, om5 := contractionPoly(r)
	l1 := T(0.622) * m
	return value(contractionK(T(0.0696), om5, l1))
}

// ContractionRounded returns dimensionless K referred to velocity in d2.
// With b = d2/d1, r = rc/d2, q = (1-r)/(1+sqrt(r)), s = 0.30*q+0.70*(1-r),
// m = 0.215*(1-b^2)+0.785*(1-b^5), l1 = 0.622*s^4*m, w = (1-b)+b*q,
// K = 0.0696*(1-0.569*r)*w*(1-b^5)*(1+l1)^2+l1^2.
// Lengths use one unit. InvalidInputError checks d2 then d1 as in
// ContractionSudden, then requires finite rc in [0, d2]. NoValueError indicates
// a nonfinite result. Correlation validity is not checked.
func ContractionRounded[T Float](d1 T, d2 T, rc T) (T, error) {
	r, err := checkedContractionRatio(d1, d2)
	if err != nil {
		return 0, err
	}
	if err := checkNonNegative("rc", rc); err != nil {
		return 0, err
	}
	if rc > d2 {
		return 0, &InvalidInputError{Name: "rc", Reason: "rc / d2 must be at most 1"}
	}
	m, om5 := contractionPoly(r)
	radius := rc / d2
	gap := T(1) - radius
	q := gap / (T(1) + sqrt(radius))
	s := T(T(0.30)*q) + T(0.70)*gap
	s2 := s * s
	l1 := T(0.622) * (s2 * s2) * m
	w := r.oneMinus + T(r.beta*q)
	factor := T(1) - T(T(0.569)*radius)
	lead := T(0.0696) * factor * w
	return value(contractionK(lead, om5, l1))
}

// ContractionConical returns dimensionless K referred to velocity in d2.
// With b = d2/d1, h = angle*pi/360, m = 0.215*(1-b^2)+0.785*(1-b^5),
// l1 = 0.622*(angle/180)^0.8*m,
// K = 0.0696*sin(h)*(1-b^5)*(1+l1)^2+l1^2+fd*(1-b^4)/(8*sin(h)).
// Diameters use one unit, full cone angle uses degrees, and fd is the Darcy factor.
// InvalidInputError checks d2 then d1 as in ContractionSudden, then finite
// angle in (0, 180], then finite nonnegative fd. NoValueError indicates a
// nonfinite result. Correlation validity is not checked.
func ContractionConical[T Float](d1 T, d2 T, angle T, fd T) (T, error) {
	r, err := checkedContractionRatio(d1, d2)
	if err != nil {
		return 0, err
	}
	if err := checkBendAngle(angle); err != nil {
		return 0, err
	}
	if err := checkNonNegative("fd", fd); err != nil {
		return 0, err
	}
	m, om5 := contractionPoly(r)
	sh := sin(angle * T(math.Pi) / T(360))
	l1 := T(0.622) * powf(angle/T(180), T(0.8)) * m
	friction := fd * r.oneMinusPow(4) / (T(8) * sh)
	return value(contractionK(T(0.0696)*sh, om5, l1) + friction)
}

// ContractionBeveled returns dimensionless K referred to velocity in d2.
// With b = d2/d1, h = angle*pi/360, cb = (l/d2)*2*b*tan(h)/(1-b),
// m = 0.215*(1-b^2)+0.785*(1-b^5), l1 = 0.622*(1+cb*((angle/180)^0.8-1))*m,
// K = 0.0696*(1+cb*(sin(h)-1))*(1-b^5)*(1+l1)^2+l1^2.
// Lengths use one unit and full angle uses degrees. InvalidInputError checks
// d2 then d1 as in ContractionSudden, then requires d2 < d1, finite l >= 0,
// and finite angle in (0, 180). NoValueError indicates a nonfinite result.
// Correlation validity and large cb are not checked; l = 0 is a sudden contraction.
func ContractionBeveled[T Float](d1 T, d2 T, l T, angle T) (T, error) {
	r, err := checkedContractionRatio(d1, d2)
	if err != nil {
		return 0, err
	}
	if d2 >= d1 {
		return 0, &InvalidInputError{Name: "d2", Reason: "must be smaller than d1"}
	}
	if err := checkNonNegative("l", l); err != nil {
		return 0, err
	}
	if !isFinite(angle) || angle <= 0 || angle >= 180 {
		return 0, &InvalidInputError{Name: "angle", Reason: "must be finite, greater than 0 and below 180"}
	}
	m, om5 := contractionPoly(r)
	half := angle * T(math.Pi) / T(360)
	cb := (l / d2) * T(2) * r.beta * tan(half) / r.oneMinus
	power := powf(angle/T(180), T(0.8))
	l1 := T(0.622) * (T(1) + T(cb*(power-T(1)))) * m
	lead := T(0.0696) * (T(1) + T(cb*(sin(half)-T(1))))
	return value(contractionK(lead, om5, l1))
}
