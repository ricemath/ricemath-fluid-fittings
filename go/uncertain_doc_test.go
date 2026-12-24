package fluidfittings_test

import (
	"fmt"

	fluidfittings "ricemath.com/fluid-fittings"
)

// ExampleChangeKBasisU runs the plain call and the U call with the same inputs.
func ExampleChangeKBasisU() {
	plain, err := fluidfittings.ChangeKBasis(0.5, 0.025, 0.05)
	if err != nil {
		panic(err)
	}
	k1 := fluidfittings.Measured[float64]{Value: 0.5, StdDev: 0.05}
	d1 := fluidfittings.Measured[float64]{Value: 0.025, StdDev: 0.0005}
	d2 := fluidfittings.Exact(0.05)
	result, err := fluidfittings.ChangeKBasisU(k1, d1, d2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain = %.10g\n", plain)
	fmt.Printf("U = %.10g\n", result.Value)
	fmt.Printf("equal = %t\n", plain == result.Value)
	fmt.Printf("std_dev = %.4g\n", result.StdDev)
	// Output:
	// plain = 8
	// U = 8
	// equal = true
	// std_dev = 1.024
}
