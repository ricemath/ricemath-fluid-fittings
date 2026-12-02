package fluidfittings

import "testing"

func entranceReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name   string
		fn     any
		counts [3]int
	}{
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
	extraReplay[T](t, "entrance_orifice", 4, 66, 6, map[string]any{"entrance_beveled_orifice": EntranceBeveledOrifice[T]})
}

func TestEntranceRoundedEntranceAngledEntranceBeveledEntranceDistanceReplay(t *testing.T) {
	entranceReplay[float64](t)
	entranceReplay[float32](t)
}
