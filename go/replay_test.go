package fluidfittings

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-fluid-fittings-rust/go/internal/fixture"
)

type replaySink interface {
	Helper()
	Fatalf(string, ...any)
	Errorf(string, ...any)
}
type replayReport struct {
	rows, errorRows, xRows int
	worst                  float64
}
type fixtureRow struct {
	function    string
	args        []float64
	want        string
	o, scale, k float64
	x           *float64
	mono, group string
}

func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func rows[T Float](t replaySink) []fixtureRow {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + fileOf[T]())
	if err != nil {
		t.Fatalf("fixture: %v", err)
	}
	if strings.Join(table.Columns, "\t") != "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup" {
		t.Fatalf("fixture column line: %v", table.Columns)
	}
	num := func(s string) float64 {
		v, ok, e := fixture.Float(s)
		if e != nil || !ok {
			t.Fatalf("bad number %q: %v", s, e)
		}
		return v
	}
	result := make([]fixtureRow, 0, len(table.Rows))
	for _, f := range table.Rows {
		r := fixtureRow{function: f[0], want: f[8], mono: f[13], group: f[14], args: make([]float64, 0, 7)}
		for _, s := range f[1:8] {
			if s != "-" {
				r.args = append(r.args, num(s))
			}
		}
		if r.want == "-" {
			r.o, r.scale, r.k = num(f[9]), num(f[10]), num(f[11])
		}
		if f[12] != "-" {
			x := num(f[12])
			r.x = &x
		}
		result = append(result, r)
	}
	return result
}

// taps preserves the bitwise fixture codes, including rejection of negative zero.
func taps(code float64) string {
	switch math.Float64bits(code) {
	case math.Float64bits(0):
		return "corner"
	case math.Float64bits(1):
		return "flange"
	case math.Float64bits(2):
		return "d_and_half_d"
	default:
		panic(fmt.Sprintf("no taps code %v", code))
	}
}

// meter identifies the fixture meter without requiring the later public meter API.
func meter(code float64) string {
	switch math.Float64bits(code) {
	case math.Float64bits(3):
		return "isa1932_nozzle"
	case math.Float64bits(4):
		return "long_radius_nozzle"
	case math.Float64bits(5):
		return "venturi_nozzle"
	default:
		return "orifice:" + taps(code)
	}
}

func errorMatches(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(err, &invalid) && invalid.Name == name
	}
	return errors.Is(err, ErrNoValue)
}

// replay applies O: |y-o| <= k*eps*scale; X adds |x-o| to that bound.
// P permits a reverse step of at most twice the larger adjacent bound.
// Zero scale requires exact equality. NaN fails every bound comparison.
// Numeric arguments omit absent fields and preserve signature order; codes use meter/taps.
func replay[T Float](t replaySink, function string, f func([]T) (T, error)) replayReport {
	t.Helper()
	report := replayReport{}
	failures := make([]string, 0)
	last := make(map[string][2]float64)
	if meter(5) != "venturi_nozzle" || meter(1) != "orifice:"+taps(1) {
		t.Fatalf("fixture code table")
	}
	for _, r := range rows[T](t) {
		if r.function != function {
			continue
		}
		report.rows++
		at := fmt.Sprintf("%s %s%v", fileOf[T](), function, r.args)
		a := make([]T, len(r.args))
		for i, v := range r.args {
			a[i] = fromF64[T](v)
		}
		got, err := f(a)
		if r.want != "-" {
			report.errorRows++
			if !errorMatches(r.want, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, r.want, err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected %e, got %v", at, r.o, err))
			continue
		}
		failures = append(failures, checkRoutes(r, float64(got), float64(epsilon[T]()), at, last, &report)...)
	}
	if report.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) != 0 {
		t.Errorf("failed rows: %s %s:\n%s", fileOf[T](), function, strings.Join(failures, "\n"))
	}
	return report
}

func replay3[T Float](t replaySink, name string, f func(T, T, T) (T, error)) replayReport {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1], a[2]) })
}

func replay0[T Float](t replaySink, name string, f func() (T, error)) replayReport {
	return replay(t, name, func(a []T) (T, error) { return f() })
}

func replay1[T Float](t replaySink, name string, f func(T) (T, error)) replayReport {
	return replay(t, name, func(a []T) (T, error) { return f(a[0]) })
}

func replay2[T Float](t replaySink, name string, f func(T, T) (T, error)) replayReport {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1]) })
}

func replay4[T Float](t replaySink, name string, f func(T, T, T, T) (T, error)) replayReport {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1], a[2], a[3]) })
}

func replay5[T Float](t replaySink, name string, f func(T, T, T, T, T) (T, error)) replayReport {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1], a[2], a[3], a[4]) })
}

func replay6[T Float](t replaySink, name string, f func(T, T, T, T, T, T) (T, error)) replayReport {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1], a[2], a[3], a[4], a[5]) })
}

func replay7[T Float](t replaySink, name string, f func(T, T, T, T, T, T, T) (T, error)) replayReport {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1], a[2], a[3], a[4], a[5], a[6]) })
}

func checkRoutes(r fixtureRow, y, eps float64, at string, last map[string][2]float64, report *replayReport) []string {
	failures := make([]string, 0)
	unit := eps * r.scale
	bound := r.k * unit
	if unit > 0 {
		report.worst = math.Max(report.worst, math.Abs(y-r.o)/unit)
	}
	if !(math.Abs(y-r.o) <= bound) {
		failures = append(failures, fmt.Sprintf("%s: route O: got %e, oracle %e, bound %e", at, y, r.o, bound))
	}
	if r.x != nil {
		report.xRows++
		if !(math.Abs(y-*r.x) <= bound+math.Abs(*r.x-r.o)) {
			failures = append(failures, fmt.Sprintf("%s: route X: got %e, fluids %e", at, y, *r.x))
		}
	}
	if r.mono != "-" {
		if prev, ok := last[r.group]; ok {
			step := y - prev[0]
			if r.mono != "up" {
				step = prev[0] - y
			}
			if !(-step <= 2*math.Max(bound, prev[1])) {
				failures = append(failures, fmt.Sprintf("%s: route P: not %s: %e then %e", at, r.mono, prev[0], y))
			}
		}
		last[r.group] = [2]float64{y, bound}
	}
	return failures
}
