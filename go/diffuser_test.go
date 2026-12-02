package fluidfittings

import (
	"math"
	"os"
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
	data, err := os.ReadFile("../tests/data/" + name + suffix)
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
