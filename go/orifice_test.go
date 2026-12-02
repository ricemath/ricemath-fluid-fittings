package fluidfittings

import (
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-fittings-rust/go/internal/fixture"
)

func replayOrifices[T Float](t *testing.T) {
	expansibility := [3]int{110, 26, 84}
	loss := [3]int{79, 19, 58}
	coefficient := [3]int{35, 15, 19}
	if is32[T]() {
		expansibility = [3]int{98, 26, 72}
		loss[2], coefficient[2] = 60, 20
	}
	for _, tc := range []struct {
		name   string
		fn     any
		counts [3]int
	}{
		{"orifice_coefficient", func(a []T) (T, error) {
			return OrificeCoefficient(a[0], a[1], a[2], Taps(a[3]))
		}, [3]int{557, 17, 450}},
		{"orifice_expansibility", OrificeExpansibility[T], expansibility},
		{"orifice_pressure_loss", OrificePressureLoss[T], loss},
		{"orifice_loss_coefficient", OrificeLossCoefficient[T], coefficient},
	} {
		r := replay[T](t, tc.name, tc.fn)
		t.Logf("%s %s: %+v", fileOf[T](), tc.name, r)
		if [3]int{r.rows, r.errorRows, r.xRows} != tc.counts {
			t.Errorf("%s: %+v, want %v", tc.name, r, tc.counts)
		}
	}
}

func TestOrificeCoefficientReplayF64(t *testing.T) { replayOrifices[float64](t) }
func TestOrificeCoefficientReplayF32(t *testing.T) { replayOrifices[float32](t) }

func orificeNumber(t *testing.T, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("bad fixture number %q: %v", s, err)
	}
	return v
}

func orificeMoreReference(t *testing.T, f []string) fixtureRow {
	t.Helper()
	row := fixtureRow{o: orificeNumber(t, f[5]), k: orificeNumber(t, f[6]), mono: "-"}
	row.scale = math.Abs(row.o)
	if f[7] != "-" {
		x := orificeNumber(t, f[7])
		row.x = &x
		if !(math.Abs(x-row.o) <= 1e-9*row.scale) {
			t.Errorf("route X reference: %v", f)
		}
	}
	return row
}

func replayOrificeMore[T Float](t *testing.T) {
	path := "../tests/data/orifice_more.tsv"
	if is32[T]() {
		path = "../tests/data/orifice_more_f32.tsv"
	}
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	r := replayReport{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 8 {
			t.Fatalf("fixture width: %s", line)
		}
		d, do, k := T(orificeNumber(t, f[1])), T(orificeNumber(t, f[2])), T(orificeNumber(t, f[3]))
		var y T
		switch f[0] {
		case "orifice_quarter_circle_coefficient":
			y, err = OrificeQuarterCircleCoefficient(d, do)
		case "orifice_coefficient_from_loss":
			y, err = OrificeCoefficientFromLoss(d, do, k)
		default:
			t.Fatalf("unknown function: %s", f[0])
		}
		r.rows++
		if f[4] != "-" {
			r.errorRows++
			if !errorMatches("InvalidInput:"+f[4], err) {
				t.Errorf("%s: %v", line, err)
			}
			continue
		}
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		row := orificeMoreReference(t, f)
		for _, failure := range checkRoutes(row, float64(y), float64(epsilon[T]()), line, nil, &r) {
			t.Error(failure)
		}
	}
	t.Logf("%s: %+v", path, r)
	if r.rows != 43 || r.errorRows != 6 {
		t.Fatalf("replay counts: %+v", r)
	}
}

func TestOrificeQuarterCircleCoefficientOrificeCoefficientFromLossReplayF64(t *testing.T) {
	replayOrificeMore[float64](t)
}

func TestOrificeQuarterCircleCoefficientOrificeCoefficientFromLossReplayF32(t *testing.T) {
	replayOrificeMore[float32](t)
}

