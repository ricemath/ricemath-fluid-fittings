package fluidfittings

import "math"

// EntranceSharp returns dimensionless pipe-velocity K=0.57 for a sharp entrance.
// There are no inputs or errors.
func EntranceSharp[T Float]() T { return T(0.57) }

// ExitNormal returns dimensionless pipe-velocity K=1 for discharge into a reservoir.
// There are no inputs or errors.
func ExitNormal[T Float]() T { return T(1) }

// EntranceRounded returns dimensionless pipe-velocity K for a rounded entrance.
// With r=rc/d, s=0.30*(1-r)/(1+sqrt(r))+0.70*(1-r), l1=0.622*s^4,
// K=0.0696*(1-0.569*r)*(1+l1)^2+l1^2; r>1 returns 0.03.
// Lengths share a unit. InvalidInputError checks finite positive d, then finite rc>=0.
// NoValueError means a nonfinite result.
func EntranceRounded[T Float](d T, rc T) (T, error) {
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if err := checkNonNegative("rc", rc); err != nil {
		return 0, err
	}
	r := rc / d
	if r > 1 {
		return value(T(0.03))
	}
	om := T(1) - r
	s := T(T(0.30)*om/(T(1)+sqrt(r))) + T(T(0.70)*om)
	s2 := s * s
	l1 := T(0.622) * (s2 * s2)
	lam := T(1) + l1
	return value(T(T(0.0696)*(T(1)-T(T(0.569)*r))*lam*lam) + T(l1*l1))
}

// EntranceAngled returns dimensionless pipe-velocity K=0.57+c*(0.30+0.20*c),
// where c=cos(angle*pi/180). Angle is in degrees. InvalidInputError requires
// finite angle in (0,90]; NoValueError means a nonfinite result.
func EntranceAngled[T Float](angle T) (T, error) {
	if !isFinite(angle) || angle <= 0 || angle > 90 {
		return 0, &InvalidInputError{Name: "angle", Reason: "must be finite, greater than 0 and at most 90"}
	}
	c := cos(angle * T(math.Pi) / T(180))
	return value(T(0.57) + T(c*(T(0.30)+T(T(0.20)*c))))
}

func checkEntranceBevelAngle[T Float](angle T) error {
	if isFinite(angle) && angle >= 0 && angle <= 90 {
		return nil
	}
	return &InvalidInputError{Name: "angle", Reason: "must be finite and from 0 to 90 degrees"}
}

// EntranceBeveled returns dimensionless pipe-velocity K for a beveled entrance.
// With x=l/d, a=angle/90, cb=(1-a)*a^(1/(1+x)),
// l1=0.622*(1-1.5*cb*x^((1-x^0.25)/2)), K=0.0696*(1-cb*x)*(1+l1)^2+l1^2.
// Lengths share a unit; angle uses degrees. InvalidInputError checks finite positive d,
// finite l>=0, then finite angle in [0,90]. NoValueError means a nonfinite result.
func EntranceBeveled[T Float](d T, l T, angle T) (T, error) {
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if err := checkNonNegative("l", l); err != nil {
		return 0, err
	}
	if err := checkEntranceBevelAngle(angle); err != nil {
		return 0, err
	}
	x := l / d
	a := angle / T(90)
	cb := (T(1) - a) * powf(a, T(1)/(T(1)+x))
	expo := (T(1) - powf(x, T(0.25))) / T(2)
	l1 := T(0.622) * (T(1) - T(T(1.5)*cb*powf(x, expo)))
	lam := T(1) + l1
	return value(T(T(0.0696)*(T(1)-T(cb*x))*lam*lam) + T(l1*l1))
}

// EntranceBeveledOrifice returns dimensionless orifice-velocity K into pipe d.
// With b=do/d, t=l/do, g=angle/90, cb=(1-g)*g^(1/(1+t)),
// lam=1+0.622*(1-cb*t^((1-t^0.25)/2)), K=0.0696*(1-cb*t)*lam^2+(lam-b^2)^2.
// Lengths share a unit; angle uses degrees. InvalidInputError checks finite positive
// do (named d_o), d, do<=d, finite l>=0, then finite angle in [0,90].
// NoValueError means a nonfinite result.
func EntranceBeveledOrifice[T Float](d T, do T, l T, angle T) (T, error) {
	if err := checkPositive("d_o", do); err != nil {
		return 0, err
	}
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if do > d {
		return 0, &InvalidInputError{Name: "d_o", Reason: "must not be larger than the other diameter"}
	}
	if err := checkNonNegative("l", l); err != nil {
		return 0, err
	}
	if err := checkEntranceBevelAngle(angle); err != nil {
		return 0, err
	}
	b := do / d
	t := l / do
	g := angle / T(90)
	cb := (T(1) - g) * powf(g, T(1)/(T(1)+t))
	expo := (T(1) - powf(t, T(0.25))) / T(2)
	lam := T(1) + T(T(0.622)*(T(1)-T(cb*powf(t, expo))))
	delta := lam - T(b*b)
	return value(T(T(0.0696)*(T(1)-T(cb*t))*lam*lam) + T(delta*delta))
}

// EntranceDistance returns dimensionless pipe-velocity K for a re-entrant entrance.
// With r=t/d, K=1.12+r*(-22+r*(216+80*r)); r>0.05 returns 0.57.
// Lengths share a unit. InvalidInputError checks finite positive d, then finite t>=0.
// NoValueError means a nonfinite result.
func EntranceDistance[T Float](d T, t T) (T, error) {
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if err := checkNonNegative("t", t); err != nil {
		return 0, err
	}
	r := t / d
	if r > T(0.05) {
		return value(T(0.57))
	}
	return value(T(1.12) + T(r*(T(-22)+T(r*(T(216)+T(T(80)*r))))))
}
