// Package fluidfittings calculates pipe fitting loss coefficients, ISO 5167 flow
// meter equations and valve flow conversions.
//
// It ports the Rust crate ricemath-fluid-fittings. The package is pure Go and
// uses the standard library only. It needs no cgo and no other module.
//
// # Units
//
// Units are SI: diameters in meters, pressure in pascals, density in kg/m³,
// velocity in m/s and mass flow in kg/s. Angles are in degrees. K is
// dimensionless. Kv uses m³/h of water at 1 bar. Cv uses US gal/min at 1 psi.
//
// # Types
//
// The functions are generic over the type set [Float], which holds float32,
// float64 and types with either underlying type. A meter is a [Meter] with a
// [MeterKind] and, for an orifice, a [Taps] value. Build one with
// [NewOrificeMeter], [NewIsa1932NozzleMeter], [NewLongRadiusNozzleMeter] or
// [NewVenturiNozzleMeter]. [Version] is the version of the Rust crate that
// this module ports.
//
// # Errors
//
// A calculation function returns a value and an error. On failure the value is
// zero. The error is one of [InvalidInputError], [NoValueError] or
// [NoConvergenceError]. Use errors.Is with [ErrInvalidInput], [ErrNoValue] or
// [ErrNoConvergence] to classify an error. Use errors.As to read its fields.
// Do not parse the message.
//
// # Examples
//
// The examples in example_test.go show the first calls. The guide docs/go.md
// of the repository lists every function.
package fluidfittings
