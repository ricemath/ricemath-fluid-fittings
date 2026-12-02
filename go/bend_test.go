package fluidfittings

import (
	"math"
	"testing"
)

func replayFittings[T Float](t *testing.T) {
	sudden := [3]int{33, 11, 21}
	if is32[T]() {
		sudden = [3]int{31, 11, 20}
	}
	for _, tc := range []struct {
		name   string
		fn     any
		counts [3]int
	}{
		{"bend_rounded", BendRounded[T], [3]int{213, 21, 192}},
		{"bend_miter", BendMiter[T], [3]int{16, 6, 10}},
		{"contraction_sudden", ContractionSudden[T], sudden},
		{"contraction_rounded", ContractionRounded[T], [3]int{65, 16, 49}},
		{"contraction_conical", ContractionConical[T], [3]int{117, 21, 96}},
	} {
		r := replay[T](t, tc.name, tc.fn)
		t.Logf("%s %s: %+v", fileOf[T](), tc.name, r)
		if [3]int{r.rows, r.errorRows, r.xRows} != tc.counts {
			t.Errorf("%s: counts %+v, want %v", tc.name, r, tc.counts)
		}
	}
}
func TestBendRoundedContractionSuddenReplayF64(t *testing.T) { replayFittings[float64](t) }
func TestBendRoundedContractionSuddenReplayF32(t *testing.T) { replayFittings[float32](t) }

func requireFittingValue(t *testing.T, got float64, err error, want, k float64) {
	t.Helper()
	if err != nil || !closeBasis(got, want, k) {
		t.Fatalf("got %g, %v; want %g within %g eps", got, err, want, k)
	}
}

func requireFittingError(t *testing.T, err error, want string) {
	t.Helper()
	if !errorMatches(want, err) {
		t.Fatalf("got %v, want %s", err, want)
	}
}

func fittingTrend(t *testing.T, xs []float64, increasing bool, fn func(float64) (float64, error)) {
	t.Helper()
	previous, err := fn(xs[0])
	if err != nil {
		t.Fatal(err)
	}
	for _, x := range xs[1:] {
		next, err := fn(x)
		if err != nil || !(next > previous && increasing || next < previous && !increasing) {
			t.Fatalf("x %g: %g then %g (%v)", x, previous, next, err)
		}
		previous = next
	}
}

func TestBendMiterAt90(t *testing.T) {
	k, err := BendMiter(90.0)
	if err != nil || !(math.Abs(k-1.2020815)/1.2020815 <= 1e-7) {
		t.Fatalf("miter at 90: %g, %v", k, err)
	}
}

func TestBendRoundedFrictionless(t *testing.T) {
	for _, angle := range []float64{30, 90, 180} {
		k, err := BendRounded(1.0, 1.5, angle, 0)
		requireFittingValue(t, k, err, 0.10*math.Sin(angle*math.Pi/360), 8)
	}
}

func TestBendRoundedBendMiterRiseWithAngle(t *testing.T) {
	for _, fn := range []func(float64) (float64, error){BendMiter[float64], func(a float64) (float64, error) { return BendRounded(1.0, 1.5, a, 0.02) }} {
		fittingTrend(t, []float64{10, 45, 90, 135, 180}, true, fn)
	}
}

func TestBendRoundedScale(t *testing.T) {
	for _, a := range [][4]float64{{1, 1.5, 90, 0.02}, {0.5, 2, 45, 0}, {1, 4, 180, 0.015}} {
		k, err := BendRounded(a[0], a[1], a[2], a[3])
		requireFittingValue(t, k, err, k, 0)
		scaled, err := BendRounded(2*a[0], 2*a[1], a[2], a[3])
		requireFittingValue(t, scaled, err, k, 0)
	}
}

func TestBendRoundedBendMiterInputs(t *testing.T) {
	for _, angle := range []float64{0, 181, 180} {
		_, e1 := BendMiter(angle)
		_, e2 := BendRounded(1.0, 1.5, angle, 0)
		if angle == 180 {
			if e1 != nil || e2 != nil {
				t.Fatalf("closed endpoint: %v, %v", e1, e2)
			}
		} else {
			requireFittingError(t, e1, "InvalidInput:angle")
			requireFittingError(t, e2, "InvalidInput:angle")
		}
	}
}
