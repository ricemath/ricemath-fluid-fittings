package fluidfittings

import (
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-fittings-rust/go/internal/fixture"
)

func diffuserReplay[T Float](t *testing.T) {
	want := 219
	if is32[T]() {
		want = 197
	}
	r := replay[T](t, "diffuser_conical", DiffuserConical[T])
	t.Logf("%s diffuser_conical: %+v", fileOf[T](), r)
	if r.rows != want || r.errorRows != 21 || r.xRows != want-21 {
		t.Fatalf("counts: %+v", r)
	}
	extraReplay[T](t, "diffuser_more", 5, 44, 8, map[string]any{"diffuser_curved": DiffuserCurved[T], "diffuser_pipe_reducer": DiffuserPipeReducer[T]})
}

// Supplemental tables have a commented header, unlike values.tsv.
func extraReplay[T Float](t *testing.T, name string, nargs, count, errors int, functions map[string]any) {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	data, err := os.ReadFile(filepath.Clean("../tests/data/" + name + suffix))
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != nargs+5 {
			t.Fatalf("bad row width: %s", line)
		}
		args := make([]T, nargs)
		for i := range args {
			args[i] = T(extraNumber(t, f[i+1]))
		}
		fn, ok := functions[f[0]]
		if !ok {
			t.Fatalf("unknown function %s", f[0])
		}
		got, callErr := replayCall[T](fn, args)
		report.rows++
		if f[nargs+1] != "-" {
			report.errorRows++
			if !errorMatches("InvalidInput:"+f[nargs+1], callErr) {
				t.Errorf("%s: %v", line, callErr)
			}
			continue
		}
		o, k := extraNumber(t, f[nargs+2]), extraNumber(t, f[nargs+3])
		if callErr != nil || !(math.Abs(float64(got)-o) <= k*float64(epsilon[T]())*math.Abs(o)) {
			t.Errorf("%s: %g, %v", line, got, callErr)
		}
		if f[nargs+4] != "-" {
			report.xRows++
			x := extraNumber(t, f[nargs+4])
			if !(math.Abs(x-o) <= 1e-9*math.Abs(o)) {
				t.Errorf("route X: %s", line)
			}
		}
	}
	t.Logf("%s%s: %+v", name, suffix, report)
	if report.rows != count || report.errorRows != errors {
		t.Fatalf("counts: %+v", report)
	}
}

func extraNumber(t *testing.T, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("number %q: %v", s, err)
	}
	return v
}

func TestDiffuserConicalDiffuserCurvedDiffuserPipeReducerReplay(t *testing.T) {
	diffuserReplay[float64](t)
	diffuserReplay[float32](t)
}

func diffuserProperties[T Float](t *testing.T) {
	for _, angle := range []T{5, 30, 90} {
		for _, fd := range []T{0, 0.02} {
			k, err := DiffuserConical(T(0.4), T(0.4), angle, fd)
			if err != nil || math.Float64bits(float64(k)) != 0 {
				t.Fatalf("equal diameters: %g %v", k, err)
			}
		}
	}
	for _, b := range []T{0.5, 0.7, 0.9} {
		for _, fd := range []T{0, 0.02} {
			k, err := DiffuserConical(b, T(1), T(180), fd)
			sudden := (T(1) - b*b) * (T(1) - b*b)
			want := T(1.005) * sudden
			requirePortValue(t, k, err, want, 16)
		}
	}
	prev := T(math.MaxFloat32)
	for _, b := range []T{0.2, 0.4, 0.6, 0.8, 0.95} {
		k, err := DiffuserConical(b, T(1), T(10), T(0))
		if err != nil || (!isFinite(k) || k >= prev) {
			t.Fatalf("falls_with_ratio: %g %v", k, err)
		}
		prev = k
	}
	for _, b := range []T{0.3, 0.6, 0.9, 1 - 0x1p-20} {
		for _, length := range []T{0, 0.25, 0.5, 1, 1.5, 2} {
			l := length * b
			zero, err := DiffuserCurved(T(1), T(1), l)
			if err != nil || zero != 0 {
				t.Fatalf("curved equal: %g %v", zero, err)
			}
			k, err := DiffuserCurved(b, T(1), l)
			requirePortValue(t, k, err, k, 0)
			scaled, err := DiffuserCurved(b*2, T(2), l*2)
			requirePortValue(t, scaled, err, k, 4)
		}
		zero, err := DiffuserPipeReducer(b, T(1), T(1), T(0), T(0))
		requirePortValue(t, zero, err, T(0), 0)
		low, e1 := DiffuserPipeReducer(b, T(1), T(1), T(0.01), T(0))
		high, e2 := DiffuserPipeReducer(b, T(1), T(1), T(0.02), T(0))
		if e1 != nil || e2 != nil || (!isFinite(high) || !isFinite(low) || high <= low) {
			t.Fatalf("friction trend: %g %g %v %v", low, high, e1, e2)
		}
	}
}

func requirePortValue[T Float](t *testing.T, got T, err error, want T, k float64) {
	t.Helper()
	if err != nil || !(math.Abs(float64(got-want)) <= k*float64(epsilon[T]())*math.Abs(float64(want))) {
		t.Fatalf("got %g %v; want %g (%g eps)", got, err, want, k)
	}
}

// requirePortError proves the public errors.As contract as well as the input name.
func requirePortError(t *testing.T, err error, name string) {
	t.Helper()
	if !errorMatches("InvalidInput:"+name, err) {
		t.Fatalf("want InvalidInput %s, got %v", name, err)
	}
}

func diffuserInvalid[T Float](t *testing.T) {
	for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -1} {
		for i, name := range []string{"d1", "d2", "l", "fd1", "fd2"} {
			a := [5]T{0.5, 1, 1, 0, 0}
			for j := i; j < len(a); j++ {
				a[j] = bad
			}
			_, err := DiffuserPipeReducer(a[0], a[1], a[2], a[3], a[4])
			requirePortError(t, err, name)
			if i < 3 {
				_, err = DiffuserCurved(a[0], a[1], a[2])
				requirePortError(t, err, name)
			}
		}
		for i, name := range []string{"d1", "d2", "angle", "fd"} {
			a := [4]T{0.5, 1, 30, 0}
			for j := i; j < len(a); j++ {
				a[j] = bad
			}
			_, err := DiffuserConical(a[0], a[1], a[2], a[3])
			requirePortError(t, err, name)
		}
	}
	for _, a := range [][4]T{{2, 1, 30, 0}, {0.5, 1, 0, 0}, {0.5, 1, 181, 0}, {0.5, 1, 30, -0.01}} {
		_, err := DiffuserConical(a[0], a[1], a[2], a[3])
		if err == nil {
			t.Fatalf("accepted %v", a)
		}
	}
	_, err := DiffuserPipeReducer(T(1), T(1), T(-1), T(-1), T(-1))
	requirePortError(t, err, "d1")
	_, err = DiffuserPipeReducer(T(0.5), T(1), T(0), T(0), T(0))
	requirePortError(t, err, "l")
	largest := T(math.MaxFloat32)
	if !is32[T]() {
		largest = fromF64[T](math.MaxFloat64)
	}
	_, err = DiffuserCurved(T(0.5), T(1), largest)
	if !errorMatches("NoValue", err) {
		t.Fatalf("curved overflow: %v", err)
	}
}

func TestDiffuserConicalDiffuserCurvedDiffuserPipeReducerProperties(t *testing.T) {
	diffuserProperties[float64](t)
	diffuserProperties[float32](t)
	diffuserInvalid[float64](t)
	diffuserInvalid[float32](t)
}
