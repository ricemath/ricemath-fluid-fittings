package fluidfittings

import (
	"math"
	"testing"
)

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

func entranceProperties[T Float](t *testing.T) {
	if EntranceSharp[T]() != T(0.57) || ExitNormal[T]() != T(1) {
		t.Fatal("constants_are_exact")
	}
	k, err := EntranceAngled(T(90))
	requirePortValue(t, k, err, T(0.57), 4)
	for _, d := range []T{0.05, 1} {
		rounded, err := EntranceRounded(d, T(0))
		if err != nil || abs(rounded-T(0.5700)) > T(1e-5) {
			t.Fatalf("zero radius: %g %v", rounded, err)
		}
		for _, angle := range []T{0, 10, 45, 80, 90} {
			bevel, err := EntranceBeveled(d, T(0), angle)
			if err != nil || abs(bevel-T(0.5700)) > T(1e-5) {
				t.Fatalf("zero bevel: %g %v", bevel, err)
			}
		}
	}
}

func entranceRoundedDistanceProperties[T Float](t *testing.T) {
	prev := T(1)
	for _, r := range []T{0, 0.02, 0.05, 0.1, 0.2, 0.5, 1} {
		k, err := EntranceRounded(T(1), r)
		if err != nil || (!isFinite(k) || k >= prev) {
			t.Fatalf("rounded trend: %g %v", k, err)
		}
		prev = k
	}
	for _, r := range []T{1.5, 3} {
		k, err := EntranceRounded(T(1), r)
		requirePortValue(t, k, err, T(0.03), 0)
	}
	for _, gap := range []T{0.06, 0.5, 2} {
		k, err := EntranceDistance(T(1), gap)
		requirePortValue(t, k, err, T(0.57), 0)
	}
	k, err := EntranceDistance(T(1), T(0))
	requirePortValue(t, k, err, T(1.12), 0)
	k, err = EntranceDistance(T(1), T(0.05))
	requirePortValue(t, k, err, T(0.57), 16)
	k, err = EntranceDistance(T(1), T(0.04))
	if err != nil || !(k > T(0.57)) {
		t.Fatalf("gap below threshold: %g %v", k, err)
	}
	for _, fn := range []func(T, T) (T, error){EntranceRounded[T], EntranceDistance[T], func(d, l T) (T, error) { return EntranceBeveled(d, l, T(30)) }} {
		k, err := fn(T(1), T(0.25))
		requirePortValue(t, k, err, k, 0)
		scaled, err := fn(T(4), T(1))
		requirePortValue(t, scaled, err, k, 0)
	}
	negativeZero := T(math.Copysign(0, -1))
	for _, fn := range []func(T, T) (T, error){EntranceRounded[T], EntranceDistance[T], func(d, l T) (T, error) { return EntranceBeveled(d, l, T(45)) }} {
		k, err := fn(T(1), negativeZero)
		if err != nil || !isFinite(k) {
			t.Fatalf("negative zero: %g %v", k, err)
		}
	}
}

func orificeProperties[T Float](t *testing.T) {
	for _, b := range []T{0.5, 1} {
		expected := T(0.0696*1.622*1.622) + T((T(1.622)-b*b)*(T(1.622)-b*b))
		for _, angle := range []T{0, 15, 30, 45, 60, 90} {
			for _, length := range []T{0, 0.02, 0.06, 0.2, 0.6} {
				k, err := EntranceBeveledOrifice(T(1), b, length*b, angle)
				requirePortValue(t, k, err, k, 0)
				if angle == 0 || angle == 90 || length == 0 {
					requirePortValue(t, k, err, expected, 8)
				}
				scaled, err := EntranceBeveledOrifice(T(2), b*2, length*b*2, angle)
				requirePortValue(t, scaled, err, k, 4)
			}
		}
	}
	k, err := EntranceBeveledOrifice(T(1), T(1), T(0.2), T(0))
	if err != nil || abs(k-EntranceSharp[T]()) > T(1e-3)*EntranceSharp[T]() {
		t.Fatalf("sharp orifice: %g %v", k, err)
	}
}

