package fluidfittings

func orificeRatio[T Float](d, do T) (contractionRatio[T], error) {
	if err := checkPositive("d_o", do); err != nil {
		return contractionRatio[T]{}, err
	}
	if err := checkPositive("d", d); err != nil {
		return contractionRatio[T]{}, err
	}
	if do > d {
		return contractionRatio[T]{}, &InvalidInputError{Name: "d_o", Reason: "must not be larger than the other diameter"}
	}
	return contractionRatio[T]{beta: do / d, oneMinus: (d - do) / d}, nil
}

func orificeTapLengths[T Float](d T, taps Taps) (T, T) {
	switch taps {
	case TapsCorner:
		return 0, 0
	case TapsDAndHalfD:
		return 1, T(0.47)
	case TapsFlange:
		length := T(0.0254) / d
		return length, length
	}
	return 0, 0
}

func orificeReaderHarris[T Float](d T, plate contractionRatio[T], reD T, taps Taps) T {
	beta := plate.beta
	square := beta * beta
	fourth := square * square
	eighth := fourth * fourth
	upstream, downstream := orificeTapLengths(d, taps)
	a := powf(T(19000)*beta/reD, T(0.8))
	m2 := T(2) * downstream / plate.oneMinus
	total := T(0.5961) + T(T(0.0261)*square) - T(T(0.216)*eighth)
	total += T(T(0.000521) * powf(T(1e6)*beta/reD, T(0.7)))
	total += T((T(0.0188) + T(T(0.0063)*a)) * powf(beta, T(3.5)) * powf(T(1e6)/reD, T(0.3)))
	tap := T(0.043) + T(T(0.080)*exp(-T(10)*upstream)) - T(T(0.123)*exp(-T(7)*upstream))
	total += T(tap * (T(1) - T(T(0.11)*a)) * fourth / plate.oneMinusPow(4))
	total -= T(T(0.031) * (m2 - T(T(0.8)*powf(m2, T(1.1)))) * powf(beta, T(1.3)))
	if d < T(0.07112) {
		total += T(T(0.011) * (T(0.75) - beta) * (T(2.8) - d/T(0.0254)))
	}
	return total
}

func orificeRootTerms[T Float](c T, plate contractionRatio[T]) (T, T, T) {
	square := plate.beta * plate.beta
	cb := c * square
	gap4 := plate.oneMinusPow(4)
	q := sqrt(gap4 + T(cb*cb))
	return gap4, q, cb
}

// OrificeCoefficient returns the dimensionless Reader-Harris/Gallagher C for
// diameters d and do in metres, pipe Reynolds number reD, and pressure taps.
// With b=do/d, A=(19000*b/reD)^0.8 and M=2*L2/(1-b), the formula is
// C=0.5961+0.0261*b^2-0.216*b^8+0.000521*(1e6*b/reD)^0.7
// +(0.0188+0.0063*A)*b^3.5*(1e6/reD)^0.3
// +(0.043+0.080*exp(-10*L1)-0.123*exp(-7*L1))*(1-0.11*A)*b^4/(1-b^4)
// -0.031*(M-0.8*M^1.1)*b^1.3, plus 0.011*(0.75-b)*(2.8-d/0.0254)
// for d<0.07112. L1,L2 are (0,0), (0.0254/d,0.0254/d), or (1,0.47).
// InvalidInputError checks finite positive do (named d_o), then d, do<d,
// then finite positive reD (named re_d). NoValueError means a nonfinite result.
// Recalled validity: 0.05<=d<=1, do>=0.0125, 0.1<=b<=0.75, reD>=5000;
// these correlation ranges are documented and not checked.
func OrificeCoefficient[T Float](d T, do T, reD T, taps Taps) (T, error) {
	plate, err := strictThroat(d, do)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("re_d", reD); err != nil {
		return 0, err
	}
	return value(orificeReaderHarris(d, plate, reD, taps))
}

