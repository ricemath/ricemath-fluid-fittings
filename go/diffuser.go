package fluidfittings

import "math"

func diffuserRatio[T Float](d1, d2 T) (contractionRatio[T], error) {
	if err := checkPositive("d1", d1); err != nil {
		return contractionRatio[T]{}, err
	}
	if err := checkPositive("d2", d2); err != nil {
		return contractionRatio[T]{}, err
	}
	if d1 > d2 {
		return contractionRatio[T]{}, &InvalidInputError{Name: "d1", Reason: "must not be larger than the other diameter"}
	}
	return contractionRatio[T]{beta: d1 / d2, oneMinus: (d2 - d1) / d2}, nil
}

// DiffuserConical returns dimensionless inlet-velocity K for a conical expansion.
// Lengths share a unit; angle is the full cone angle in degrees; fd is the Darcy factor.
// With b=d1/d2, e=(1-b^2)^2, h=angle*pi/360, fr=fd*(1-b^4)/(8*sin(h)):
// angle <= 20: K=8.30*tan(h)^1.75*e+fr;
// angle <= 60: K=g*e+fr, g=1.366*sqrt(sin((angle-15)*pi/90))-0.170,
// subtracting 3.28*(0.0625-b^4)*sqrt((angle-20)/40) from g when b<0.5.
// Above 60: K=g*e, g=1.205-0.20*sqrt((angle-60)/120) for b>=0.5;
// otherwise g=1.205-3.28*(0.0625-b^4)-12.8*b^6*sqrt((angle-60)/120).
// InvalidInputError checks finite positive d1, d2, d1<=d2, angle in (0,180],
// then finite fd>=0. NoValueError means a nonfinite result.
func DiffuserConical[T Float](d1 T, d2 T, angle T, fd T) (T, error) {
	r, err := diffuserRatio(d1, d2)
	if err != nil {
		return 0, err
	}
	if err := checkBendAngle(angle); err != nil {
		return 0, err
	}
	if err := checkNonNegative("fd", fd); err != nil {
		return 0, err
	}
	b := r.beta
	om2 := r.oneMinusPow(2)
	e := om2 * om2
	h := angle * T(math.Pi) / T(360)
	fr := fd * r.oneMinusPow(4) / (T(8) * sin(h))
	if angle <= 20 {
		return value(T(T(8.30)*powf(tan(h), T(1.75))*e) + fr)
	}
	if angle <= 60 {
		g := T(T(1.366)*sqrt(sin((angle-T(15))*T(math.Pi)/T(90)))) - T(0.170)
		if b < 0.5 {
			b4 := (b * b) * (b * b)
			g -= T(T(3.28) * (T(0.0625) - b4) * sqrt((angle-T(20))/T(40)))
		}
		return value(T(g*e) + fr)
	}
	root := sqrt((angle - T(60)) / T(120))
	g := T(1.205) - T(T(0.20)*root)
	if b < 0.5 {
		b2 := b * b
		b4 := b2 * b2
		b6 := b4 * b2
		g = T(1.205) - T(T(3.28)*(T(0.0625)-b4)) - T(T(12.8)*b6*root)
	}
	return value(g * e)
}

// DiffuserCurved returns dimensionless inlet-velocity K for a curved-wall expansion.
// With t=l/d1, b=d1/d2, phi=1.01-0.624*t+0.30*t^2-0.074*t^3+0.0070*t^4,
// K=phi*(1.43-1.3*b^2)*(1-b^2)^2. Lengths share a unit.
// InvalidInputError checks finite positive d1, d2, d1<=d2, then finite l>=0.
// NoValueError means a nonfinite result; validity limits are not checked.
func DiffuserCurved[T Float](d1 T, d2 T, l T) (T, error) {
	r, err := diffuserRatio(d1, d2)
	if err != nil {
		return 0, err
	}
	if err := checkNonNegative("l", l); err != nil {
		return 0, err
	}
	t := l / d1
	t2 := t * t
	phi := T(1.01) - T(T(0.624)*t) + T(T(0.30)*t2) - T(T(0.074)*t2*t) + T(T(0.0070)*t2*t2)
	om2 := r.oneMinusPow(2)
	return value(phi * (T(1.43) - T(T(1.3)*r.beta*r.beta)) * om2 * om2)
}

// DiffuserPipeReducer returns dimensionless inlet-velocity K for a pipe reducer expansion.
// With z=(d2-d1)/(1.2*l), b=d1/d2,
// K=0.20*fd1*l/d1+fd1*1.2*l*sqrt(1+z^2)/(8*d2)+0.20*fd2*(l/d2)*b^4.
// Lengths share a unit; fd1 and fd2 are Darcy friction factors.
// InvalidInputError checks finite positive d1, d2, d1<d2, positive finite l,
// then finite nonnegative fd1, fd2. NoValueError means a nonfinite result.
func DiffuserPipeReducer[T Float](d1 T, d2 T, l T, fd1 T, fd2 T) (T, error) {
	r, err := diffuserRatio(d1, d2)
	if err != nil {
		return 0, err
	}
	if d1 == d2 {
		return 0, &InvalidInputError{Name: "d1", Reason: "must be smaller than the other diameter"}
	}
	if err := checkPositive("l", l); err != nil {
		return 0, err
	}
	if err := checkNonNegative("fd1", fd1); err != nil {
		return 0, err
	}
	if err := checkNonNegative("fd2", fd2); err != nil {
		return 0, err
	}
	z := (d2 - d1) / (T(1.2) * l)
	b2 := r.beta * r.beta
	return value(T(T(0.20)*fd1*l/d1) + T(fd1*T(1.2)*l*sqrt(T(1)+T(z*z))/(T(8)*d2)) + T(T(0.20)*fd2*(l/d2)*b2*b2))
}
