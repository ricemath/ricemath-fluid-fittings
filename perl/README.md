# Math::RiceMath::FluidFittings

This module calculates loss coefficients (K), pressure drops and flow
coefficients for pipe fittings, orifices, nozzles and venturi meters.
It binds the C library of ricemath-fluid-fittings with FFI::Platypus.

## Install

    cpanm Math::RiceMath::FluidFittings

The module needs the native C library.
Download a prebuilt archive from
https://github.com/ricemath/ricemath-fluid-fittings/releases.
Set `RICEMATH_FLUIDFITTINGS_LIB` to the full path of the library file.

## Example

    use Math::RiceMath::FluidFittings qw(cv_to_k pressure_drop);
    printf "k = %.6g\n", cv_to_k( 10, 0.05 );
    printf "dp = %.6g Pa\n", pressure_drop( 2, 1000, 3 );

See docs/perl.md in the repository for the full list of functions.

## Withdrawn functions

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). These functions give no value: `cv_to_kv`, `isa_1932_nozzle_coefficient`, `k_to_kv`, `kv_to_cv`, `kv_to_k`, `long_radius_nozzle_coefficient`, `orifice_quarter_circle_coefficient`, `venturi_nozzle_coefficient`.

These functions are withdrawn: `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`,
`venturi_nozzle_coefficient`, `orifice_quarter_circle_coefficient`, `cv_to_kv`, `kv_to_cv`, `k_to_kv`
and `kv_to_k`, with their `_f32` twins. The binding stays. Nobody works on them, and a later version
returns an error for each call. The reason is in
[WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
