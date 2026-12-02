package fluidfittings

import "math"

func checkBendAngle[T Float](angle T) error {
	if isFinite(angle) && angle > 0 && angle <= 180 {
		return nil
	}
	return &InvalidInputError{Name: "angle", Reason: "must be finite, greater than 0 and at most 180"}
}

// BendRounded returns dimensionless K referred to the pipe velocity:
// r = rc/d, a = angle*pi/180, s = sin(a/2),
// K = fd*a*r + (0.10+2.4*fd)*s + 6.6*fd*(sqrt(s)+s)/r^(angle/45).
// Lengths use one unit; angle is in degrees and fd is the Darcy factor.
// InvalidInputError names the first invalid input in order d, rc, angle, fd:
// lengths must be finite and positive, 0 < angle <= 180, and fd finite and
// nonnegative. NoValueError indicates a nonfinite result. Correlation validity
// (turbulent flow and rc/d >= 0.5, recalled in PLAN.md) is not checked.
func BendRounded[T Float](d T, rc T, angle T, fd T) (T, error) {
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if err := checkPositive("rc", rc); err != nil {
		return 0, err
	}
	if err := checkBendAngle(angle); err != nil {
		return 0, err
	}
	if err := checkNonNegative("fd", fd); err != nil {
		return 0, err
	}
	r := rc / d
	a := angle * T(math.Pi) / T(180)
	s := sin(a / T(2))
	friction := fd * a * r
	turn := (T(0.10) + T(T(2.4)*fd)) * s
	correction := T(6.6) * fd * (sqrt(s) + s) / powf(r, angle/T(45))
	return value(T(T(friction)+T(turn)) + correction)
}

// BendMiter returns dimensionless K = 0.42*s + 2.56*(s*s*s), with
// s = sin(angle*pi/360), referred to the pipe velocity. Angle is in degrees.
// InvalidInputError names angle unless finite and in (0, 180]; NoValueError
// indicates a nonfinite result. The turbulent-flow validity range is not checked.
func BendMiter[T Float](angle T) (T, error) {
	if err := checkBendAngle(angle); err != nil {
		return 0, err
	}
	s := sin(angle * T(math.Pi) / T(360))
	return value(T(T(0.42)*s) + T(2.56)*(s*s*s))
}
