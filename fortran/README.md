# ricemath-fluid-fittings

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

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
  call cv_to_k(-1.0_c_double, 0.05_c_double, k, status)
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

## Measured inputs

Use this section when your inputs come from measurements and you want to know how far the result can be wrong. The plain calls above do not change. Their signatures, results and errors stay the same.

Each function with a real input also takes `type(measured)` arguments under the same name. A `measured` holds `value` and `std_dev` in the unit of the plain input. A temperature `std_dev` is a difference. A `std_dev` of 0 means the input is exact. Give the inputs in the plain order. `taps` and `meter` stay plain integers. The result is a `type(measured_out)`. Measured calls use `real(c_double)`.

Side by side:

```fortran
use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
use ricemath_fluidfittings
real(c_double) :: k
type(measured_out) :: r
integer(c_int32_t) :: status

call contraction_sudden(0.1_c_double, 0.05_c_double, k, status)
call contraction_sudden(measured(0.1_c_double, 0.001_c_double), &
                        measured(0.05_c_double, 0.001_c_double), r, status)
! r%value equals k bit for bit. r%std_dev is the standard deviation of the result.
! r%gradient(i) is the slope of the result for input i, in the plain order.
```

You can give a correlation matrix as a last argument, for example `call contraction_sudden(a, b, r, status, corr)`. It is `n` by `n` for `n` real inputs, with 1 on the diagonal. Without it, the inputs are not correlated.

How to read the result:

- `status` has the same meaning as for a plain call. A negative, infinite or NaN `std_dev` gives a non-zero `status`, and `r%field` is `std_dev`. On error `r%value` and `r%std_dev` are NaN.
- `r%note` is 0 when there is nothing to report. Read it every time. `note_text(r)` gives the text, for example `near_limit: ... (input d2)`.
- `note_kind(r%note)` is `RM_NOTE_NEAR_LIMIT` (1) when an input is within two standard deviations of the edge of its range or of a jump in the formula. The call succeeds and `r%std_dev` is made larger to cover the edge.
- `note_kind(r%note)` is `RM_NOTE_UNAVAILABLE` (2) when no result can be given. A call whose only result is unavailable returns an error `status`.
- `note_position(r%note)` is the 0-based position of the input, or -1.

## Functions

Every number is a `real(c_double)` or a `real(c_float)`. Use one of the two in a call. `status`, `taps` and `meter` are `integer(c_int32_t)`.

For `taps`, give `RM_TAPS_CORNER`, `RM_TAPS_FLANGE` or `RM_TAPS_D_AND_HALF_D`.

For `meter`, give `RM_METER_ORIFICE_CORNER`, `RM_METER_ORIFICE_FLANGE`, `RM_METER_ORIFICE_D_AND_HALF_D`, `RM_METER_ISA_1932_NOZZLE`, `RM_METER_LONG_RADIUS_NOZZLE` or `RM_METER_VENTURI_NOZZLE`.

### cv_to_kv
**In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**Inputs:** `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0. **Result:** The metric flow coefficient Kv, in cubic metres per hour at 1 bar.

### kv_to_cv
**In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**Inputs:** `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0. **Result:** The US flow coefficient Cv.

### k_to_kv
**In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**Inputs:** `k` (no unit): loss coefficient; more than 0. `d` (metres): inside diameter of the pipe; more than 0. **Result:** The metric flow coefficient Kv.

### kv_to_k
**In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**Inputs:** `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0. `d` (metres): inside diameter of the pipe; more than 0. **Result:** The loss coefficient K (no unit).

### k_to_cv
**In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

**Inputs:** `k` (no unit): loss coefficient; more than 0. `d` (metres): inside diameter of the pipe; more than 0. **Result:** The US flow coefficient Cv.

### cv_to_k
**In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Inputs:** `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0. `d` (metres): inside diameter of the pipe; more than 0. **Result:** The loss coefficient K (no unit).

### change_k_basis
**In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

