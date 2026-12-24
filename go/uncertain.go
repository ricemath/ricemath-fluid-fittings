package fluidfittings

import (
	"fmt"
	"math"
)

// Measured is a number with a standard deviation in the unit of the value.
type Measured[T Float] struct {
	Value  T
	StdDev T
}

// NewMeasured returns a measured number. The value is not checked here: the
// function that receives it checks its range, as the plain call does.
// It returns a *StdDevError when stdDev is negative, infinite or NaN.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	m := Measured[T]{Value: value, StdDev: stdDev}
	if err := m.Validate(""); err != nil {
		return Measured[T]{}, err
	}
	return m, nil
}

// Exact returns a measured number with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Validate checks the standard deviation. The error names std_dev and, when
// input is not empty, the input.
func (m Measured[T]) Validate(input string) error {
	if isFinite(m.StdDev) && m.StdDev >= 0 {
		return nil
	}
	return &StdDevError{Input: input}
}

// WarningKind is the kind of a Warning.
type WarningKind int

// WarningNearLimit means the nominal value +/- 2 standard deviations leaves
// the range of the input, or a corner lies within 2 standard deviations.
const WarningNearLimit WarningKind = iota + 1

// Warning names an input and a kind.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "near_limit: <input>".
func (w Warning) String() string {
	if w.Kind == WarningNearLimit {
		return "near_limit: " + w.Input
	}
	return "unknown warning: " + w.Input
}

// Uncertain is a result with an uncertainty. An unavailable output has NaN
// in Value and StdDev and a non-nil Err; Gradient is then nil.
type Uncertain[T Float] struct {
	Value    T
	StdDev   T
	Gradient []T
	Warning  *Warning
	Err      error
}

// String formats the result as "v +/- u" with the warning, if any.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return fmt.Sprintf("NaN (%v)", u.Err)
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += fmt.Sprintf(" (warning: %s)", u.Warning)
	}
	return s
}

func unavailable[T Float](reason string) Uncertain[T] {
	nan := fromF64[T](math.NaN())
	return Uncertain[T]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: reason}}
}

// Outputs returns the outputs of a function with more than one output. When
// no output is available it returns the error of the first one.
func Outputs[T Float](outputs ...Uncertain[T]) ([]Uncertain[T], error) {
	for _, o := range outputs {
		if o.Err == nil {
			return outputs, nil
		}
	}
	if len(outputs) == 0 {
		return nil, &UnavailableError{Reason: "no output"}
	}
	return outputs, outputs[0].Err
}

// StdDevError reports a standard deviation that is negative, infinite or NaN.
type StdDevError struct{ Input string }

func (e *StdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrInvalidInput.
func (e *StdDevError) Is(target error) bool { return target == ErrInvalidInput }

// CorrelationError reports a correlation matrix that is not valid.
type CorrelationError struct{ Reason string }

func (e *CorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *CorrelationError) Is(target error) bool { return target == ErrInvalidInput }

// UnavailableError reports an output that has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *UnavailableError) Is(target error) bool { return target == ErrNoValue }
