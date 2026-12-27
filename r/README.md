# ricemath-fluid-fittings

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

## What the library does

This R package works out how much pressure pipe fittings take from a flow. It covers valves, changes of pipe size, pipe entrances and exits, bends, orifice plates and nozzles. It calls the C library of ricemath-fluid-fittings.

The source is in the [r folder](https://github.com/ricemath/ricemath-fluid-fittings/tree/main/r).

## How to install

You need R, a C compiler and Rust. Get the source, then run these commands in its top folder:

```sh
cargo build --release -p ricemath-fluid-fittings-capi
R CMD INSTALL r
```

The package links the static C library (`libricemath_fluid_fittings_capi.a`) in `target/release` when you install it. Keep that folder until the install is done; after that you can delete it or move the source. If the library is somewhere else, set `RICEMATH_CAPI_DIR` to its folder and `RICEMATH_CAPI_INCLUDE` to the folder of its header before you install.

## Example

A small pipe of 0.1 m ends in a pipe of 0.2 m. Water flows at 2 m/s in the small pipe.

```r
library(ricemathfluidfittings)

k <- expansion_sudden(d1 = 0.1, d2 = 0.2)
k
pressure_drop(k, rho = 1000, v = 2)
```

Output:

```text
[1] 0.5625
[1] 1125
```

The second number is the pressure drop in pascals.

## How to read an error

When an input is not allowed, the function stops with an R error of class `ricemathfluidfittings_error`. R keeps running. The message names the function and what is wrong. You can catch the error and read its parts:

```r
result <- tryCatch(
  expansion_sudden(d1 = 0.2, d2 = 0.1),
  ricemathfluidfittings_error = function(e) e
)
conditionMessage(result)
```

The error has these parts:

- `fn`: the name of the function.
- `kind`: the kind of error.
- `field`: the name of the input that is wrong, when known.
- `reason`: why it is wrong, when known.
- `status`: the number from the C library. It is `NA` when an input is not one number.

## Functions

Each input is one number.

For `taps`, give 0 for `Corner`, 1 for `Flange` or 2 for `DAndHalfD`.

For `meter`, give 0, 1 or 2 for an orifice plate with corner, flange or D and D/2 taps, 3 for an ISA 1932 nozzle, 4 for a long radius nozzle, or 5 for a venturi nozzle. The codes 3, 4 and 5 are withdrawn; see the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

### cv_to_kv

**Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

**Inputs:**

- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0

**Result:** The metric flow coefficient Kv, in cubic metres per hour at 1 bar.

### kv_to_cv

**Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

**Inputs:**

- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0

**Result:** The US flow coefficient Cv.

### k_to_kv

**Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

**Inputs:**

- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The metric flow coefficient Kv.

### kv_to_k

**Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Inputs:**

- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

### k_to_cv

**In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

**Inputs:**

- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The US flow coefficient Cv.

### cv_to_k

**In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Inputs:**

- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

### change_k_basis

**In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

**Inputs:**

- `k1` (no unit): loss coefficient for the old pipe; 0 or more
- `d1` (any one length unit): old pipe diameter; more than 0
- `d2` (same unit): new pipe diameter; more than 0

**Result:** The loss coefficient K for the new pipe (no unit).

### pressure_drop

**In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

**Inputs:**

- `k` (no unit): loss coefficient; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed in the pipe; any finite number

**Result:** The pressure drop in pascals (Pa).

### k_from_pressure_drop

**In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

**Inputs:**

- `dp` (Pa): measured pressure drop; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed; not 0

**Result:** The loss coefficient K (no unit).

### expansion_sudden

**In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

**Inputs:**

- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### contraction_sudden

**In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

**Inputs:**

- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### contraction_rounded

**In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

**Inputs:**

- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `rc` (same unit): radius of the rounded edge; from 0 to `d2`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### contraction_conical

**In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

**Inputs:**

- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### contraction_beveled

**In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

**Inputs:**

- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): full angle of the bevel; more than 0 and below 180

**Result:** The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.

### diffuser_conical

**In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

**Inputs:**

- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### diffuser_curved

**In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

**Inputs:**

- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `l` (same unit): length of the widening; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### diffuser_pipe_reducer

**In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

**Inputs:**

- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than `d1`
- `l` (same unit): length of the reducer; more than 0
- `fd1` (no unit): Darcy friction factor at the small end; 0 or more
- `fd2` (no unit): Darcy friction factor at the large end; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

### entrance_sharp

**In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

**Inputs:**

- No input.

**Result:** The loss coefficient K (no unit). It is 0.57.

### entrance_rounded

**In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the rounded edge; 0 or more; a radius larger than `d` gives the value 0.03

