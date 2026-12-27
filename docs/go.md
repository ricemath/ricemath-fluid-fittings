# Go library

The pure Go package `fluidfittings` ports every public calculation in the Rust crate.
It uses the standard library only.

## Status

| Part | Work | Status |
| --- | --- | --- |
| 1 | Package foundation, floating-point helpers, errors and fixture reader | Done |
| 2 | Basis and sudden expansion | Done |
| 3 | Entrances and exit | Done |
| 4 | Contractions | Done |
| 5 | Diffusers and bends | Done |
| 6 | Orifices and nozzles | Done |
| 7 | Meter flow and valve conversions | Done |
| 8 | Guide, checked examples and README link | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is
`ricemath.com/fluid-fittings`; the package name is `fluidfittings`.
There is no third-party module dependency, `require` directive or `go.sum` in the library.

Install the module from the module proxy:

```sh
go get ricemath.com/fluid-fittings@latest
```

See [go/README.md](../go/README.md) for a short guide.

Import it with:

```go
import "ricemath.com/fluid-fittings"
```

## API

The 38 calculation functions have the same argument order as Rust. They return `(T, error)`,
except `EntranceSharp` and `ExitNormal`, which return `T` without an error.
Generic functions accept `float32`, `float64` and named types with either underlying type
through the type set `Float` (`~float32 | ~float64`). Choose the type explicitly for functions
without numeric arguments, for example `fluidfittings.EntranceSharp[float32]()`.
Otherwise typed arguments or Go's default `float64` literals select it.
`Version` identifies the Rust crate version ported by the package.

| Rust function | Go function |
| --- | --- |
| `change_k_basis` | `ChangeKBasis` |
| `pressure_drop` | `PressureDrop` |
| `k_from_pressure_drop` | `KFromPressureDrop` |
| `bend_rounded` | `BendRounded` |
| `bend_miter` | `BendMiter` |
| `contraction_sudden` | `ContractionSudden` |
| `contraction_rounded` | `ContractionRounded` |
| `contraction_conical` | `ContractionConical` |
| `contraction_beveled` | `ContractionBeveled` |
| `diffuser_conical` | `DiffuserConical` |
| `diffuser_curved` | `DiffuserCurved` |
| `diffuser_pipe_reducer` | `DiffuserPipeReducer` |
| `entrance_sharp` | `EntranceSharp` |
| `entrance_rounded` | `EntranceRounded` |
| `entrance_angled` | `EntranceAngled` |
| `entrance_beveled` | `EntranceBeveled` |
| `entrance_beveled_orifice` | `EntranceBeveledOrifice` |
| `entrance_distance` | `EntranceDistance` |
| `exit_normal` | `ExitNormal` |
| `expansion_sudden` | `ExpansionSudden` |
| `mass_flow` | `MassFlow` |
| `differential_pressure` | `DifferentialPressure` |
| `isa_1932_nozzle_coefficient` | `Isa1932NozzleCoefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `long_radius_nozzle_coefficient` | `LongRadiusNozzleCoefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `venturi_nozzle_coefficient` | `VenturiNozzleCoefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `nozzle_expansibility` | `NozzleExpansibility` |
| `orifice_coefficient` | `OrificeCoefficient` |
| `orifice_expansibility` | `OrificeExpansibility` |
| `orifice_pressure_loss` | `OrificePressureLoss` |
| `orifice_loss_coefficient` | `OrificeLossCoefficient` |
| `orifice_quarter_circle_coefficient` | `OrificeQuarterCircleCoefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `orifice_coefficient_from_loss` | `OrificeCoefficientFromLoss` |
| `cv_to_kv` | `CvToKv` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `kv_to_cv` | `KvToCv` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `k_to_kv` | `KToKv` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `kv_to_k` | `KvToK` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `k_to_cv` | `KToCv` |
| `cv_to_k` | `CvToK` |

