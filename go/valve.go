package fluidfittings

import "math"

const (
	valveGallonM3 = 0.003785411784
)

// valvePsiPa is one psi in Pa; a variable keeps float64 rounding of each step.
var valvePsiPa = func() float64 {
	a, b := 0.45359237*9.80665, 0.0254*0.0254
	return a / b
}()

func kvPerCv[T Float]() T {
	g := valveGallonM3
	r := math.Sqrt(100000.0 / valvePsiPa)
	return T(float64(60.0*g) * r)
}

func kvArea[T Float]() T {
	n := 900.0
	return T(n * math.Pi)
}

// CvToKv returns Kv in m^3/h at 1 bar: Kv=0.8649776554...*Cv; cv is in US gal/min at 1 psi.
// InvalidInputError (cv) when cv is not finite and greater than 0; NoValueError for a nonfinite result.
func CvToKv[T Float](cv T) (T, error) {
	if err := checkPositive("cv", cv); err != nil {
		return 0, err
	}
	return value(cv * kvPerCv[T]())
}

// KvToCv returns Cv in US gal/min at 1 psi: Cv=Kv/0.8649776554...; kv is in m^3/h at 1 bar.
// InvalidInputError (kv) when kv is not finite and greater than 0; NoValueError for a nonfinite result.
func KvToCv[T Float](kv T) (T, error) {
	if err := checkPositive("kv", kv); err != nil {
		return 0, err
	}
	return value(kv / kvPerCv[T]())
}

// KToKv returns Kv in m^3/h at 1 bar: Kv=900*pi*d^2*sqrt(200/K); d is the pipe inner diameter in m.
// InvalidInputError (k, then d) when not finite and greater than 0; NoValueError for a nonfinite result.
func KToKv[T Float](k T, d T) (T, error) {
	if err := checkPositive("k", k); err != nil {
		return 0, err
	}
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	return value(T(T(kvArea[T]()*d)*d) * sqrt(T(200)/k))
}

// KvToK returns the loss coefficient K (dimensionless): K=200*(900*pi*d^2/Kv)^2; d in m, kv in m^3/h.
// InvalidInputError (kv, then d) when not finite and greater than 0; NoValueError for a nonfinite result.
func KvToK[T Float](kv T, d T) (T, error) {
	if err := checkPositive("kv", kv); err != nil {
		return 0, err
	}
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	q := T(T(kvArea[T]()*d)*d) / kv
	return value(T(200) * T(q*q))
}

// KToCv returns Cv in US gal/min at 1 psi: KToKv(k, d)/0.8649776554...; d in m.
// InvalidInputError (k, then d) when not finite and greater than 0; NoValueError for a nonfinite result.
func KToCv[T Float](k T, d T) (T, error) {
	kv, err := KToKv(k, d)
	if err != nil {
		return 0, err
	}
	return value(kv / kvPerCv[T]())
}

// CvToK returns the loss coefficient K (dimensionless): KvToK(0.8649776554...*cv, d); d in m, cv in US gal/min.
// InvalidInputError (cv, then d) when not finite and greater than 0; NoValueError for a nonfinite result.
func CvToK[T Float](cv T, d T) (T, error) {
	if err := checkPositive("cv", cv); err != nil {
		return 0, err
	}
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	kv, err := value(cv * kvPerCv[T]())
	if err != nil {
		return 0, err
	}
	return KvToK(kv, d)
}
