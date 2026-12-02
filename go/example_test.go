package fluidfittings_test

import (
	"errors"
	"fmt"
	"math"

	fluidfittings "github.com/ricemath/ricemath-fluid-fittings-rust/go"
)

func ExampleChangeKBasis() {
	// docs:start
	k, err := fluidfittings.ChangeKBasis(0.0, 0.025, 0.05)
	if err != nil {
		panic(err)
	}
	fmt.Printf("ChangeKBasis(0, 0.025, 0.05) = %.10g\n", k)
	// docs:end

	// Output:
	// ChangeKBasis(0, 0.025, 0.05) = 0
}

func ExampleBendRounded() {
	k, err := fluidfittings.BendRounded(1.0, 0.5, 1.0, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("BendRounded(1, 0.5, 1, 0) = %.10g\n", k)
	// Output:
	// BendRounded(1, 0.5, 1, 0) = 0.0008726535498
}

func ExampleDiffuserConical() {
	k, err := fluidfittings.DiffuserConical(0.1, 1.0, 1.0, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("DiffuserConical(0.1, 1, 1, 0) = %.10g\n", k)
	// Output:
	// DiffuserConical(0.1, 1, 1, 0) = 0.002026985657
}

func ExampleExpansionSudden() {
	k, err := fluidfittings.ExpansionSudden(1e-6, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("ExpansionSudden(1e-6, 1) = %.10g\n", k)
	// Output:
	// ExpansionSudden(1e-6, 1) = 1
}

func Example_errors() {
	// docs:start
	_, err := fluidfittings.CvToKv(math.NaN())
	fmt.Printf("errors.Is(err, ErrInvalidInput) = %t\n", errors.Is(err, fluidfittings.ErrInvalidInput))
	var invalid *fluidfittings.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field=%s reason=%s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%v\n", err)
	// docs:end

	// Output:
	// errors.Is(err, ErrInvalidInput) = true
	// field=cv reason=must be finite and greater than 0
	// invalid input cv: must be finite and greater than 0
}