| Rust type or variant | Go name |
| --- | --- |
| `Float`, `f32`, `f64` | `Float`, `float32`, `float64` |
| `Error` | `error` with one of the concrete types below |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError` with `Name`, `Reason`; `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError` with `Reason`; `ErrNoValue` |
| `Error::NoConvergence { reason }` | `*NoConvergenceError` with `Reason`; `ErrNoConvergence` |
| `Taps` | `Taps` |
| `Taps::Corner` | `TapsCorner` |
| `Taps::Flange` | `TapsFlange` |
| `Taps::DAndHalfD` | `TapsDAndHalfD` |
| `Meter` | `Meter` with `Kind MeterKind` and `Taps Taps` |
| `Meter::Orifice(taps)` | `NewOrificeMeter(taps)`; `MeterOrifice` |
| `Meter::Isa1932Nozzle` | `NewIsa1932NozzleMeter()`; `MeterIsa1932Nozzle` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `Isa1932Nozzle`. |
| `Meter::LongRadiusNozzle` | `NewLongRadiusNozzleMeter()`; `MeterLongRadiusNozzle` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `LongRadiusNozzle`. |
| `Meter::VenturiNozzle` | `NewVenturiNozzleMeter()`; `MeterVenturiNozzle` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `VenturiNozzle`. |

`MeterKind` selects the correlation. Only an orifice meter uses its `Taps` field.
`Taps.String()` returns the fixture spelling, or `unknown` for an unrecognized value.

Units: fitting lengths share one common unit; metres work for all functions. Valve
conversions, orifice equations and meter flow equations use diameters in metres.
Angles are degrees, pressure is Pa, density is kg/m³, dynamic viscosity is Pa s,
velocity is m/s and mass flow is kg/s. K, discharge coefficient C, expansibility,
Reynolds number and Darcy friction factor are dimensionless. Kv is m³/h of water
at 1 bar; Cv is US gal/min of water at 1 psi (water density 1000 kg/m³).
Expansion and diffuser K use inlet velocity; contraction K uses outlet velocity;
bend and entrance K use pipe velocity. See each function's Go comment for input
domains and the velocity basis. Correlation validity ranges are documented, not checked.

## Errors

On success, the error is `nil`. On failure, calculation functions return zero and an error.
Use `errors.Is` to classify errors, including errors wrapped with `fmt.Errorf("...: %w", err)`.
Use `errors.As` to retrieve the concrete error and its fields; do not parse the message.
Input checks report the first invalid argument in the function's documented check order.
`Name` preserves Rust argument names, such as `d_o` and `re_d`.

| Sentinel | Concrete type for `errors.As` | Text, matching Rust `Display` |
| --- | --- | --- |
| `ErrInvalidInput` | `*InvalidInputError` | `invalid input {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `no value: {reason}` |
| `ErrNoConvergence` | `*NoConvergenceError` | `no convergence: {reason}` |

Invalid input includes nonfinite or out-of-domain arguments. No value means that the
result is not finite in the requested type. No convergence means the meter's fixed
point iteration did not converge within 100 steps. The error example below shows both
`errors.Is` and `errors.As` for a nonfinite Cv.

## Results and bits

Go functions take the arithmetic steps of the Rust code. Go's `math` transcendental
functions do not use the Rust `libm` algorithms. Go also computes the `float32`
transcendental functions in `float64`, then rounds to `float32`. A Go result can differ
from the Rust result in the last bits: results are not bit-identical to Rust.

The Go tests hold every fixture result within the tolerance of its fixture row,
using the same bounds as the Rust tests: `abs(y - o) <= k * eps * scale` for route O.
A zero scale requires exact equality. Route X permits that bound plus `abs(x - o)`;
route P checks monotonic groups and properties. These are computation bounds against
the reference formulas, not measurement accuracy claims.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the
product before addition, so no architecture fuses the operations into an FMA.

## Tests

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). These functions give no value: `cv_to_kv`.

Go tests replay `tests/fixtures/values.tsv` and `tests/fixtures/values_f32.tsv` from
the repository root's fixture directory. They check reference values, error rows,
route X values when present, monotonic groups and additional properties.
The examples in `go/example_test.go` use the first good `values.tsv` row of each
named function. The error example uses the first error row, `cv_to_kv` on NaN,
which gives `InvalidInput:cv`. Each example has a checked `// Output:` block,
with numbers printed to 10 significant digits. The first basis row has K equal to zero.

`TestDocsGoHoldsTheExample` compares the two marked snippets with the Go blocks below
and compares their output with the text block. `TestDocsGoNamesEveryFunction` checks
all 38 Go calculation names using the same map as `TestEveryRustFunctionHasAGoFunction`.

From the repository root, run the full gate:

```sh
nice -n 10 tools/gate.sh
```

Its Go checks run these commands (Go analysis and tests run from `go/`):