func TestEntranceRoundedEntranceAngledEntranceBeveledEntranceDistanceProperties(t *testing.T) {
	entranceProperties[float64](t)
	entranceProperties[float32](t)
	entranceRoundedDistanceProperties[float64](t)
	entranceRoundedDistanceProperties[float32](t)
	orificeProperties[float64](t)
	orificeProperties[float32](t)
}

func entranceInvalid[T Float](t *testing.T) {
	for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -1} {
		for _, tc := range []struct {
			fn   func(T, T) (T, error)
			name string
		}{{EntranceRounded[T], "rc"}, {EntranceDistance[T], "t"}} {
			_, err := tc.fn(bad, bad)
			requirePortError(t, err, "d")
			_, err = tc.fn(T(1), bad)
			requirePortError(t, err, tc.name)
		}
		_, err := EntranceAngled(bad)
		requirePortError(t, err, "angle")
		for i, name := range []string{"d", "l", "angle"} {
			a := [3]T{1, 0.1, 45}
			for j := i; j < len(a); j++ {
				a[j] = bad
			}
			_, err := EntranceBeveled(a[0], a[1], a[2])
			requirePortError(t, err, name)
		}
		for i, name := range []string{"d", "d_o", "l", "angle"} {
			a := [4]T{1, 0.5, 0.1, 45}
			a[i] = bad
			_, err := EntranceBeveledOrifice(a[0], a[1], a[2], a[3])
			requirePortError(t, err, name)
		}
	}
}

func entranceEndpoints[T Float](t *testing.T) {
	for _, angle := range []T{0, 91} {
		_, err := EntranceAngled(angle)
		requirePortError(t, err, "angle")
	}
	for _, a := range [][3]T{{0, 0, 95}, {1, 0.1, 95}} {
		_, err := EntranceBeveled(a[0], a[1], a[2])
		name := "angle"
		if a[0] == 0 {
			name = "d"
		}
		requirePortError(t, err, name)
	}
	for _, fn := range []func(T, T) (T, error){EntranceRounded[T], EntranceDistance[T]} {
		_, err := fn(T(0), T(0.1))
		requirePortError(t, err, "d")
	}
	for _, tc := range []struct {
		a    [4]T
		name string
	}{
		{[4]T{0, 0, -1, -1}, "d_o"},
		{[4]T{0, 0.5, -1, -1}, "d"},
		{[4]T{1, 2, -1, -1}, "d_o"},
		{[4]T{1, 0.5, -1, -1}, "l"},
		{[4]T{1, 0.5, 0, 91}, "angle"},
	} {
		a := tc.a
		_, err := EntranceBeveledOrifice(a[0], a[1], a[2], a[3])
		requirePortError(t, err, tc.name)
	}
	tiny, largest := T(0x1p-126), T(math.MaxFloat32)
	if !is32[T]() {
		tiny, largest = fromF64[T](0x1p-1022), fromF64[T](math.MaxFloat64)
	}
	k, err := EntranceAngled(tiny)
	if err != nil || !isFinite(k) {
		t.Fatalf("small positive angle: %g %v", k, err)
	}
	_, err = EntranceBeveledOrifice(T(1), T(1e-30), largest, T(45))
	if !errorMatches("NoValue", err) {
		t.Fatalf("orifice overflow: %v", err)
	}
	negativeZero := T(math.Copysign(0, -1))
	k, err = EntranceBeveledOrifice(T(1), T(0.5), negativeZero, negativeZero)
	if err != nil || !isFinite(k) {
		t.Fatalf("orifice negative zero: %g %v", k, err)
	}
}

func TestEntranceRoundedEntranceAngledEntranceBeveledOrificeEntranceDistanceInvalidAndOverflow(t *testing.T) {
	entranceInvalid[float64](t)
	entranceInvalid[float32](t)
	entranceEndpoints[float64](t)
	entranceEndpoints[float32](t)
}
