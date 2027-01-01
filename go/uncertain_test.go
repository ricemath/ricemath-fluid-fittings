package fluidfittings

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(1, math.Abs(b)) }

// product is f = x0 * x1 with gradient (x1, x0).
func product(x []float64) []float64 { return []float64{x[1], x[0]} }

func TestPropagateCorrelatedAndExact(t *testing.T) {
	in := []Measured[float64]{{Value: 3, StdDev: 0.1}, {Value: 4, StdDev: 0.2}}
	lim := []Limit{Free("a"), Free("b")}
	g := []float64{4, 3}
	for name, c := range map[string]struct {
		r    [][]float64
		want float64
	}{
		"omitted":     {nil, 0.4*0.4 + 0.6*0.6},
		"identity":    {[][]float64{{1, 0}, {0, 1}}, 0.4*0.4 + 0.6*0.6},
		"nonidentity": {[][]float64{{1, 0.5}, {0.5, 1}}, 0.4*0.4 + 0.6*0.6 + 2*0.5*g[0]*g[1]*0.1*0.2},
	} {
		got, err := Propagate(12.0, nil, in, c.r, lim, product)
		if err != nil || !near(got.StdDev, math.Sqrt(c.want)) {
			t.Fatalf("%s: got %v, %v want %v", name, got.StdDev, err, math.Sqrt(c.want))
		}
		if got.Gradient[0] != 4 || got.Gradient[1] != 3 || got.Warning != nil {
			t.Fatalf("%s: gradient or warning wrong: %+v", name, got)
		}
	}
	// One exact input contributes zero; the gradient is still returned.
	in[1].StdDev = 0
	got, err := Propagate(12.0, nil, in, [][]float64{{1, 0.9}, {0.9, 1}}, lim, product)
	if err != nil || !near(got.StdDev, 0.4) || got.Gradient[1] != 3 {
		t.Fatalf("one exact: %+v %v", got, err)
	}
	in[0].StdDev = 0
	got, err = Propagate(12.0, nil, in, nil, lim, product)
	if err != nil || got.StdDev != 0 {
		t.Fatalf("all exact: %+v %v", got, err)
	}
	// All exact with a slope that is not finite: standard deviation 0.
	got, err = Propagate(12.0, nil, in, nil, lim, func([]float64) []float64 { return []float64{math.Inf(1), 0} })
	if err != nil || got.StdDev != 0 || got.Err != nil {
		t.Fatalf("all exact, infinite slope: %+v %v", got, err)
	}
	// float32 works too.
	in32 := []Measured[float32]{{Value: 3, StdDev: 0.1}, {Value: 4, StdDev: 0.2}}
	g32, err := Propagate(float32(12), nil, in32, nil, lim, product)
	if err != nil || math.Abs(float64(g32.StdDev)-math.Sqrt(0.52)) > 1e-6 {
		t.Fatalf("float32: %+v %v", g32, err)
	}
}

func TestStdOfOverflowDoesNotBecomeZero(t *testing.T) {
	ordinary := stdOf([]float64{2, 1}, []float64{0, 3}, nil)
	if ordinary != 3 {
		t.Fatalf("ordinary: got %v want 3", ordinary)
	}
	exactHuge := stdOf([]float64{1e200, 1}, []float64{0, 1}, nil)
	if exactHuge != 1 {
		t.Fatalf("exact huge slope: got %v want 1", exactHuge)
	}
	corr := [][]float64{{1, -0.5}, {-0.5, 1}}
	large := stdOf([]float64{1e200, 1e200}, []float64{1, 1}, corr)
	if math.Abs(large/1e200-1) > 1e-15 {
		t.Fatalf("correlated overflow: got %v want 1e200", large)
	}
}

