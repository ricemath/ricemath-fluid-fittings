// Package fluidfittings provides pipe fitting loss coefficients and ISO 5167 flow
// meter equations. It ports the Rust crate ricemath-fluid-fittings in this repository.
// Units are SI: diameters in meters, pressure in pascals, density in kg/m³,
// velocity in m/s and mass flow in kg/s. Angles are in degrees. K is dimensionless;
// Kv uses m³/h of water at 1 bar, and Cv uses US gal/min at 1 psi.
package fluidfittings

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.0"

// Float accepts float32, float64 and types with either underlying type.
type Float interface{ ~float32 | ~float64 }
