package fluidfittings

import (
	"math"
	"testing"
)

func replayFittings[T Float](t *testing.T, names []string, functions []any, counts [][3]int) {
	for i, name := range names {
		r := replay[T](t, name, functions[i])
		t.Logf("%s %s: %+v", fileOf[T](), name, r)
		if [3]int{r.rows, r.errorRows, r.xRows} != counts[i] {
			t.Errorf("%s: counts %+v, want %v", name, r, counts[i])
		}
	}
}
func replayBends[T Float](t *testing.T) {
	replayFittings[T](t, []string{"bend_rounded", "bend_miter"},
		[]any{BendRounded[T], BendMiter[T]}, [][3]int{{213, 21, 192}, {16, 6, 10}})
}
func TestBendRoundedBendMiterReplayF64(t *testing.T) { replayBends[float64](t) }
func TestBendRoundedBendMiterReplayF32(t *testing.T) { replayBends[float32](t) }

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
func testBendInputs[T Float](t *testing.T) {
	for _, bad := range []float64{0, -1, 181, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := BendMiter(T(bad))
		requireFittingError(t, err, "InvalidInput:angle")
		_, err = BendRounded(T(1), T(1.5), T(bad), T(-1))
		requireFittingError(t, err, "InvalidInput:angle")
	}
	for _, angle := range []T{1, 180} {
		_, e1 := BendMiter(angle)
		_, e2 := BendRounded(T(1), T(1.5), angle, T(0))
		if e1 != nil || e2 != nil {
			t.Fatalf("angle %v: %v, %v", angle, e1, e2)
		}
	}
	small, large := math.SmallestNonzeroFloat64, math.MaxFloat64
	if is32[T]() {
		small, large = math.SmallestNonzeroFloat32, math.MaxFloat32
	}
	_, err := BendRounded(T(small), T(large), T(180), T(large))
	requireFittingError(t, err, "NoValue")
}
func TestBendRoundedBendMiterInputs(t *testing.T) {
	t.Run("float64", testBendInputs[float64])
	t.Run("float32", testBendInputs[float32])
}