**Inputs:** `k1` (no unit): loss coefficient for the old pipe; 0 or more. `d1` (any one length unit): old pipe diameter; more than 0. `d2` (same unit): new pipe diameter; more than 0. **Result:** The loss coefficient K for the new pipe (no unit).

### pressure_drop
**In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

**Inputs:** `k` (no unit): loss coefficient; 0 or more. `rho` (kg/m^3): fluid density; more than 0. `v` (m/s): fluid speed in the pipe; any finite number. **Result:** The pressure drop in pascals (Pa).

### k_from_pressure_drop
**In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

**Inputs:** `dp` (Pa): measured pressure drop; 0 or more. `rho` (kg/m^3): fluid density; more than 0. `v` (m/s): fluid speed; not 0. **Result:** The loss coefficient K (no unit).

### expansion_sudden
**In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

**Inputs:** `d1` (any one length unit): small pipe diameter; more than 0. `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`. **Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### contraction_sudden
**In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

**Inputs:** `d1` (any one length unit): large pipe diameter; more than 0. `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`. **Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### contraction_rounded
**In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

**Inputs:** `d1` (any one length unit): large pipe diameter; more than 0. `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`. `rc` (same unit): radius of the rounded edge; from 0 to `d2`. **Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### contraction_conical
**In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

**Inputs:** `d1` (any one length unit): large pipe diameter; more than 0. `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`. `angle` (degrees): full angle of the cone; more than 0 and up to 180. `fd` (no unit): Darcy friction factor that you give; 0 or more. **Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### contraction_beveled
**In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

**Inputs:** `d1` (any one length unit): large pipe diameter; more than 0. `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`. `l` (same unit): length of the bevel; 0 or more. `angle` (degrees): full angle of the bevel; more than 0 and below 180. **Result:** The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.

### diffuser_conical
**In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

**Inputs:** `d1` (any one length unit): small pipe diameter; more than 0. `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`. `angle` (degrees): full angle of the cone; more than 0 and up to 180. `fd` (no unit): Darcy friction factor that you give; 0 or more. **Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### diffuser_curved
**In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

**Inputs:** `d1` (any one length unit): small pipe diameter; more than 0. `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`. `l` (same unit): length of the widening; 0 or more. **Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### diffuser_pipe_reducer
**In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

**Inputs:** `d1` (any one length unit): small pipe diameter; more than 0. `d2` (same unit): large pipe diameter; more than `d1`. `l` (same unit): length of the reducer; more than 0. `fd1` (no unit): Darcy friction factor at the small end; 0 or more. `fd2` (no unit): Darcy friction factor at the large end; 0 or more. **Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### entrance_sharp
**In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

**Inputs:** No input. **Result:** The loss coefficient K (no unit). It is 0.57.

### entrance_rounded
**In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `rc` (same unit): radius of the rounded edge; 0 or more; a radius larger than `d` gives the value 0.03. **Result:** The loss coefficient K (no unit).

### entrance_angled
**In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

**Inputs:** `angle` (degrees): angle of the cut; more than 0 and up to 90. **Result:** The loss coefficient K (no unit).

### entrance_beveled
**In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `l` (same unit): length of the bevel; 0 or more. `angle` (degrees): angle of the bevel; from 0 to 90. **Result:** The loss coefficient K (no unit).

### entrance_beveled_orifice
**In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `d_o` (same unit): hole diameter; more than 0 and not more than `d`. `l` (same unit): length of the bevel; 0 or more. `angle` (degrees): angle of the bevel; from 0 to 90. **Result:** The loss coefficient K (no unit).

### entrance_distance
**In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `t` (same unit): distance that the pipe sticks into the tank; 0 or more. **Result:** The loss coefficient K (no unit).

### exit_normal
**In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

**Inputs:** No input. **Result:** The loss coefficient K (no unit). It is 1.

### bend_rounded
**In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `rc` (same unit): radius of the bend; more than 0. `angle` (degrees): turn angle of the bend; more than 0 and up to 180. `fd` (no unit): Darcy friction factor that you give; 0 or more. **Result:** The loss coefficient K (no unit).

### bend_miter
**In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

