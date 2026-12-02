package fluidfittings

import (
	"errors"
	"math"
	"testing"
)

func replayExpansion[T Float](t *testing.T) {
	want := [3]int{44, 11, 32}
	if is32[T]() {
		want = [3]int{41, 11, 30}
	}
	r := replay[T](t, "expansion_sudden", ExpansionSudden[T])
	t.Logf("%s expansion_sudden: %+v", fileOf[T](), r)
	if [3]int{r.rows, r.errorRows, r.xRows} != want {
		t.Fatalf("counts: %+v, want %v", r, want)
	}
}

func TestExpansionSuddenReplayF64(t *testing.T) { replayExpansion[float64](t) }
func TestExpansionSuddenReplayF32(t *testing.T) { replayExpansion[float32](t) }

func TestExpansionSuddenLimits(t *testing.T) {
	k64, e64 := ExpansionSudden(0.2, 0.2)
	k32, e32 := ExpansionSudden(float32(7), 7)
	if e64 != nil || e32 != nil || math.Float64bits(k64) != 0 || math.Float32bits(k32) != 0 {
		t.Fatal("equal diameters must give positive zero")
	}
	k, err := ExpansionSudden(1e-9, 1.0)
	requireFittingValue(t, k, err, 1, 4)
}

func TestExpansionSuddenScale(t *testing.T) {
	for _, a := range [][2]float64{{0.3, 0.7}, {0.9, 1}, {0.999999, 1}} {
		k, err := ExpansionSudden(a[0], a[1])
		requireFittingValue(t, k, err, k, 0)
		for _, scale := range []float64{8, 1.0 / 1024} {
			scaled, err := ExpansionSudden(scale*a[0], scale*a[1])
			requireFittingValue(t, scaled, err, k, 0)
		}
	}
}

func TestExpansionSuddenDownstreamBasis(t *testing.T) {
	for _, a := range [][2]float64{{0.5, 1}, {0.25, 1}, {0.8, 1}} {
		k, err := ExpansionSudden(a[0], a[1])
		requireFittingValue(t, k, err, k, 0)
		downstream, err := ChangeKBasis(k, a[0], a[1])
		b2 := (a[0] / a[1]) * (a[0] / a[1])
		want := (1/b2 - 1) * (1/b2 - 1)
		requireFittingValue(t, downstream, err, want, 32)
	}
}

func expansionInputs[T Float](t *testing.T) {
	for _, tc := range []struct {
		d1, d2 T
		name   string
	}{
		{2, 1, "d1"},
		{1, T(math.NaN()), "d2"},
		{0, 0, "d1"},
		{-1, 1, "d1"},
		{T(math.Inf(1)), 1, "d1"},
		{1, 0, "d2"},
		{1, -1, "d2"},
		{1, T(math.Inf(1)), "d2"},
		{T(math.NaN()), 0, "d1"},
	} {
		_, err := ExpansionSudden(tc.d1, tc.d2)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != tc.name {
			t.Errorf("%v: %v", tc, err)
		}
	}
}

func TestExpansionSuddenInputChecks(t *testing.T) {
	expansionInputs[float64](t)
	expansionInputs[float32](t)
}
