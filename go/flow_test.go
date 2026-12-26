package fluidfittings

import (
	"errors"
	"math"
	"testing"
)

func meterOf(code float64) Meter {
	switch int(code) {
	case 3:
		return NewIsa1932NozzleMeter()
	case 4:
		return NewLongRadiusNozzleMeter()
	case 5:
		return NewVenturiNozzleMeter()
	default:
		return NewOrificeMeter(Taps(code))
	}
}

func flowReplay[T Float](t *testing.T) {
	// Counts of the orifice rows only: the rows of the withdrawn nozzle meters are skipped.
	dpX := 60
	if is32[T]() {
		dpX = 61
	}
	for _, tc := range []struct {
		name   string
		fn     func([]T) (T, error)
		counts [3]int
	}{
		{"mass_flow", func(a []T) (T, error) {
			return MassFlow(meterOf(float64(a[0])), a[1], a[2], a[3], a[4], a[5], a[6])
		}, [3]int{193, 31, 150}},
		{"differential_pressure", func(a []T) (T, error) {
			return DifferentialPressure(meterOf(float64(a[0])), a[1], a[2], a[3], a[4], a[5], a[6])
		}, [3]int{102, 30, dpX}},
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

func TestMassFlowDifferentialPressureReplayF64(t *testing.T) { flowReplay[float64](t) }
func TestMassFlowDifferentialPressureReplayF32(t *testing.T) { flowReplay[float32](t) }

var flowMeters = []Meter{
	NewOrificeMeter(TapsCorner),
	NewOrificeMeter(TapsFlange),
	NewOrificeMeter(TapsDAndHalfD),
	NewIsa1932NozzleMeter(),
	NewLongRadiusNozzleMeter(),
	NewVenturiNozzleMeter(),
}

func TestMassFlowDifferentialPressureRoundTrips(t *testing.T) {
	for _, m := range flowMeters {
		for _, dp := range []float64{1e2, 1e4, 1e5} {
			qm, err := MassFlow(m, 0.1, 0.05, dp, 998.0, 1e-3, 1.0)
			if err != nil {
				t.Fatal(err)
			}
			got, err := DifferentialPressure(m, 0.1, 0.05, qm, 998.0, 1e-3, 1.0)
			if err != nil || math.Abs(got-dp) > 1e-12*dp {
				t.Errorf("%+v %v: %v %v", m, dp, got, err)
			}
		}
	}
}

func TestMassFlowVenturiSquareRootScaling(t *testing.T) {
	for _, dp := range []float64{1e2, 1e4, 1e5} {
		qm, err := MassFlow(NewVenturiNozzleMeter(), 0.1, 0.05, dp, 998.0, 1e-3, 1.0)
		if err != nil {
			t.Fatal(err)
		}
		dbl, err := MassFlow(NewVenturiNozzleMeter(), 0.1, 0.05, 4*dp, 998.0, 1e-3, 1.0)
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(dbl-2*qm) > 1e-14*2*qm {
			t.Errorf("dp %v: %v %v", dp, dbl, qm)
		}
	}
}

func TestMassFlowRisesWithPressure(t *testing.T) {
	for _, m := range flowMeters {
		prev := 0.0
		for _, dp := range []float64{1e2, 1e4, 1e5} {
			qm, err := MassFlow(m, 0.1, 0.05, dp, 998.0, 1e-3, 1.0)
			if err != nil || !(qm > prev) {
				t.Errorf("%+v: %v %v %v", m, qm, prev, err)
			}
			prev = qm
		}
	}
}

type flowCase struct {
	want                 string
	d, do, x, rho, mu, e float64
}

type flowSolver = func(Meter, float64, float64, float64, float64, float64, float64) (float64, error)

func TestMassFlowDifferentialPressureInputChecks(t *testing.T) {
	nan := math.NaN()
	cases := []flowCase{
		{"epsilon", 0.1, 0.05, 100, 998, 1e-3, 0},
		{"epsilon", 0.1, 0.05, 100, 998, 1e-3, 1.5},
		{"d_o", 0.1, 0.1, 100, 998, 1e-3, 1},
		{"d_o", 0.1, 0.2, 100, 998, 1e-3, 1},
		{"mu", 0.1, 0.05, 100, 998, 0, 1},
		{"rho", 0.1, 0.05, 100, nan, 0, 0},
	}
	solvers := map[string]flowSolver{
		"MassFlow":             MassFlow[float64],
		"DifferentialPressure": DifferentialPressure[float64],
	}
	for name, solve := range solvers {
		for _, m := range flowMeters {
			for _, c := range cases {
				_, err := solve(m, c.d, c.do, c.x, c.rho, c.mu, c.e)
				var bad *InvalidInputError
				if !errors.As(err, &bad) || bad.Name != c.want {
					t.Errorf("%s %+v %v: %v", name, m, c, err)
				}
			}
		}
	}
}
