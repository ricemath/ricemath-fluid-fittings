## What the library does

This Fortran package works out how much pressure pipe fittings take from a flow. It covers valves, changes of pipe size, pipe entrances and exits, bends, orifice plates and nozzles. It calls the C library of ricemath-fluid-fittings.

The source is in the [fortran folder](https://github.com/ricemath/ricemath-fluid-fittings/tree/main/fortran).

## How to install

You need gfortran, the Fortran package manager `fpm` and Rust. Get the source, then run these commands in its top folder:

```sh
cargo build --release -p ricemath-fluid-fittings-capi
cd fortran
fpm test --link-flag "-L$PWD/../target/release"
```

To use the package in your own `fpm` project, add this to your `fpm.toml`, with the path of the source you got:

```toml
[dependencies]
ricemath-fluidfittings = { path = "../ricemath-fluid-fittings/fortran" }
```

Build your project with the same `--link-flag`. If your program does not find the library when it starts, add its folder to `LD_LIBRARY_PATH`.

## Example

A loss coefficient of 0.5 belongs to a pipe of 0.05 m. The program moves it to a pipe of 0.1 m. Then it gives a wrong input to show an error.

```fortran
program quickstart
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluidfittings
  implicit none
  real(c_double) :: k
  integer(c_int32_t) :: status

  ! Move a loss coefficient (K) of 0.5 from a 0.05 m pipe to a 0.1 m pipe.
  call change_k_basis(0.5_c_double, 0.05_c_double, 0.1_c_double, k, status)
  if (status /= 0) stop 1
  print '(a,f8.4)', 'change_k_basis(0.5, 0.05, 0.1) = ', k

  ! A Cv value must be a finite number that is not negative.
  call cv_to_kv(-1.0_c_double, k, status)
  print '(a,i0)', 'status = ', status
  print '(2a)', 'kind = ', error_kind_name(status)
  print '(a,i0)', 'input position = ', error_position(status)
end program quickstart
```

Run it from the `fortran` folder:

```sh
fpm run --example quickstart --link-flag "-L$PWD/../target/release"
```

Output:

<!-- expected output of fortran/examples/quickstart.f90 -->
```text
change_k_basis(0.5, 0.05, 0.1) =   8.0000
status = 257
kind = invalid_input
input position = 0
```

## How to read an error

Each calculation is a `call` with the inputs first, then the result, then `status`. When `status` is 0, the result is good. When an input is not allowed, `status` is not 0 and the result is NaN. Your program keeps running.

- `error_kind(status)`: the kind of error as a number: 1 invalid input, 2 no value, 3 no convergence, 4 null pointer, 5 panic, 6 unknown.
- `error_kind_name(status)`: the name of the kind.
- `error_position(status)`: which input is wrong, counted from 0. It is -1 when no input is named.

`version()` gives the version of the library.

## Functions

Every number is a `real(c_double)` or a `real(c_float)`. Use one of the two in a call. `status`, `taps` and `meter` are `integer(c_int32_t)`.

For `taps`, give `RM_TAPS_CORNER`, `RM_TAPS_FLANGE` or `RM_TAPS_D_AND_HALF_D`.

For `meter`, give `RM_METER_ORIFICE_CORNER`, `RM_METER_ORIFICE_FLANGE`, `RM_METER_ORIFICE_D_AND_HALF_D`, `RM_METER_ISA_1932_NOZZLE`, `RM_METER_LONG_RADIUS_NOZZLE` or `RM_METER_VENTURI_NOZZLE`.
