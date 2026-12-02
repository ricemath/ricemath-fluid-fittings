package fluidfittings

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-fittings-rust/go/internal/fixture"
)

func replayContractions[T Float](t *testing.T) {
	sudden := [3]int{33, 11, 21}
	if is32[T]() {
		sudden = [3]int{31, 11, 20}
	}
	replayFittings[T](t, []string{"contraction_sudden", "contraction_rounded", "contraction_conical"},
		[]any{ContractionSudden[T], ContractionRounded[T], ContractionConical[T]},
		[][3]int{sudden, {65, 16, 49}, {117, 21, 96}})
}
func TestContractionSuddenContractionRoundedContractionConicalReplayF64(t *testing.T) {
	replayContractions[float64](t)
}
func TestContractionSuddenContractionRoundedContractionConicalReplayF32(t *testing.T) {
	replayContractions[float32](t)
}

func replayBeveled[T Float](t *testing.T) {
	file := "contraction_beveled.tsv"
	if is32[T]() {
		file = "contraction_beveled_f32.tsv"
	}
	table, err := fixture.Read("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Join(table.Columns, "\t") != "function\ta1\ta2\ta3\ta4\terror\to\tk\tx" {
		t.Fatalf("columns: %v", table.Columns)
	}
	num := func(s string) float64 {
		v, ok, err := fixture.Float(s)
		if err != nil || !ok {
			t.Fatalf("number %q: %v", s, err)
		}
		return v
	}
	r := replayReport{}
	for _, f := range table.Rows {
		if f[0] != "contraction_beveled" {
			t.Fatalf("unexpected function %s", f[0])
		}
		r.rows++
		got, err := ContractionBeveled(T(num(f[1])), T(num(f[2])), T(num(f[3])), T(num(f[4])))
		if f[5] != "-" {
			r.errorRows++
			if !errorMatches(f[5], err) {
				t.Errorf("%v: %v", f, err)
			}
			continue
		}
		row := fixtureRow{o: num(f[6]), k: num(f[7]), mono: "-"}
		row.scale = math.Abs(row.o)
		if f[8] != "-" {
			x := num(f[8])
			row.x = &x
		}
		if err != nil {
			t.Fatalf("%v: %v", f, err)
		}
		for _, failure := range checkRoutes(row, float64(got), float64(epsilon[T]()), file+strings.Join(f, " "), nil, &r) {
			t.Error(failure)
		}
	}
	t.Logf("%s: %+v", file, r)
	if r.rows != 54 || r.errorRows != 6 || r.xRows == 0 {
		t.Errorf("counts: %+v", r)
	}
}

func TestContractionBeveledReplayF64(t *testing.T) { replayBeveled[float64](t) }
func TestContractionBeveledReplayF32(t *testing.T) { replayBeveled[float32](t) }

func TestContractionSuddenContractionRoundedContractionConicalEqualDiameters(t *testing.T) {
	for _, rc := range []float64{0, 2.5} {
		k, err := ContractionRounded(2.5, 2.5, rc)
		requireFittingValue(t, k, err, 0, 0)
	}
	k, err := ContractionSudden(1.0, 1)
	requireFittingValue(t, k, err, 0, 0)
	for _, fd := range []float64{0, 0.02, 1, 100} {
		for _, a := range [][2]float64{{1, 30}, {0.4, 180}} {
			k, err := ContractionConical(a[0], a[0], a[1], fd)
			requireFittingValue(t, k, err, 0, 0)
		}
	}
}

func TestContractionSuddenSharpEntranceLimit(t *testing.T) {
	k, err := ContractionSudden(1.0, 1e-6)
	if err != nil || !(math.Abs(k-0.5700) < 1e-5) {
		t.Fatalf("sharp limit: %g, %v", k, err)
	}
}

func TestContractionRoundedContractionConicalMatchSudden(t *testing.T) {
	for _, beta := range []float64{0.2, 0.5, 0.9} {
		sudden, err := ContractionSudden(1.0, beta)
		if err != nil {
			t.Fatal(err)
		}
		rounded, err := ContractionRounded(1.0, beta, 0)
		requireFittingValue(t, rounded, err, sudden, 16)
		conical, err := ContractionConical(1.0, beta, 180, 0)
		requireFittingValue(t, conical, err, sudden, 16)
	}
}

func TestContractionBeveledZeroLengthIsSudden(t *testing.T) {
	for _, beta := range []float64{0.2, 0.5, 0.8, 1 - 0x1p-20} {
		sudden, err := ContractionSudden(1.0, beta)
		if err != nil {
			t.Fatal(err)
		}
		for _, angle := range []float64{10, 90, 170} {
			k, err := ContractionBeveled(1.0, beta, 0, angle)
			requireFittingValue(t, k, err, sudden, 8)
		}
	}
}

func TestContractionSuddenContractionBeveledFallsAsBetaRises(t *testing.T) {
	fittingTrend(t, []float64{0.1, 0.3, 0.5, 0.7, 0.9, 0.99}, false,
		func(b float64) (float64, error) { return ContractionSudden(1.0, b) })
	fittingTrend(t, []float64{0.1, 0.2, 0.35, 0.5, 0.65, 0.8, 0.9}, false,
		func(b float64) (float64, error) { return ContractionBeveled(1.0, b, 0.05*b, 30) })
}

func TestContractionBeveledScaleDoesNotMatter(t *testing.T) {
	for _, beta := range []float64{0.2, 0.5, 0.8} {
		one, err := ContractionBeveled(1.0, beta, 0.05*beta, 30)
		if err != nil {
			t.Fatal(err)
		}
		two, err := ContractionBeveled(2.0, 2*beta, 0.1*beta, 30)
		requireFittingValue(t, two, err, one, 4)
	}
}

func TestContractionSuddenContractionRoundedContractionConicalContractionBeveledInputs(t *testing.T) {
	for _, tc := range []struct {
		fn   any
		args []float64
		name string
	}{
		{ContractionSudden[float64], []float64{1, 2}, "d2"},
		{ContractionRounded[float64], []float64{1, 2, 0}, "d2"},
		{ContractionRounded[float64], []float64{1, 0.5, 0.75}, "rc"},
		{ContractionConical[float64], []float64{1, 2, 30, 0}, "d2"},
		{ContractionConical[float64], []float64{1, 0.5, 0, 0.02}, "angle"},
		{ContractionConical[float64], []float64{1, 0.5, 181, 0.02}, "angle"},
		{ContractionBeveled[float64], []float64{1, 1, -1, 0}, "d2"},
		{ContractionBeveled[float64], []float64{1, 0.5, -1, 0}, "l"},
		{ContractionBeveled[float64], []float64{1, 0.5, 0, 180}, "angle"},
	} {
		_, err := replayCall[float64](tc.fn, tc.args)
		requireFittingError(t, err, "InvalidInput:"+tc.name)
	}
}
