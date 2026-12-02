package fluidfittings

import (
	"math"
	"testing"
)

func entranceDiffuserReplay[T Float](t *testing.T) {
	conical := [3]int{219, 21, 198}
	if is32[T]() {
		conical = [3]int{197, 21, 176}
	}
	for _, tc := range []struct {
		name   string
		fn     any
		counts [3]int
	}{
		{"diffuser_conical", DiffuserConical[T], conical},
		{"entrance_sharp", EntranceSharp[T], [3]int{1, 0, 1}},
		{"entrance_rounded", EntranceRounded[T], [3]int{35, 9, 26}},
		{"entrance_angled", EntranceAngled[T], [3]int{14, 6, 8}},
		{"entrance_beveled", EntranceBeveled[T], [3]int{127, 15, 112}},
		{"entrance_distance", EntranceDistance[T], [3]int{29, 9, 20}},
		{"exit_normal", ExitNormal[T], [3]int{1, 0, 1}},
	} {
		r := replay[T](t, tc.name, tc.fn)
		t.Logf("%s %s: %+v", fileOf[T](), tc.name, r)
		if [3]int{r.rows, r.errorRows, r.xRows} != tc.counts {
			t.Errorf("%s counts: %+v", tc.name, r)
		}
	}
	extraReplay[T](t, "diffuser_more", 5, 44, 8, map[string]any{"diffuser_curved": DiffuserCurved[T], "diffuser_pipe_reducer": DiffuserPipeReducer[T]})
	extraReplay[T](t, "entrance_orifice", 4, 66, 6, map[string]any{"entrance_beveled_orifice": EntranceBeveledOrifice[T]})
}

func TestDiffuserConicalDiffuserCurvedDiffuserPipeReducerEntranceRoundedEntranceAngledEntranceBeveledEntranceDistanceReplay(t *testing.T) {
	entranceDiffuserReplay[float64](t)
	entranceDiffuserReplay[float32](t)
}

// Exercise every invalid position, including first-error precedence, in both types.
func entranceDiffuserInvalid[T Float](t *testing.T) {
	for _, tc := range []struct {
		fn    any
		args  []T
		names []string
	}{
		{DiffuserConical[T], []T{0.5, 1, 30, 0}, []string{"d1", "d2", "angle", "fd"}},
		{DiffuserCurved[T], []T{0.5, 1, 1}, []string{"d1", "d2", "l"}},
		{DiffuserPipeReducer[T], []T{0.5, 1, 1, 0, 0}, []string{"d1", "d2", "l", "fd1", "fd2"}},
		{EntranceRounded[T], []T{1, 0.1}, []string{"d", "rc"}},
		{EntranceAngled[T], []T{45}, []string{"angle"}},
		{EntranceBeveled[T], []T{1, 0.1, 45}, []string{"d", "l", "angle"}},
		{EntranceBeveledOrifice[T], []T{0.5, 1, 0.1, 45}, []string{"d_o", "d", "l", "angle"}},
		{EntranceDistance[T], []T{1, 0.1}, []string{"d", "t"}},
	} {
		fn := tc.fn
		if tc.names[0] == "d_o" {
			fn = func(a []T) (T, error) { return EntranceBeveledOrifice(a[1], a[0], a[2], a[3]) }
		}
		for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -1} {
			for i, name := range tc.names {
				a := append([]T(nil), tc.args...)
				for j := i; j < len(a); j++ {
					a[j] = bad
				}
				_, err := replayCall[T](fn, a)
				if !errorMatches("InvalidInput:"+name, err) {
					t.Fatalf("%v: want %s, got %v", a, name, err)
				}
			}
		}
	}
	largest := fromF64[T](math.MaxFloat64)
	if is32[T]() {
		largest = T(math.MaxFloat32)
	}
	_, curved := DiffuserCurved(T(0.5), T(1), largest)
	_, orifice := EntranceBeveledOrifice(T(1), T(1e-30), largest, T(45))
	if !errorMatches("NoValue", curved) || !errorMatches("NoValue", orifice) {
		t.Fatalf("overflow errors: %v, %v", curved, orifice)
	}
}

func TestEntranceRoundedEntranceAngledEntranceBeveledOrificeEntranceDistanceDiffuserConicalInvalid(t *testing.T) {
	entranceDiffuserInvalid[float64](t)
	entranceDiffuserInvalid[float32](t)
}
