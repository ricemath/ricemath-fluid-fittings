package fluidfittings

import (
	"errors"
	"math"
	"testing"
)

func replayBends[T Float](t *testing.T) {
	for _, tc := range []struct {
		name   string
		fn     any
		counts [3]int
	}{
		{"bend_rounded", BendRounded[T], [3]int{213, 21, 192}},
		{"bend_miter", BendMiter[T], [3]int{16, 6, 10}},
	} {
		r := replay[T](t, tc.name, tc.fn)
		t.Logf("%s %s: %+v", fileOf[T](), tc.name, r)
		if [3]int{r.rows, r.errorRows, r.xRows} != tc.counts {
			t.Errorf("%s: counts %+v, want %v", tc.name, r, tc.counts)
		}
	}
}

func TestBendRoundedBendMiterReplayF64(t *testing.T) { replayBends[float64](t) }
func TestBendRoundedBendMiterReplayF32(t *testing.T) { replayBends[float32](t) }

func requireFittingValue(t *testing.T, got float64, err error, want, k float64) {
	t.Helper()
	if err != nil || !(math.Abs(got-want) <= k*float64(epsilon[float64]())*math.Abs(want)) {
		t.Fatalf("got %g, %v; want %g within %g eps", got, err, want, k)
	}
}

func requireFittingInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != name {
		t.Fatalf("got %v, want InvalidInputError for %s", err, name)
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
	var previousRounded, previousMiter float64
	for _, angle := range []float64{10, 45, 90, 135, 180} {
		rounded, er := BendRounded(1.0, 1.5, angle, 0.02)
		miter, em := BendMiter(angle)
		if er != nil || em != nil || !(rounded > previousRounded && miter > previousMiter) {
			t.Fatalf("angle %g: rounded %g (%v), miter %g (%v)", angle, rounded, er, miter, em)
		}
		previousRounded, previousMiter = rounded, miter
	}
}

func TestBendRoundedScale(t *testing.T) {
	for _, a := range [][4]float64{{1, 1.5, 90, 0.02}, {0.5, 2, 45, 0}, {1, 4, 180, 0.015}} {
		k, e1 := BendRounded(a[0], a[1], a[2], a[3])
		scaled, e2 := BendRounded(2*a[0], 2*a[1], a[2], a[3])
		if e1 != nil || e2 != nil || math.Float64bits(k) != math.Float64bits(scaled) {
			t.Fatalf("scale %v: %g (%v), %g (%v)", a, k, e1, scaled, e2)
		}
	}
}

func testBendInputs[T Float](t *testing.T) {
	for _, angle := range []float64{0, -1, 181, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := BendMiter(T(angle))
		requireFittingInvalid(t, err, "angle")
		_, err = BendRounded(T(1), T(1.5), T(angle), T(-1))
		requireFittingInvalid(t, err, "angle")
	}
	for _, angle := range []T{1, 180} {
		if _, err := BendMiter(angle); err != nil {
			t.Fatal(err)
		}
		if _, err := BendRounded(T(1), T(1.5), angle, T(0)); err != nil {
			t.Fatal(err)
		}
	}
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err := BendRounded(T(bad), T(0), T(0), T(-1))
		requireFittingInvalid(t, err, "d")
		_, err = BendRounded(T(1), T(bad), T(0), T(-1))
		requireFittingInvalid(t, err, "rc")
	}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
		_, err := BendRounded(T(1), T(1.5), T(90), T(bad))
		requireFittingInvalid(t, err, "fd")
	}
	small, large := math.SmallestNonzeroFloat64, math.MaxFloat64
	if is32[T]() {
		small, large = math.SmallestNonzeroFloat32, math.MaxFloat32
	}
	_, err := BendRounded(T(small), T(large), T(180), T(large))
	var noValue *NoValueError
	if !errors.As(err, &noValue) {
		t.Fatalf("overflow: %v", err)
	}
}

func TestBendRoundedBendMiterInputs(t *testing.T) {
	t.Run("float64", testBendInputs[float64])
	t.Run("float32", testBendInputs[float32])
}