```sh
gofumpt -l go
goimports -l go
cd go
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

`golangci-lint` uses `go/.golangci.yml` (found as `.golangci.yml` from `go/`).
The formatters must print no paths. Optional tools are skipped if absent. Without a
C compiler, the gate runs tests and benchmarks with `CGO_ENABLED=0` instead of `-race`.
Cross builds include big-endian linux/s390x; they compile the package without executing it.

For only the examples and document checks, run from `go/`:

```sh
go test -race -run 'Example|Docs' -v ./...
```

## Example

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). These functions give no value: `CvToKv`.

Inside a function, with `fmt` and `fluidfittings` imported, change the diameter basis:

```go
k, err := fluidfittings.ChangeKBasis(0.0, 0.025, 0.05)
if err != nil {
	panic(err)
}
fmt.Printf("ChangeKBasis(0, 0.025, 0.05) = %.10g\n", k)
```

With `errors` and `math` also imported, inspect an invalid Cv:

```go
_, err := fluidfittings.CvToKv(math.NaN())
fmt.Printf("errors.Is(err, ErrInvalidInput) = %t\n", errors.Is(err, fluidfittings.ErrInvalidInput))
var invalid *fluidfittings.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("field=%s reason=%s\n", invalid.Name, invalid.Reason)
}
fmt.Printf("%v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
ChangeKBasis(0, 0.025, 0.05) = 0
errors.Is(err, ErrInvalidInput) = true
field=cv reason=must be finite and greater than 0
invalid input cv: must be finite and greater than 0
```

## cgo package

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). These functions give no value: `OrificeQuarterCircleCoefficient`.

The optional package imports as
`ricemath.com/fluid-fittings/cgo` (package name
`fluidfittingscgo`). It calls the Rust results through the C library, including
Rust's `libm` arithmetic for each precision. Build the static library first,
from the repository root:

```sh
cargo build --release -p ricemath-fluid-fittings-capi
```

The package needs cgo and a C compiler. Its linker flags use the archive at
`target/release/libricemath_fluid_fittings_capi.a` and the Unix libraries
`dl`, `pthread`, and `m`. The supported host build is Linux with cgo enabled.
With `CGO_ENABLED=0`, only package documentation is built; calculation symbols
are unavailable, so applications that call them need their own build tags.

Functions use the pure Go names with `float64` arguments and results. The `F32`
suffix selects `float32` arguments, computation, and results. `Meter` and `Taps`
arguments, concrete errors, and error sentinels come from the pure Go package.
`EntranceSharp` and `ExitNormal` return values without errors, as in pure Go.
Every C call owns its output and error record, including concurrent calls.

The current C header exposes 32 calculations, each in both precisions.
`ContractionBeveled`, `DiffuserCurved`, `DiffuserPipeReducer`,
`EntranceBeveledOrifice`, `OrificeQuarterCircleCoefficient`, and
`OrificeCoefficientFromLoss` remain available only in pure Go.

`TestFixtureAgreement` replays every fixture row for each C export in both
precisions. Each result satisfies its oracle bound, and the difference between
Go and cgo is at most twice that bound. The test reports equal-bit row counts.
`TestConcurrentCalls` checks eight callers with distinct valid and invalid inputs.
The four benchmarks use the first good `values.tsv` row for each calculation;
fixture loading happens before the timer starts.

Choose pure Go by default: it has no native build requirement, supports all 38
calculations, and cross-compiles without cgo. Choose cgo when matching the Rust
results is required and a native static-library build is acceptable.

One run of `go test -run '^$' -bench . -benchtime 1x ./cgo/` on an
Intel(R) Xeon(R) CPU @ 2.80GHz produced:

| Benchmark | ns/op |
| --- | ---: |
| ChangeKBasisGo | 9,890 |
| ChangeKBasisCgo | 6,164 |
| MassFlowGo | 9,786 |
| MassFlowCgo | 31,241 |

These are single-iteration measurements, including cold-call effects, rather than
steady-state performance estimates. Repeat with a longer `-benchtime` when
choosing a package for throughput. The first good basis fixture has K equal to zero.

## Uncertain inputs

Each of the 45 in-scope functions has a `U` form and a `Propagate` form, for example `ChangeKBasisU` and `ChangeKBasisPropagate`. The `U` form takes one `Measured` for each input in the plain argument order. The `Propagate` form takes a slice of values, a slice of standard deviations and an optional correlation matrix (nil is the identity matrix). The nominal result has the same bits as the plain call. Errors can be read with `errors.As`, and a warning shows in the `String` of the result.

### Plain and U calls side by side

Both calls below take the same inputs in the same order. Each `Measured` value holds a value and its
standard deviation, in the unit of the value. For a temperature, give a standard deviation as a
temperature difference. The plain call does not change: its signature and result are the same as before.

```go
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
```

```text
plain = 8
U = 8
equal = true
std_dev = 1.024
```

`Exact` gives a standard deviation of 0. `NewMeasured` returns a `*StdDevError` for a negative, infinite or
NaN standard deviation. A `Warning` of kind `WarningNearLimit` shows when the value plus or minus two
standard deviations leaves the input range. An output that cannot be found has NaN in `Value` and
`StdDev`, a nil `Gradient` and an `Err` that is a `*UnavailableError`.
