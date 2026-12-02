package fluidfittings

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func replayBasis[T Float](t *testing.T) {
	t.Helper()
	for i, f := range []func(T, T, T) (T, error){ChangeKBasis[T], PressureDrop[T], KFromPressureDrop[T]} {
		name := []string{"change_k_basis", "pressure_drop", "k_from_pressure_drop"}[i]
		r := replay3(t, name, f)
		t.Logf("%s %s: %+v", fileOf[T](), name, r)
		want := [][3]int{{62, 14, 48}, {36, 12, 24}, {32, 14, 0}}[i]
		if [3]int{r.rows, r.errorRows, r.xRows} != want {
			t.Errorf("%s: counts %+v, want %v", name, r, want)
		}
	}
}

func TestReplayF64(t *testing.T) { replayBasis[float64](t) }
func TestReplayF32(t *testing.T) { replayBasis[float32](t) }

func closeBasis(a, b, k float64) bool { return math.Abs(a-b) <= k*epsilon[float64]()*math.Abs(b) }

func TestChangeKBasisKeepsThePressureDrop(t *testing.T) {
	for _, a := range [][3]float64{{0.5, 0.1, 0.05}, {2, 0.025, 0.3}, {12, 1, 1.25}} {
		k1, d1, d2 := a[0], a[1], a[2]
		v2 := 2.5 * (d1 / d2) * (d1 / d2)
		k2, e1 := ChangeKBasis(k1, d1, d2)
		dp1, e2 := PressureDrop(k1, 998, 2.5)
		dp2, e3 := PressureDrop(k2, 998, v2)
		back, e4 := ChangeKBasis(k2, d2, d1)
		if errors.Join(e1, e2, e3, e4) != nil || !closeBasis(dp2, dp1, 16) || !closeBasis(back, k1, 16) {
			t.Errorf("basis invariance: %v", a)
		}
	}
}

func TestKFromPressureDropInverse(t *testing.T) {
	for _, a := range [][3]float64{{0.3, 1.2, 15}, {4, 998.2, -0.4}, {1e-3, 850, 3}} {
		dp, e1 := PressureDrop(a[0], a[1], a[2])
		k, e2 := KFromPressureDrop(dp, a[1], a[2])
		if errors.Join(e1, e2) != nil || !closeBasis(k, a[0], 8) {
			t.Errorf("inverse: %v", a)
		}
	}
	_, err := KFromPressureDrop(1.0, 1, 0)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "v" {
		t.Errorf("zero velocity: %v", err)
	}
	_, err = PressureDrop(float32(-1), 1, 1)
	if !errors.As(err, &invalid) || invalid.Name != "k" {
		t.Errorf("negative k: %v", err)
	}
}

type replayCapture struct {
	*testing.T
	messages []string
}

func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}

func TestReplayRejectsWrongValues(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + math.Ldexp(1, -40)} {
		c := &replayCapture{T: t}
		replay3(c, "change_k_basis", func(k, d1, d2 float64) (float64, error) { y, err := ChangeKBasis(k, d1, d2); return y * factor, err })
		if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
			t.Errorf("perturbation %g not rejected: %v", factor, c.messages)
		}
	}
	c := &replayCapture{T: t}
	replay3(c, "absent_function", ChangeKBasis[float64])
	if len(c.messages) != 1 || !strings.Contains(c.messages[0], "no rows") {
		t.Errorf("missing rows: %v", c.messages)
	}
}

func TestFloatHelpers(t *testing.T) {
	type named32 float32
	if !is32[named32]() || is32[float64]() || epsilon[named32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("float type or epsilon")
	}
	for _, f := range []func(float32) float32{abs[float32], sqrt[float32], exp[float32], exp_m1[float32], ln[float32], ln_1p[float32], sin[float32], cos[float32], tan[float32]} {
		if !isFinite(f(0.5)) {
			t.Error("float32 wrapper is not finite")
		}
	}
	for _, f := range []func(float64) float64{abs[float64], sqrt[float64], exp[float64], exp_m1[float64], ln[float64], ln_1p[float64], sin[float64], cos[float64], tan[float64]} {
		if !isFinite(f(0.5)) {
			t.Error("float64 wrapper is not finite")
		}
	}
	if sqrt(float32(4)) != 2 || powf(float32(2), 10) != 1024 || powf(2.0, 10) != 1024 || math.Signbit(abs(math.Copysign(0, -1))) {
		t.Error("exact operations")
	}
	if exp_m1(0x1p-60) != 0x1p-60 || ln_1p(0x1p-60) != 0x1p-60 {
		t.Error("small arguments")
	}
	if isFinite(math.NaN()) || isFinite(float32(math.Inf(1))) {
		t.Error("nonfinite flags")
	}
}
