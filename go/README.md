# fluidfittings

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-fittings.svg)](https://pkg.go.dev/ricemath.com/fluid-fittings)

This package calculates pipe fitting loss coefficients, ISO 5167 flow meter equations and valve flow conversions.
It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/fluid-fittings@latest
```

Use Go 1.24 or later. The package is pure Go. It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	fluidfittings "ricemath.com/fluid-fittings"
)

func main() {
	k, err := fluidfittings.ChangeKBasis(0.0, 0.025, 0.05)
	if err != nil {
		panic(err)
	}
	fmt.Printf("ChangeKBasis(0, 0.025, 0.05) = %.10g\n", k)
}
```

```text
ChangeKBasis(0, 0.025, 0.05) = 0
```

## Functions

| Name | What it does |
| --- | --- |
| `ChangeKBasis` | Change the velocity basis of a K value. |
| `PressureDrop`, `KFromPressureDrop` | Convert between K and pressure drop. |
| `BendRounded`, `BendMiter` | K of a bend. |
| `ContractionSudden`, `ContractionRounded`, `ContractionConical`, `ContractionBeveled` | K of a contraction. |
| `DiffuserConical`, `DiffuserCurved`, `DiffuserPipeReducer` | K of a diffuser. |
| `EntranceSharp`, `EntranceRounded`, `EntranceAngled`, `EntranceBeveled`, `EntranceBeveledOrifice`, `EntranceDistance` | K of a pipe entrance. |
| `ExitNormal` | K of a pipe exit. |
| `ExpansionSudden` | K of a sudden expansion. |
| `MassFlow`, `DifferentialPressure` | Flow meter equations. |
| `Isa1932NozzleCoefficient`, `LongRadiusNozzleCoefficient`, `VenturiNozzleCoefficient`, `NozzleExpansibility` | Nozzle discharge coefficient and expansibility. |
| `OrificeCoefficient`, `OrificeExpansibility`, `OrificePressureLoss`, `OrificeLossCoefficient`, `OrificeQuarterCircleCoefficient`, `OrificeCoefficientFromLoss` | Orifice equations. |
| `CvToKv`, `KvToCv`, `KToKv`, `KvToK`, `KToCv`, `CvToK` | Valve conversions. |
| `Float`, `Meter`, `MeterKind`, `Taps` | Types. `NewOrificeMeter` and the other `New...Meter` functions build a `Meter`. |

## Errors

A calculation function returns `(value, error)`. `EntranceSharp` and `ExitNormal` return a value only.
On failure the value is zero.
Use `errors.Is` with `ErrInvalidInput`, `ErrNoValue` or `ErrNoConvergence`.
Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the fields.
The message text is the same as the Rust `Display` text.

## Accuracy

The Go code takes the arithmetic steps of the Rust code.
A Go result can differ from the Rust result in the last bits.
The tests hold every fixture result within the tolerance of its fixture row.
These are computation bounds against reference formulas, not measurement accuracy claims.

## Versions

A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate.
Version v0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/fluid-fittings
- https://github.com/ricemath/ricemath-fluid-fittings/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