**Inputs:** `angle` (degrees): turn angle of the bend; more than 0 and up to 180. **Result:** The loss coefficient K (no unit).

### orifice_coefficient
**In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

**Inputs:** `d` (metres): pipe diameter; more than 0. `d_o` (metres): hole diameter; more than 0 and less than `d`. `re_d` (no unit): Reynolds number of the pipe flow; more than 0. `taps`: where the pressure taps are (0, 1 or 2). **Result:** The discharge coefficient (no unit).

### orifice_expansibility
**In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `d_o` (same unit): hole diameter; more than 0 and not more than `d`. `p1` (any one pressure unit): pressure before the plate; more than 0. `p2` (same unit): pressure after the plate; more than 0 and not more than `p1`. `kappa` (no unit): isentropic exponent of the gas; more than 0. **Result:** The expansibility factor (no unit).

### orifice_pressure_loss
**In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

**Inputs:** `d` (metres): pipe diameter; more than 0. `d_o` (metres): hole diameter; more than 0 and not more than `d`. `c` (no unit): discharge coefficient; more than 0. `dp` (Pa): measured pressure difference; 0 or more. **Result:** The permanent pressure loss in pascals (Pa).

### orifice_loss_coefficient
**In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `d_o` (same unit): hole diameter; more than 0 and not more than `d`. `c` (no unit): discharge coefficient; more than 0. **Result:** The loss coefficient K (no unit), for the speed in the pipe.

### orifice_quarter_circle_coefficient
**In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**Inputs:** `d` (metres): pipe diameter; more than 0. `d_o` (metres): hole diameter; more than 0 and less than `d`. **Result:** The discharge coefficient (no unit). The function does not check the range of use.

### orifice_coefficient_from_loss
**In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `d_o` (same unit): hole diameter; more than 0 and less than `d`. `k` (no unit): loss coefficient; more than 0. **Result:** The discharge coefficient (no unit).

### isa_1932_nozzle_coefficient
**In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `d_o` (same unit): throat diameter; more than 0 and not more than `d`. `re_d` (no unit): Reynolds number of the pipe flow; more than 0. **Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

### long_radius_nozzle_coefficient
**In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `d_o` (same unit): throat diameter; more than 0 and not more than `d`. `re_d` (no unit): Reynolds number of the pipe flow; more than 0. **Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

### venturi_nozzle_coefficient
**In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `d_o` (same unit): throat diameter; more than 0 and less than `d`. **Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

### nozzle_expansibility
**In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:** `d` (any one length unit): pipe diameter; more than 0. `d_o` (same unit): throat diameter; more than 0 and less than `d`. `p1` (any one pressure unit): pressure before the nozzle; more than 0. `p2` (same unit): pressure after the nozzle; more than 0 and not more than `p1`. `kappa` (no unit): isentropic exponent of the gas; more than 1. **Result:** The expansibility factor (no unit).

### mass_flow

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

**In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

**Inputs:** `meter`: the kind of meter (0 to 5). `d` (metres): pipe diameter; more than 0. `d_o` (metres): throat or hole diameter; more than 0 and less than `d`. `dp` (Pa): measured pressure difference; more than 0. `rho` (kg/m^3): fluid density before the meter; more than 0. `mu` (Pa s): dynamic viscosity; more than 0. `epsilon` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid). **Result:** The mass flow in kilograms per second (kg/s).

### differential_pressure

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

**In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

**Inputs:** `meter`: the kind of meter (0 to 5). `d` (metres): pipe diameter; more than 0. `d_o` (metres): throat or hole diameter; more than 0 and less than `d`. `qm` (kg/s): mass flow; more than 0. `rho` (kg/m^3): fluid density before the meter; more than 0. `mu` (Pa s): dynamic viscosity; more than 0. `epsilon` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid). **Result:** The pressure difference in pascals (Pa).

Not in this language: expansion_sudden_batch, change_k_basis_batch, pressure_drop_batch, k_from_pressure_drop_batch, batch_kernel

## Release notes

- 0.1.1: first Fortran package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
