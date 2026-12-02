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

	"github.com/ricemath/ricemath-fluid-fittings-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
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
	for name, count := range map[string]int{"values.tsv": 2905, "values_f32.tsv": 2857} {
		t.Run(name, func(t *testing.T) {
			path := "../tests/fixtures/" + name
			table, err := fixture.Read(path)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != count {
				t.Fatalf("rows: got %d, want %d", len(table.Rows), count)
			}
			data, err := os.ReadFile(path) //nolint:gosec // Paths are the two repository fixture tables above.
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
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n"} {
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
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		value, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if err != nil || ok {
				t.Fatal("missing value")
			}
		case "nan":
			if err != nil || !ok || !math.IsNaN(value) {
				t.Fatal("nan")
			}
		case "inf":
			if err != nil || !ok || !math.IsInf(value, 1) {
				t.Fatal("inf")
			}
		case "-inf":
			if err != nil || !ok || !math.IsInf(value, -1) {
				t.Fatal("-inf")
			}
		case "1.25":
			if err != nil || !ok || value != 1.25 {
				t.Fatal("finite value")
			}
		default:
			if err == nil {
				t.Fatal("accepted invalid number")
			}
		}
	}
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