func TestPropagateRejectsBadCorrelation(t *testing.T) {
	in := []Measured[float64]{{Value: 3, StdDev: 0.1}, {Value: 4, StdDev: 0.2}}
	lim := []Limit{Free("a"), Free("b")}
	for _, r := range [][][]float64{
		{{1, 0.5}, {0.4, 1}},
		{{1, 2}, {2, 1}},
		{{2, 0}, {0, 1}},
		{{1, 0}},
		{{1, 0.9, 0}, {0.9, 1, 0}},
	} {
		if _, err := Propagate(12.0, nil, in, r, lim, product); err == nil {
			var ce *CorrelationError
			t.Fatalf("matrix %v accepted (%v)", r, errors.As(err, &ce))
		}
	}
	// Perfect correlation is positive semidefinite and valid; this one is not.
	if _, err := Propagate(12.0, nil, in, [][]float64{{1, 1}, {1, 1}}, lim, product); err != nil {
		t.Fatalf("perfect correlation rejected: %v", err)
	}
	three := []Measured[float64]{{Value: 1}, {Value: 1}, {Value: 1}}
	bad := [][]float64{{1, 0.9, -0.9}, {0.9, 1, 0.9}, {-0.9, 0.9, 1}}
	var ce *CorrelationError
	_, err := Propagate(1.0, nil, three, bad, []Limit{Free("a"), Free("b"), Free("c")},
		func([]float64) []float64 { return []float64{1, 1, 1} })
	if !errors.As(err, &ce) {
		t.Fatalf("indefinite matrix: %v", err)
	}
}

func TestRejectInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.Inf(-1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var se *StdDevError
		if !errors.As(err, &se) || !strings.Contains(err.Error(), "std_dev") || !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("std %v: %v", s, err)
		}
		in := []Measured[float64]{{Value: 1, StdDev: 0.1}, {Value: 1, StdDev: s}}
		_, err = Propagate(1.0, nil, in, nil, []Limit{Free("a"), Free("b")}, product)
		if !errors.As(err, &se) || se.Input != "b" || !strings.Contains(err.Error(), "std_dev of input `b`") {
			t.Fatalf("propagate std %v: %v", s, err)
		}
	}
	if m, err := NewMeasured(1.0, 0); err != nil || m != Exact(1.0) {
		t.Fatalf("zero std: %v %v", m, err)
	}
	if _, err := NewMeasured(float32(1), float32(math.NaN())); err == nil {
		t.Fatal("float32 NaN accepted")
	}
}

func TestNearLimitIsNotInvalidNominal(t *testing.T) {
	lim := []Limit{Above("d", 0), Free("b")}
	in := []Measured[float64]{{Value: 0.15, StdDev: 0.1}, {Value: 1, StdDev: 0.1}}
	got, err := Propagate(1.0, nil, in, nil, lim, product)
	if err != nil || got.Warning == nil || got.Warning.Kind != WarningNearLimit || got.Warning.Input != "d" {
		t.Fatalf("near limit: %+v %v", got, err)
	}
	if got.Warning.String() != "near_limit: d" || !strings.Contains(got.String(), "warning: near_limit: d") {
		t.Fatalf("string: %q %q", got.Warning, got)
	}
	if got.StdDev == 0 || len(got.Gradient) != 2 {
		t.Fatalf("result is not full: %+v", got)
	}
	// Upper bound, and a nominal value out of range: the plain error.
	lim[0] = Limit{Name: "d", Hi: 1, HasHi: true}
	in[0] = Measured[float64]{Value: 0.9, StdDev: 0.1}
	if got, err = Propagate(1.0, nil, in, nil, lim, product); err != nil || got.Warning == nil {
		t.Fatalf("upper limit: %+v %v", got, err)
	}
	plain := &InvalidInputError{Name: "d", Reason: "must be > 0"}
	_, err = Propagate(0.0, plain, in, nil, lim, product)
	var ie *InvalidInputError
	if !errors.As(err, &ie) || ie != plain || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("plain error: %v", err)
	}
	// No warning when the input is exact.
	in[0].StdDev = 0
	got, err = Propagate(1.0, nil, in, nil, lim, product)
	if err != nil {
		t.Fatalf("exact input: %v", err)
	}
	if got.Warning != nil {
		t.Fatalf("warning for an exact input: %+v", got)
	}
}

// stepFn: f = a x for x <= c, f = b x + k for x > c, one input, one seam.
func stepFn(a, b, k float64) ([]Seam, Eval) {
	const c = 1.0
	q := func(x []float64) Dual { return Dual{V: x[0], D: []float64{1}} }
	seams := []Seam{{Name: "x", Q: q, C: c, Project: func([]float64) []float64 { return []float64{c} }}}
	eval := func(x []float64, mask uint) Dual {
		if mask&1 != 0 {
			return Dual{V: b*x[0] + k, D: []float64{b}}
		}
		return Dual{V: a * x[0], D: []float64{a}}
	}
	return seams, eval
}

