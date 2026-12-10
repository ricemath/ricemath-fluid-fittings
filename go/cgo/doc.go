// Package fluidfittingscgo calls Rust calculations through the C library.
// It requires cgo, a C compiler, and target/release/libricemath_fluid_fittings_capi.a;
// build the archive with cargo build --release -p ricemath-fluid-fittings-capi.
// It covers all 32 calculations currently declared by the C header, using float64
// or float32 (F32 suffix), and accepts the pure Go package's Meter and Taps types.
// Errors use that package's InvalidInputError, NoValueError, and NoConvergenceError.
// Arguments and units follow the pure Go functions; constant functions return
// only a value. Each call has its own error record and may run concurrently.
//
// The pure Go package fluidfittings is the default and works without cgo.
// ContractionBeveled, DiffuserCurved, DiffuserPipeReducer, EntranceBeveledOrifice,
// OrificeQuarterCircleCoefficient, and OrificeCoefficientFromLoss are available
// only there because the C header has no exports for them.
// With cgo disabled this package contains documentation only.
//
// This package is for tests in a clone of the repository. It needs the build tag
// ricemath_capi. Build the C library first (cargo build --release of the capi
// crate, as tools/gate.sh does). Then run go test -tags ricemath_capi ./cgo/...
// in go/. It does not work from the module cache.
package fluidfittingscgo
