package fluidfittings

import "math"

func checkBendAngle[T Float](angle T) error {
	if isFinite(angle) && angle > 0 && angle <= 180 {
		return nil
	}
	return &InvalidInputError{Name: "angle", Reason: "must be finite, greater than 0 and at most 180"}
}

// BendRounded returns dimensionless pipe-velocity K, with r = rc/d, a = angle*pi/180,
// s = sin(a/2): K = fd*a*r + (0.10+2.4*fd)*s + 6.6*fd*(sqrt(s)+s)/r^(angle/45).
// Lengths share a unit; angle uses degrees; fd is the Darcy factor. InvalidInputError
// checks positive finite d, rc, then angle in (0, 180], then finite fd >= 0.
// NoValueError means a nonfinite result; correlation validity is not checked.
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

// BendMiter returns dimensionless pipe-velocity K = 0.42*s+2.56*s^3,
// s = sin(angle*pi/360), angle in degrees. InvalidInputError requires finite
// angle in (0, 180]; NoValueError means a nonfinite result.
func BendMiter[T Float](angle T) (T, error) {
	if err := checkBendAngle(angle); err != nil {
		return 0, err
	}
	s := sin(angle * T(math.Pi) / T(360))
	return value(T(T(0.42)*s) + T(2.56)*(s*s*s))
}