func TestSeamChoosesLargestWithoutMixing(t *testing.T) {
	// Continuous at c = 1: a = 1, b = 3, k = -2. Nominal on the low side.
	seams, eval := stepFn(1, 3, -2)
	in := []Measured[float64]{{Value: 0.9, StdDev: 0.1}}
	got, err := PropagateSeams(0.9, nil, in, nil, []Limit{Free("x")}, seams, eval)
	if err != nil || !near(got.StdDev, 0.3) || got.Gradient[0] != 3 {
		t.Fatalf("low side: %+v %v", got, err)
	}
	if got.Warning == nil || got.Warning.Input != "x" {
		t.Fatalf("corner needs a warning: %+v", got)
	}
	// Far from the seam: the slope of the own side, no warning.
	in[0].Value = 0.5
	got, err = PropagateSeams(0.5, nil, in, nil, []Limit{Free("x")}, seams, eval)
	if err != nil || !near(got.StdDev, 0.1) || got.Warning != nil {
		t.Fatalf("far: %+v %v", got, err)
	}
	// Nominal on the high side with the larger slope on the low side.
	seams, eval = stepFn(3, 1, 2)
	in[0].Value = 1.1
	got, err = PropagateSeams(3.3, nil, in, nil, []Limit{Free("x")}, seams, eval)
	if err != nil || !near(got.StdDev, 0.3) || got.Gradient[0] != 3 {
		t.Fatalf("high side: %+v %v", got, err)
	}
}

func TestSeamCombinationsWithCorrelation(t *testing.T) {
	// Two inputs, two seams (x0 > 1, x1 > 1). Slopes per mask are different
	// vectors; the selected one must be a whole vector of one combination.
	grads := map[uint][]float64{0: {1, 1}, 1: {5, -1}, 2: {-1, 5}, 3: {2, 2}}
	mk := func(i int) Seam {
		return Seam{
			Name: []string{"x0", "x1"}[i],
			Q: func(x []float64) Dual {
				d := []float64{0, 0}
				d[i] = 1
				return Dual{V: x[i], D: d}
			}, C: 1, Project: func(x []float64) []float64 { y := append([]float64(nil), x...); y[i] = 1; return y },
		}
	}
	eval := func(_ []float64, m uint) Dual { return Dual{V: 0, D: grads[m]} }
	in := []Measured[float64]{{Value: 1.05, StdDev: 0.1}, {Value: 1.05, StdDev: 0.1}}
	lim := []Limit{Free("x0"), Free("x1")}
	for _, r := range [][][]float64{nil, {{1, 0.9}, {0.9, 1}}, {{1, -0.9}, {-0.9, 1}}} {
		want := -1.0
		for _, g := range grads {
			want = math.Max(want, stdOf(g, []float64{0.1, 0.1}, r))
		}
		got, err := PropagateSeams(0.0, nil, in, r, lim, mustSeams(mk(0), mk(1)), eval)
		whole := false
		for _, g := range grads {
			whole = whole || (got.Gradient[0] == g[0] && got.Gradient[1] == g[1] && near(stdOf(g, []float64{0.1, 0.1}, r), want))
		}
		if err != nil || !near(got.StdDev, want) || !whole {
			t.Fatalf("r=%v: got %+v %v want %v", r, got, err, want)
		}
	}
}

func mustSeams(s ...Seam) []Seam { return s }

func TestSeamCornerAtThreshold(t *testing.T) {
	// Step s = 0.002 with u = 0.3 (slope 3, std 0.1): s <= 0.01 u = 0.003.
	seams, eval := stepFn(1, 3, -2+0.002)
	in := []Measured[float64]{{Value: 0.9, StdDev: 0.1}}
	got, err := PropagateSeams(0.9, nil, in, nil, []Limit{Free("x")}, seams, eval)
	u, s := 0.3, 0.002
	if err != nil || !near(got.StdDev, u+s) || !near(float64(got.Gradient[0]), 3*(u+s)/u) {
		t.Fatalf("corner: %+v %v", got, err)
	}
	if got.Warning == nil || got.Warning.Kind != WarningNearLimit {
		t.Fatalf("corner warning: %+v", got)
	}
	// Exactly at the threshold s = 0.01 u is still a corner.
	seams, eval = stepFn(1, 3, -2+0.01*0.3)
	got, err = PropagateSeams(0.9, nil, in, nil, []Limit{Free("x")}, seams, eval)
	if err != nil || got.Err != nil {
		t.Fatalf("threshold: %+v %v", got, err)
	}
	// Zero u: no seam is near, no division by zero. Zero s: factor 1.
	in[0].StdDev = 0
	got, err = PropagateSeams(0.9, nil, in, nil, []Limit{Free("x")}, seams, eval)
	if err != nil || got.StdDev != 0 || got.Warning != nil || math.IsNaN(float64(got.Gradient[0])) {
		t.Fatalf("zero u: %+v %v", got, err)
	}
	// Zero slopes on both sides and zero step: plain.
	flat, flatEval := stepFn(0, 0, 0)
	in[0].StdDev = 0.1
	got, err = PropagateSeams(0.0, nil, in, nil, []Limit{Free("x")}, flat, flatEval)
	if err != nil || got.StdDev != 0 || got.Err != nil {
		t.Fatalf("flat: %+v %v", got, err)
	}
}

