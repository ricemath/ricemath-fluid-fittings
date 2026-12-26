package fluidfittings

import (
	"math"
	"testing"
)

func replayNozzles[T Float](t *testing.T) {
	expansibility := [3]int{90, 27, 54}
	if is32[T]() {
		expansibility = [3]int{81, 27, 54}
	}
	for _, tc := range []struct {
		name   string
		fn     any
		counts [3]int
	}{
		{"isa_1932_nozzle_coefficient", Isa1932NozzleCoefficient[T], [3]int{64, 16, 48}},
		{"long_radius_nozzle_coefficient", LongRadiusNozzleCoefficient[T], [3]int{63, 15, 48}},
		{"venturi_nozzle_coefficient", VenturiNozzleCoefficient[T], [3]int{26, 11, 15}},
		{"nozzle_expansibility", NozzleExpansibility[T], expansibility},
	} {
		r := replay[T](t, tc.name, tc.fn)
		t.Logf("%s %s: %+v", fileOf[T](), tc.name, r)
		if r.skipped {
			continue
		}
		if [3]int{r.rows, r.errorRows, r.xRows} != tc.counts {
			t.Errorf("%s: %+v, want %v", tc.name, r, tc.counts)
		}
	}
}

func TestIsa1932NozzleCoefficientReplayF64(t *testing.T) { replayNozzles[float64](t) }
func TestIsa1932NozzleCoefficientReplayF32(t *testing.T) { replayNozzles[float32](t) }

func TestNozzleExpansibilityFallsAsPressureRatioFalls(t *testing.T) {
	equal, err := NozzleExpansibility(0.1, 0.05, 1.0, 1.0, 1.4)
	requireFittingValue(t, equal, err, 1, 0)
	fittingTrend(t, []float64{1, 0.999, 0.9, 0.8}, false, func(p2 float64) (float64, error) {
		eps, err := NozzleExpansibility(0.1, 0.05, 1.0, p2, 1.4)
		if err == nil && !(eps > 0 && eps <= 1) {
			t.Fatalf("factor: %g", eps)
		}
		return eps, err
	})
}

func TestNozzleExpansibilityNearEqualPressures(t *testing.T) {
	eps, err := NozzleExpansibility(0.1, 0.05, 1.0, 1-1e-10, 1.4)
	if err != nil || !(math.Abs(eps-1) <= 1e-9) {
		t.Fatalf("near equal: %g, %v", eps, err)
	}
}

func TestIsa1932NozzleCoefficientLongRadiusNozzleCoefficientRiseWithReynoldsNumber(t *testing.T) {
	for _, fn := range []func(float64, float64, float64) (float64, error){Isa1932NozzleCoefficient[float64], LongRadiusNozzleCoefficient[float64]} {
		fittingTrend(t, []float64{2e4, 1e5, 1e6, 1e7}, true, func(re float64) (float64, error) { return fn(1, 0.5, re) })
	}
}

func TestVenturiNozzleCoefficientScale(t *testing.T) {
	c, err := VenturiNozzleCoefficient(1.0, 0.5)
	requireFittingValue(t, c, err, c, 0)
	scaled, err := VenturiNozzleCoefficient(2.0, 1.0)
	requireFittingValue(t, scaled, err, c, 0)
}

func TestNozzleExpansibilityInputChecks(t *testing.T) {
	for _, tc := range []struct {
		args [5]float64
		name string
	}{
		{[5]float64{0.1, 0.05, 1e5, 9e4, 1}, "kappa"},
		{[5]float64{0.1, 0.05, 1e5, 1.1e5, 1.4}, "p2"},
		{[5]float64{0, 0, 0, 0, 0}, "d_o"},
		{[5]float64{0, 0.05, 0, 0, 0}, "d"},
		{[5]float64{0.1, 0.1, 0, 0, 0}, "d_o"},
		{[5]float64{0.1, 0.05, 0, 0, 0}, "p1"},
		{[5]float64{0.1, 0.05, 1, 0, 0}, "p2"},
		{[5]float64{0.1, 0.05, 1, 1, math.NaN()}, "kappa"},
	} {
		a := tc.args
		_, err := NozzleExpansibility(a[0], a[1], a[2], a[3], a[4])
		if !errorMatches("InvalidInput:"+tc.name, err) {
			t.Errorf("%v: %v", a, err)
		}
	}
}

func TestIsa1932NozzleCoefficientLongRadiusNozzleCoefficientVenturiNozzleCoefficientInputChecks(t *testing.T) {
	for _, fn := range []func(float64, float64, float64) (float64, error){
		Isa1932NozzleCoefficient[float64], LongRadiusNozzleCoefficient[float64],
		func(d, do, _ float64) (float64, error) { return VenturiNozzleCoefficient(d, do) },
	} {
		for _, a := range [][2]float64{{0.1, 0.1}, {0.1, 0.2}, {0, 0}, {1, math.NaN()}} {
			_, err := fn(a[0], a[1], 1e5)
			if !errorMatches("InvalidInput:d_o", err) {
				t.Errorf("%v: %v", a, err)
			}
		}
	}
}