**Result:** The loss coefficient K (no unit).

### entrance_angled

**In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

**Inputs:**

- `angle` (degrees): angle of the cut; more than 0 and up to 90

**Result:** The loss coefficient K (no unit).

### entrance_beveled

**In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

### entrance_beveled_orifice

**In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and not more than `d`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

### entrance_distance

**In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `t` (same unit): distance that the pipe sticks into the tank; 0 or more

**Result:** The loss coefficient K (no unit).

### exit_normal

**In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

**Inputs:**

- No input.

**Result:** The loss coefficient K (no unit). It is 1.

### bend_rounded

**In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the bend; more than 0
- `angle` (degrees): turn angle of the bend; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit).

### bend_miter

**In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

**Inputs:**

- `angle` (degrees): turn angle of the bend; more than 0 and up to 180

**Result:** The loss coefficient K (no unit).

### orifice_coefficient

**In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

**Inputs:**

- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): hole diameter; more than 0 and less than `d`
- `re_d` (no unit): Reynolds number of the pipe flow; more than 0
- `taps`: where the pressure taps are (0, 1 or 2)

**Result:** The discharge coefficient (no unit).

### orifice_expansibility

**In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and not more than `d`
- `p1` (any one pressure unit): pressure before the plate; more than 0
- `p2` (same unit): pressure after the plate; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 0

**Result:** The expansibility factor (no unit).

### orifice_pressure_loss

**In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

**Inputs:**

- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0
- `dp` (Pa): measured pressure difference; 0 or more

**Result:** The permanent pressure loss in pascals (Pa).

### orifice_loss_coefficient

**In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0

**Result:** The loss coefficient K (no unit), for the speed in the pipe.

### orifice_quarter_circle_coefficient

**Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

**Inputs:**

- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): hole diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use.

### orifice_coefficient_from_loss

**In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and less than `d`
- `k` (no unit): loss coefficient; more than 0

**Result:** The discharge coefficient (no unit).

### isa_1932_nozzle_coefficient

**Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and not more than `d`
- `re_d` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

### long_radius_nozzle_coefficient

**Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and not more than `d`
- `re_d` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

### venturi_nozzle_coefficient

**Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

### nozzle_expansibility

**In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:**

- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and less than `d`
- `p1` (any one pressure unit): pressure before the nozzle; more than 0
- `p2` (same unit): pressure after the nozzle; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 1

**Result:** The expansibility factor (no unit).

### mass_flow

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

**In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

**Inputs:**

- `meter`: the kind of meter (0 to 5)
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): throat or hole diameter; more than 0 and less than `d`
- `dp` (Pa): measured pressure difference; more than 0
- `rho` (kg/m^3): fluid density before the meter; more than 0
- `mu` (Pa s): dynamic viscosity; more than 0
- `epsilon` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid)

**Result:** The mass flow in kilograms per second (kg/s).

### differential_pressure

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

**In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

**Inputs:**

- `meter`: the kind of meter (0 to 5)
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): throat or hole diameter; more than 0 and less than `d`
- `qm` (kg/s): mass flow; more than 0
- `rho` (kg/m^3): fluid density before the meter; more than 0
- `mu` (Pa s): dynamic viscosity; more than 0
- `epsilon` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid)

**Result:** The pressure difference in pascals (Pa).

Not in this language: expansion_sudden_batch, change_k_basis_batch, pressure_drop_batch, k_from_pressure_drop_batch, batch_kernel

## Uncertain inputs

A function also takes an uncertain number (an object of class `uncertain`, with the generics `nominal()` and `std_dev()`) in place of one number. The plain call does not change. It still takes plain numbers and returns a plain double with the same bits as before. No uncertainty package is loaded unless you use one.

### Plain and uncertain calls side by side

The plain call does not change. Both calls below use the same function name and the same argument order. The uncertain call changes only the measured input, here `k`.

```r
plain <- pressure_drop(0.5, 1000, 2)
# k is an uncertain number from your uncertainty package: nominal 0.5, std_dev 0.05
result <- pressure_drop(k, 1000, 2)
plain
nominal(result) == plain
std_dev(result)
```

Output:

```text
[1] 1000
[1] TRUE
[1] 100
```

- The nominal result has the bits of the plain result.
- When two calls use one uncertain input, subtract their results and the standard deviation is that of the combined derivative, not that of two independent values.
- A failure of the C function stops with an R error of class `ricemathfluidfittings_error`, and its `field` names the input or output. A bad `std_dev` is an error with `std_dev` in the message. A selector such as `meter` must be a plain number.
- Near a corner or an input limit, the call returns the result and signals a warning of class `ricemathfluidfittings_near_limit`.

## Release notes

- 0.1.1: first R package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
