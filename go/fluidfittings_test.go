package fluidfittings

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"ricemath.com/fluid-fittings/internal/fixture"
)

func TestVersion(t *testing.T) {
	data := repoFile(t, "Cargo.toml")
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "version = ") {
			if strings.TrimPrefix(line, "version = ") != fmt.Sprintf("%q", Version) {
				t.Fatal("version differs from Cargo.toml")
			}
			return
		}
	}
	t.Fatal("Cargo.toml has no version")
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "diameter", Reason: "must be positive"}
	noValue := &NoValueError{Reason: "overflow"}
	noConvergence := &NoConvergenceError{Reason: "iteration limit"}
	var gotInvalid *InvalidInputError
	var gotValue *NoValueError
	var gotConvergence *NoConvergenceError
	cases := []struct {
		err, sentinel error
		text          string
		target        any
	}{
		{invalid, ErrInvalidInput, "invalid input diameter: must be positive", &gotInvalid},
		{noValue, ErrNoValue, "no value: overflow", &gotValue},
		{noConvergence, ErrNoConvergence, "no convergence: iteration limit", &gotConvergence},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			wrapped := fmt.Errorf("wrapped: %w", tc.err)
			if tc.err.Error() != tc.text || !errors.As(wrapped, tc.target) {
				t.Fatal("text or errors.As mismatch")
			}
			for _, sentinel := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence, errors.New("other"), nil} {
				if errors.Is(wrapped, sentinel) != errors.Is(sentinel, tc.sentinel) {
					t.Fatalf("errors.Is mismatch: %v", sentinel)
				}
			}
		})
	}
	if gotInvalid != invalid || gotValue != noValue || gotConvergence != noConvergence {
		t.Fatal("errors.As did not preserve fields")
	}
}

func TestFixtureTables(t *testing.T) {
	manifest, err := os.ReadFile("testdata/fixtures/MANIFEST")
	if err != nil {
		t.Fatal(err)
	}
	counts := map[string]int{}
	for _, line := range strings.Split(string(manifest), "\n") {
		var sum, file string
		var n int
		if _, err := fmt.Sscan(line, &sum, &n, &file); err == nil {
			counts[filepath.Base(file)] = n
		}
	}
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		count, ok := counts[name]
		if !ok {
			t.Fatalf("MANIFEST has no %s", name)
		}
		t.Run(name, func(t *testing.T) {
			path := "testdata/fixtures/" + name
			table, err := fixture.Read(path)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != count {
				t.Fatalf("rows: got %d, want %d", len(table.Rows), count)
			}
			data, err := os.ReadFile(filepath.Clean(path))
			if err != nil {
				t.Fatal(err)
			}
			for _, line := range strings.Split(string(data), "\n") {
				if strings.HasPrefix(line, "#") {
					continue
				}
				if !reflect.DeepEqual(table.Columns, strings.Split(line, "\t")) {
					t.Fatal("header mismatch")
				}
				break
			}
			for i, name := range table.Columns {
				if table.Col(name) != i {
					t.Fatal("column index mismatch")
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"", "a\tb\n1\n", "a\tb\n1\t2\t3\n", "a\tb\n\n", "# comment\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("accepted missing file")
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n1\t\n# ignored\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 || table.Rows[0][1] != "" {
		t.Fatalf("empty field: %v, %v", table, err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field    string
		want     float64
		ok, fail bool
	}{
		{"-", 0, false, false},
		{"nan", math.NaN(), true, false},
		{"inf", math.Inf(1), true, false},
		{"-inf", math.Inf(-1), true, false},
		{"1.25", 1.25, true, false},
		{"bad", 0, false, true},
	} {
		value, ok, err := fixture.Float(tc.field)
		if (err != nil) != tc.fail || ok != tc.ok {
			t.Fatalf("%q: ok=%v, err=%v", tc.field, ok, err)
		}
		if ok && value != tc.want && !(math.IsNaN(value) && math.IsNaN(tc.want)) {
			t.Fatalf("%q: value=%v, want=%v", tc.field, value, tc.want)
		}
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1.25;-2;inf", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2, math.Inf(1)}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted invalid list %q", field)
		}
	}
}
