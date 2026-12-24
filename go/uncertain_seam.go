package fluidfittings

import "math"

// Dual is a value with its gradient (one partial derivative per input).
type Dual struct {
	V float64
	D []float64
}

func (d Dual) finite() bool { return !math.IsNaN(d.V) && !math.IsInf(d.V, 0) && allFinite(d.D) }

func (d Dual) equal(o Dual) bool {
	if d.V != o.V || len(d.D) != len(o.D) {
		return false
	}
	for i := range d.D {
		if d.D[i] != o.D[i] {
			return false
		}
	}
	return true
}

// Seam is one comparison q(x) > c of a plain function, where the formula
// changes.
type Seam struct {
	// Name is the input that the warning names.
	Name string
	// Q is the deciding quantity with its gradient.
	Q func(x []float64) Dual
	// C is the threshold.
	C float64
	// Project moves a point onto the seam.
	Project func(x []float64) []float64
}

// Eval returns the formula of the branches that mask selects (bit k set:
// q_k > c_k) with its gradient.
type Eval func(x []float64, mask uint) Dual

type outcome int

const (
	outPlain outcome = iota
	outCorner
	outJump
)

func scaled(g []float64, f float64) []float64 {
	out := make([]float64, len(g))
	for i, v := range g {
		out[i] = v * f
	}
	return out
}

// seamMasks returns the sides of the nominal point (bit k set: q_k > c_k), the
// seams within two standard deviations of their quantity, and the first such
// seam name.
func seamMasks(x, u []float64, corr [][]float64, seams []Seam) (mask0, near uint, first string) {
	for k, s := range seams {
		q := s.Q(x)
		if q.V > s.C {
			mask0 |= 1 << k
		}
		sd := stdOf(q.D, u, corr)
		if sd > 0 && math.Abs(q.V-s.C) <= 2*sd {
			near |= 1 << k
			if first == "" {
				first = s.Name
			}
		}
	}
	return mask0, near, first
}

// seamStep is the largest step of the value across a near seam, measured at
// the seam point. It is false when a side has no finite value or slope.
func seamStep(x []float64, mask0, near uint, seams []Seam, eval Eval) (float64, bool) {
	step := 0.0
	for k, s := range seams {
		if near&(1<<k) == 0 {
			continue
		}
		xs := s.Project(x)
		base := mask0 &^ (1 << k)
		a, b := eval(xs, base), eval(xs, base|(1<<k))
		if !a.finite() || !b.finite() {
			return 0, false
		}
		step = math.Max(step, math.Abs(a.V-b.V))
	}
	return step, true
}

// seamGradient chooses the gradient. Within two standard deviations of a
// seam, every combination of sides is evaluated with the full gradient of
// its side, and the one with the largest propagated standard deviation u is
// chosen, without mixing slopes. s is the step of the value across the seam,
// measured at the seam point. A corner (s at most 0.01 u) gives standard
// deviation u + s with the chosen gradient scaled by (u + s) / u. A jump, or a
// side with no finite slope, is unavailable.
func seamGradient(x, u []float64, corr [][]float64, seams []Seam, eval Eval) (grad []float64, out outcome, note string) {
	mask0, near, first := seamMasks(x, u, corr, seams)
	nominal := eval(x, mask0)
	if near == 0 {
		return nominal.D, outPlain, ""
	}
	bestU, best := -1.0, nominal
	differs := false
	for sub := uint(0); ; sub = (sub - near) & near {
		cand := eval(x, (mask0&^near)|sub)
		if !cand.finite() {
			return nil, outJump, ""
		}
		differs = differs || !cand.equal(nominal)
		if uc := stdOf(cand.D, u, corr); uc > bestU {
			bestU, best = uc, cand
		}
		if sub == near {
			break
		}
	}
	if !differs {
		return nominal.D, outPlain, ""
	}
	step, ok := seamStep(x, mask0, near, seams, eval)
	if !ok {
		return nil, outJump, ""
	}
	if step <= 0.01*bestU {
		f := 1.0
		if bestU > 0 {
			f = (bestU + step) / bestU
		}
		return scaled(best.D, f), outCorner, first
	}
	return nil, outJump, ""
}

// PropagateSeams is Propagate with the seam rules. A corner gives the result
// with a near_limit Warning naming the seam input. A jump gives an output
// with NaN and an inspectable Err, and the same error.
func PropagateSeams[T Float](
	plain T, plainErr error,
	inputs []Measured[T], corr [][]float64, limits []Limit,
	seams []Seam, eval Eval,
) (Uncertain[T], error) {
	oc, name := outPlain, ""
	u := make([]float64, len(inputs))
	for i, m := range inputs {
		u[i] = float64(m.StdDev)
	}
	out, err := Propagate(plain, plainErr, inputs, corr, limits, func(x []float64) []float64 {
		var g []float64
		g, oc, name = seamGradient(x, u, corr, seams, eval)
		if oc == outJump {
			return make([]float64, len(x))
		}
		return g
	})
	if err != nil {
		return out, err
	}
	switch oc {
	case outPlain:
	case outCorner:
		if out.Warning == nil {
			out.Warning = &Warning{Kind: WarningNearLimit, Input: name}
		}
	case outJump:
		for _, m := range inputs {
			if m.StdDev != 0 {
				out = unavailable[T]("the formula changes within 2 standard deviations of the nominal point")
				return out, out.Err
			}
		}
	}
	return out, nil
}