func orificeProperties[T Float](t *testing.T) {
	equal, err := OrificeExpansibility(T(0.1), T(0.05), T(1e5), T(1e5), T(1.4))
	if err != nil || equal != 1 {
		t.Fatalf("equal pressure: %v, %v", equal, err)
	}
	previous := equal
	for _, ratio := range []float64{0.99, 0.9, 0.8} {
		y, err := OrificeExpansibility(T(0.1), T(0.05), T(1e5), T(ratio)*T(1e5), T(1.4))
		if err != nil || !isFinite(y) || y >= previous {
			t.Fatalf("expansibility trend: %v, %v", y, err)
		}
		previous = y
	}
	for _, beta := range []float64{0.2, 0.5, 0.75} {
		for _, c := range []float64{0.6, 0.62} {
			y, err := OrificePressureLoss(T(0.1), T(beta)*T(0.1), T(c), T(1000))
			if err != nil || !isFinite(y) || y < 0 || y > 1000 {
				t.Fatalf("pressure loss bound: %v, %v", y, err)
			}
		}
	}
	zero, err := OrificeLossCoefficient(T(0.1), T(0.1), T(1))
	if err != nil || math.Float64bits(float64(zero)) != 0 {
		t.Fatalf("equal diameter loss: %v, %v", zero, err)
	}
}

func orificeInverseProperties[T Float](t *testing.T) {
	for _, beta := range []float64{0.3, 0.6} {
		for _, c := range []float64{0.6, 0.75, 1} {
			k, err := OrificeLossCoefficient(T(1), T(beta), T(c))
			if err != nil {
				t.Fatal(err)
			}
			back, err := OrificeCoefficientFromLoss(T(1), T(beta), k)
			if err != nil || !(abs(back-T(c)) <= T(32)*epsilon[T]()*T(c)) {
				t.Fatalf("round trip: %v, %v", back, err)
			}
		}
		last := T(math.Inf(1))
		for _, k := range []float64{0.01, 0.1, 1, 10, 100} {
			y, err := OrificeCoefficientFromLoss(T(1), T(beta), T(k))
			if err != nil || !isFinite(y) || y >= last {
				t.Fatalf("inverse trend: %v, %v", y, err)
			}
			last = y
		}
	}
}

func TestOrificeExpansibilityOrificePressureLossOrificeLossCoefficientProperties(t *testing.T) {
	orificeProperties[float64](t)
	orificeProperties[float32](t)
}

func TestOrificeCoefficientFromLossProperties(t *testing.T) {
	orificeInverseProperties[float64](t)
	orificeInverseProperties[float32](t)
}

func TestOrificeCoefficientSmallPipeSwitch(t *testing.T) {
	d, near := 0.07112, 0.07112*(1-1e-12)
	at, err := OrificeCoefficient(d, 0.5*d, 1e5, TapsCorner)
	if err != nil {
		t.Fatal(err)
	}
	below, err := OrificeCoefficient(near, 0.5*near, 1e5, TapsCorner)
	if err != nil || !(math.Abs(at-below) <= 1e-9) {
		t.Fatalf("small pipe switch: %v, %v, %v", at, below, err)
	}
}

func TestOrificeCoefficientRejectedInputsAndOrder(t *testing.T) {
	for _, tc := range []struct {
		a    [3]float64
		name string
	}{
		{[3]float64{0.1, 0.1, 1e5}, "d_o"},
		{[3]float64{0.1, 0.2, 1e5}, "d_o"},
		{[3]float64{0, 0, 0}, "d_o"},
		{[3]float64{0, 0.05, 0}, "d"},
		{[3]float64{0.1, 0.05, 0}, "re_d"},
		{[3]float64{0.1, 0.1, 0}, "d_o"},
	} {
		_, err := OrificeCoefficient(tc.a[0], tc.a[1], tc.a[2], TapsFlange)
		if !errorMatches("InvalidInput:"+tc.name, err) {
			t.Errorf("%v: %v", tc.a, err)
		}
	}
	_, err := OrificeExpansibility(0.1, 0.05, 1.0, 2.0, 1.4)
	if !errorMatches("InvalidInput:p2", err) {
		t.Errorf("pressure order: %v", err)
	}
}

func TestOrificeQuarterCircleCoefficientOrificeCoefficientFromLossNonfiniteInputs(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, 0} {
		_, err := OrificeQuarterCircleCoefficient(1.0, bad)
		if !errorMatches("InvalidInput:d_o", err) {
			t.Errorf("quarter circle %v: %v", bad, err)
		}
		_, err = OrificeCoefficientFromLoss(1.0, 0.5, bad)
		if !errorMatches("InvalidInput:k", err) {
			t.Errorf("inverse %v: %v", bad, err)
		}
	}
}