// OrificeExpansibility returns dimensionless eps=1-(0.351+0.256*b^4+0.93*b^8)*w,
// with b=do/d, u=(p1-p2)/p1, w=-expm1(log1p(-u)/kappa).
// Diameters are in metres, absolute pressures in Pa, kappa is dimensionless.
// InvalidInputError checks finite positive do (named d_o), then d, do<=d,
// finite positive p1, p2, p2<=p1, then finite positive kappa.
// NoValueError means a nonfinite result. Recalled p2/p1>=0.75 is not checked.
func OrificeExpansibility[T Float](d T, do T, p1 T, p2 T, kappa T) (T, error) {
	plate, err := orificeRatio(d, do)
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
		return 0, &InvalidInputError{Name: "p2", Reason: "must not be larger than the upstream pressure"}
	}
	if err := checkPositive("kappa", kappa); err != nil {
		return 0, err
	}
	square := plate.beta * plate.beta
	fourth := square * square
	eighth := fourth * fourth
	u := (p1 - p2) / p1
	w := -expM1(ln1p(-u) / kappa)
	poly := T(0.351) + T(T(0.256)*fourth) + T(T(0.93)*eighth)
	return value(T(1) - T(poly*w))
}

// OrificePressureLoss returns permanent pressure loss in Pa, (1-b^4)/(q+c*b^2)^2*dp,
// with b=do/d and q=sqrt(1-b^4+(c*b^2)^2), using stable differences near b=1.
// Diameters are in metres, c is dimensionless, measured differential dp is in Pa.
// InvalidInputError checks finite positive do (named d_o), then d, do<=d,
// finite positive c, then finite dp>=0. NoValueError means a nonfinite result.
func OrificePressureLoss[T Float](d T, do T, c T, dp T) (T, error) {
	plate, err := orificeRatio(d, do)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("c", c); err != nil {
		return 0, err
	}
	if err := checkNonNegative("dp", dp); err != nil {
		return 0, err
	}
	gap4, q, cb := orificeRootTerms(c, plate)
	sum := q + cb
	return value(gap4 / (sum * sum) * dp)
}

// OrificeLossCoefficient returns dimensionless K referred to pipe velocity,
// K=((1-b^4)/((q+c*b^2)*c*b^2))^2, q=sqrt(1-b^4+(c*b^2)^2), b=do/d.
// Diameters are in metres, c is dimensionless; differences near b=1 are stable.
// InvalidInputError checks finite positive do (named d_o), then d, do<=d,
// then finite positive c. NoValueError means a nonfinite result.
func OrificeLossCoefficient[T Float](d T, do T, c T) (T, error) {
	plate, err := orificeRatio(d, do)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("c", c); err != nil {
		return 0, err
	}
	gap4, q, cb := orificeRootTerms(c, plate)
	g := gap4 / ((q + cb) * cb)
	return value(g * g)
}

// OrificeQuarterCircleCoefficient returns dimensionless low-Reynolds-number
// C=((1.5084*b-1.16158)*b+0.3309)*b+0.73823, b=do/d, diameters in metres.
// InvalidInputError checks finite positive do (named d_o), then d, then do<d.
// NoValueError means a nonfinite result. Correlation validity is not checked.
func OrificeQuarterCircleCoefficient[T Float](d T, do T) (T, error) {
	plate, err := strictThroat(d, do)
	if err != nil {
		return 0, err
	}
	beta := plate.beta
	c := T(T(1.5084)*beta) - T(1.16158)
	c = T(c*beta) + T(0.3309)
	return value(T(c*beta) + T(0.73823))
}

// OrificeCoefficientFromLoss returns dimensionless C=sqrt((1-b^4)/(b^4*(k+2*sqrt(k)))),
// with b=do/d and stable differences near b=1. Diameters are in metres;
// dimensionless k is the permanent loss coefficient referred to pipe velocity.
// InvalidInputError checks finite positive do (named d_o), then d, do<d,
// then finite positive k. NoValueError means a nonfinite result.
func OrificeCoefficientFromLoss[T Float](d T, do T, k T) (T, error) {
	plate, err := strictThroat(d, do)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("k", k); err != nil {
		return 0, err
	}
	square := plate.beta * plate.beta
	fourth := square * square
	gap4 := plate.oneMinusPow(4)
	return value(sqrt(gap4 / (fourth * (k + T(T(2)*sqrt(k))))))
}