func TestSeamJumpIsolatedOutput(t *testing.T) {
	// Step 0.1 with u = 0.3: far above 0.01 u.
	seams, eval := stepFn(1, 3, -2+0.1)
	in := []Measured[float64]{{Value: 0.9, StdDev: 0.1}}
	jump, err := PropagateSeams(0.9, nil, in, nil, []Limit{Free("x")}, seams, eval)
	var ue *UnavailableError
	if !math.IsNaN(jump.Value) || !math.IsNaN(jump.StdDev) || !errors.As(jump.Err, &ue) || ue.Reason == "" {
		t.Fatalf("jump output: %+v", jump)
	}
	if !errors.As(err, &ue) || !errors.Is(err, ErrNoValue) {
		t.Fatalf("a single unavailable output must give an error: %v", err)
	}
	ok, err := Propagate(1.0, nil, in, nil, []Limit{Free("x")}, func([]float64) []float64 { return []float64{2} })
	if err != nil {
		t.Fatal(err)
	}
	outs, err := Outputs(jump, ok)
	if err != nil || len(outs) != 2 || outs[1].StdDev != 0.2 || outs[0].Err == nil {
		t.Fatalf("one output remains: %+v %v", outs, err)
	}
	if _, err = Outputs(jump, jump); !errors.As(err, &ue) {
		t.Fatalf("no output remains: %v", err)
	}
	if _, err = Outputs[float64](); err == nil {
		t.Fatal("empty outputs must be an error")
	}
	if !strings.Contains(jump.String(), "unavailable") {
		t.Fatalf("string: %s", jump)
	}
	// A slope that is not finite is unavailable too.
	bad, err := Propagate(1.0, nil, in, nil, []Limit{Free("x")}, func([]float64) []float64 { return []float64{math.Inf(1)} })
	if err == nil || bad.Err == nil || !math.IsNaN(bad.Value) {
		t.Fatalf("infinite slope: %+v %v", bad, err)
	}
	// An exact input never meets a jump.
	in[0].StdDev = 0
	if got, err := PropagateSeams(0.9, nil, in, nil, []Limit{Free("x")}, seams, eval); err != nil || got.StdDev != 0 {
		t.Fatalf("exact: %+v %v", got, err)
	}
}

func TestSeamNonFiniteSideIsJump(t *testing.T) {
	seams, _ := stepFn(1, 3, -2)
	eval := func(_ []float64, mask uint) Dual {
		if mask&1 != 0 {
			return Dual{V: 0, D: []float64{math.Inf(1)}}
		}
		return Dual{V: 0, D: []float64{1}}
	}
	in := []Measured[float64]{{Value: 0.9, StdDev: 0.1}}
	got, err := PropagateSeams(0.9, nil, in, nil, []Limit{Free("x")}, seams, eval)
	if err == nil || got.Err == nil {
		t.Fatalf("non-finite side: %+v %v", got, err)
	}
}

func TestPropagateKeepsPlainBits(t *testing.T) {
	in := []Measured[float32]{{Value: 3, StdDev: 0.1}, {Value: 4, StdDev: 0}}
	got, err := Propagate(float32(0.1)+float32(0.2), nil, in, nil, []Limit{Free("a"), Free("b")}, product)
	if err != nil || got.Value != float32(0.1)+float32(0.2) {
		t.Fatalf("%+v %v", got, err)
	}
}
