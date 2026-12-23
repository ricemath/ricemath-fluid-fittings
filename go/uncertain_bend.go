package fluidfittings

import "math"

// BendRoundedU is BendRounded with an uncertainty for each input.
func BendRoundedU[T Float](d, rc, angle, fd Measured[T]) (Uncertain[T], error) {
	v, s := split(d, rc, angle, fd)
	return BendRoundedPropagate(v, s, nil)
}

// BendRoundedPropagate is BendRounded with the full gradient [dd, drc, dangle, dfd].
func BendRoundedPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr,
		[]Limit{Above("d", 0), Above("rc", 0), angleLimit("angle", 180), Above("fd", 0)},
		func(v []T) (T, error) { return BendRounded(v[0], v[1], v[2], v[3]) },
		func(x []float64) []float64 {
			d, rc, th, fd := x[0], x[1], x[2], x[3]
			k := math.Pi / 180.0
			r := rc / d
			a := th * k
			s := math.Sin(a / 2.0)
			p := th / 45.0
			rp := math.Pow(r, -p)
			t3 := 6.6 * fd * (math.Sqrt(s) + s) * rp
			ds := math.Cos(a/2.0) * 0.5 * k
			dFd := a*r + 2.4*s + 6.6*(math.Sqrt(s)+s)*rp
			dTh := fd*r*k + (0.10+2.4*fd)*ds +
				6.6*fd*((0.5/math.Sqrt(s)+1.0)*ds*rp-(math.Sqrt(s)+s)*rp*math.Log(r)/45.0)
			dR := fd*a - t3*p/r
			return []float64{-dR * rc / (d * d), dR / d, dTh, dFd}
		})
}

// BendMiterU is BendMiter with an uncertainty for the angle.
func BendMiterU[T Float](angle Measured[T]) (Uncertain[T], error) {
	v, s := split(angle)
	return BendMiterPropagate(v, s, nil)
}

// BendMiterPropagate is BendMiter with the full gradient [dangle].
func BendMiterPropagate[T Float](values, stdDevs []T, corr [][]float64) (Uncertain[T], error) {
	return run(values, stdDevs, corr, []Limit{angleLimit("angle", 180)},
		func(v []T) (T, error) { return BendMiter(v[0]) },
		func(x []float64) []float64 {
			k := math.Pi / 360.0
			s := math.Sin(x[0] * k)
			return []float64{(0.42 + 7.68*s*s) * math.Cos(x[0]*k) * k}
		})
}
