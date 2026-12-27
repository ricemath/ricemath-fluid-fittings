# Math::RiceMath::FluidFittings, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. A pipe is not always straight and smooth. It has bends, valves, and places where it gets wider or narrower. Each of these parts takes some pressure away from the flow. This library tells you how much. A plant designer, a plumber or a student uses it to choose a pump or a pipe size. For example, you have a bend with a known turn angle and radius, and you want to know how much pressure it takes. You call `bend_rounded` with the pipe size, the radius and the angle, and it gives you a number that you use in your pressure sum. The library also helps you read a flow meter. You give it the pressure difference that the meter shows, and it gives you the flow.

This page is for the Perl module `Math::RiceMath::FluidFittings`, version 0.1.2. It has 38 functions. Each function has a `float64` form and a `float32` form (the name ends in `_f32`).

## Install

The Perl module is on CPAN: [Math::RiceMath::FluidFittings](https://metacpan.org/pod/Math::RiceMath::FluidFittings). It calls the C library, so you need that library too.

Option 1: install the module with `cpanm`:

```sh
cpanm Math::RiceMath::FluidFittings
```

Then get the prebuilt C library from the releases page, `https://github.com/ricemath/ricemath-fluid-fittings/releases`. Set `RICEMATH_FLUIDFITTINGS_LIB` to the full path of `libricemath_fluid_fittings_capi.so` (`.dylib` on macOS). You can also install the library in a system folder.

Option 2: build from a checkout of the repository. The `perl/` folder holds the module source:

```sh
git clone https://github.com/ricemath/ricemath-fluid-fittings.git
cd ricemath-fluid-fittings
cargo build --release -p ricemath-fluid-fittings-capi
PERL5LIB=perl/lib perl perl/examples/example.pl
```

- Perl version: 5.20 or later.
- Needs: `FFI::Platypus` 2.00 or later. It is the only module that the library needs. The tests also need `Test2::V0`.
- Platforms: Linux and macOS. The loader looks for `target/release/libricemath_fluid_fittings_capi.so` (`.dylib` on macOS) in the checkout.
- Set `RICEMATH_FLUID_FITTINGS_LIB` to the full path of the shared library when you run from another folder. Without the file, the first call throws `Math::RiceMath::FluidFittings::Error::LibraryNotFound`.
- If other Perl modules are in a local library, add that folder to `PERL5LIB` next to `perl/lib`.

Import line. Nothing is exported by default. Name the functions that you use:

```text
use Math::RiceMath::FluidFittings qw(cv_to_k expansion_sudden);
```

## Quick start

This program gets five results. Then it shows an error and catches it with `eval`. Run it from the root of the checkout:

```perl
package main;
use strict;
use warnings;
use Carp                          qw(croak);
use Math::RiceMath::FluidFittings qw(cv_to_k expansion_sudden pressure_drop_f32
    orifice_coefficient mass_flow k_to_cv);

printf "cv_to_k(10, 0.05) = %.12g\n",                cv_to_k( 10, 0.05 );
printf "expansion_sudden(0.05, 0.1) = %.12g\n",      expansion_sudden( 0.05, 0.1 );
printf "pressure_drop_f32(2, 1000, 3) = %.12g Pa\n", pressure_drop_f32( 2, 1000, 3 );
printf "orifice_coefficient = %.12g\n",              orifice_coefficient( 0.1, 0.05, 100_000, 0 );
printf "mass_flow = %.12g kg/s\n",                   mass_flow( 0, 0.1, 0.05, 100, 1000, 0.001, 1 );

my $ok = eval { k_to_cv( -1, 0.1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error
        if !ref $error || !$error->isa('Math::RiceMath::FluidFittings::Error::InvalidInput');
    printf "k_to_cv(-1, 0.1): status=%d kind=%s position=%d field=%s\n",
        $error->status, $error->kind_name, $error->position, $error->field;
    printf "reason=%s\n", $error->reason;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
cv_to_k(10, 0.05) = 133.562641589
expansion_sudden(0.05, 0.1) = 0.5625
pressure_drop_f32(2, 1000, 3) = 9000 Pa
orifice_coefficient = 0.606873163265
mass_flow = 0.564363239934 kg/s
k_to_cv(-1, 0.1): status=257 kind=invalid_input position=0 field=k
reason=must be finite and greater than 0
```

## Functions

A function name below links to its section. Arguments are positional. Every function returns one number.

| Name | What it does |
| --- | --- |
| [`cv_to_kv`](#cv_to_kv) | Changes a US valve rating (Cv) into the metric rating (Kv). |
| [`kv_to_cv`](#kv_to_cv) | Changes a metric valve rating (Kv) into the US rating (Cv). |
| [`k_to_kv`](#k_to_kv) | Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. |
| [`kv_to_k`](#kv_to_k) | Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. |
| [`k_to_cv`](#k_to_cv) | Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. |
| [`cv_to_k`](#cv_to_k) | Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. |
| [`change_k_basis`](#change_k_basis) | Moves a loss coefficient K from one pipe size to another. |
| [`pressure_drop`](#pressure_drop) | Tells you how much pressure a fitting takes from the flow. |
| [`k_from_pressure_drop`](#k_from_pressure_drop) | Tells you the loss coefficient K of a fitting from a pressure drop that you measured. |
| [`expansion_sudden`](#expansion_sudden) | Tells you the loss when a pipe gets wider in one step. |
| [`contraction_sudden`](#contraction_sudden) | Tells you the loss when a pipe gets narrower in one step. |
| [`contraction_rounded`](#contraction_rounded) | Tells you the loss when a pipe gets narrower and the edge is rounded. |
| [`contraction_conical`](#contraction_conical) | Tells you the loss in a tapered reducer, where a pipe narrows along a cone. |
| [`contraction_beveled`](#contraction_beveled) | Tells you the loss when a pipe narrows through a short bevel (a sloped cut). |
| [`diffuser_conical`](#diffuser_conical) | Tells you the loss in a cone that makes a pipe wider along its length. |
| [`diffuser_curved`](#diffuser_curved) | Tells you the loss in a widening pipe with curved walls. |
| [`diffuser_pipe_reducer`](#diffuser_pipe_reducer) | Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end. |
| [`entrance_sharp`](#entrance_sharp) | Tells you the loss when a fluid enters a pipe through a sharp square edge. |
| [`entrance_rounded`](#entrance_rounded) | Tells you the loss when a fluid enters a pipe through a rounded edge. |
| [`entrance_angled`](#entrance_angled) | Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. |
| [`entrance_beveled`](#entrance_beveled) | Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall). |
| [`entrance_beveled_orifice`](#entrance_beveled_orifice) | Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge. |
| [`entrance_distance`](#entrance_distance) | Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. |
| [`exit_normal`](#exit_normal) | Tells you the loss when a fluid leaves a pipe into a large tank. |
| [`bend_rounded`](#bend_rounded) | Tells you the loss in a smooth bend. |
| [`bend_miter`](#bend_miter) | Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together. |
| [`orifice_coefficient`](#orifice_coefficient) | Tells you the discharge coefficient of an orifice plate. |
| [`orifice_expansibility`](#orifice_expansibility) | Tells you the expansion factor of a gas that flows through an orifice plate. |
| [`orifice_pressure_loss`](#orifice_pressure_loss) | Tells you how much pressure the orifice plate takes from the flow for good. |
| [`orifice_loss_coefficient`](#orifice_loss_coefficient) | Tells you the loss coefficient K of an orifice plate. |
| [`orifice_quarter_circle_coefficient`](#orifice_quarter_circle_coefficient) | Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. |
| [`orifice_coefficient_from_loss`](#orifice_coefficient_from_loss) | Tells you the discharge coefficient of an orifice when you know its loss coefficient K. |
| [`isa_1932_nozzle_coefficient`](#isa_1932_nozzle_coefficient) | Tells you the discharge coefficient of an ISA 1932 nozzle. |
| [`long_radius_nozzle_coefficient`](#long_radius_nozzle_coefficient) | Tells you the discharge coefficient of a long radius nozzle. |
| [`venturi_nozzle_coefficient`](#venturi_nozzle_coefficient) | Tells you the discharge coefficient of a venturi nozzle. |
| [`nozzle_expansibility`](#nozzle_expansibility) | Tells you the expansion factor of a gas that flows through a nozzle. |
| [`mass_flow`](#mass_flow) | Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. |
| [`differential_pressure`](#differential_pressure) | Tells you the pressure difference that a meter shows for a given flow. |

### Words to know

- **Fitting:** a part of a pipe system that is not a straight pipe, such as a bend, a valve or a reducer.
- **Loss coefficient (K):** a number with no unit that says how much pressure a fitting takes. A bigger K means a bigger loss.
- **Pressure drop:** the pressure that the flow loses when it goes through a part. The unit is the pascal (Pa).
- **Diameter:** the width of the inside of a pipe.
- **Reducer:** a fitting that makes a pipe narrower. A diffuser makes it wider.
- **Contraction and expansion:** a contraction is a change to a narrower pipe. An expansion is a change to a wider pipe.
- **Entrance and exit:** the places where the fluid goes into a pipe from a tank, and out of a pipe into a tank.
- **Darcy friction factor (fd):** a number with no unit that says how rough the pipe wall is for the flow. You give it to the functions that need it.
- **Cv and Kv:** two ratings of a valve. They say how much flow the valve passes at a set pressure drop. Cv uses US units. Kv uses metric units.
- **Density (rho):** the mass of the fluid in each cubic metre, in kg/m^3.
- **Viscosity (mu):** how thick the fluid is, in pascal seconds (Pa s). Honey has a high viscosity.
- **Reynolds number (Re):** a number with no unit that tells you if the flow is smooth or turbulent. It depends on speed, pipe size, density and viscosity.
- **Orifice plate:** a flat plate with a round hole that you fit in a pipe to measure flow.
- **Nozzle and venturi nozzle:** a smooth, shaped throat that you fit in a pipe to measure flow.
- **Taps:** the small holes in the pipe wall where you measure the pressure before and after a meter.
- **Discharge coefficient (C):** a number with no unit that says how much of the ideal flow really passes through a meter.
- **Expansibility factor (epsilon):** a number that corrects for a gas that gets thinner as its pressure falls. For a liquid, use 1.
- **Isentropic exponent (kappa):** a property of a gas that says how it heats and cools when you press it or let it expand.
- **Mass flow:** how many kilograms of fluid pass each second (kg/s).
- **Beta:** the hole or throat diameter divided by the pipe diameter.

### `cv_to_kv`

- **In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

- **Call:** `Math::RiceMath::FluidFittings::cv_to_kv(cv)`. Import it with `use Math::RiceMath::FluidFittings qw(cv_to_kv);`. The twin `cv_to_kv_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cv` | number | US gallons per minute at 1 psi | US flow coefficient | more than 0 |

- **Result:** A number. The metric flow coefficient Kv, in cubic metres per hour at 1 bar. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(cv_to_kv);
printf "cv_to_kv(10) = %.12g\n", cv_to_kv(10);
```

```text
cv_to_k(10, 0.05) = 133.562641589
```

- **Method:** Multiplies by a fixed unit factor.

### `kv_to_cv`

- **In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

- **Call:** `Math::RiceMath::FluidFittings::kv_to_cv(kv)`. Import it with `use Math::RiceMath::FluidFittings qw(kv_to_cv);`. The twin `kv_to_cv_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `kv` | number | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |

- **Result:** A number. The US flow coefficient Cv. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(kv_to_cv);
printf "kv_to_cv(10) = %.12g\n", kv_to_cv(10);
```

```text
kv_to_cv(10) = 11.5609922835
```

- **Method:** Divides by the same fixed unit factor.

### `k_to_kv`

- **In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

- **Call:** `Math::RiceMath::FluidFittings::k_to_kv(k, d)`. Import it with `use Math::RiceMath::FluidFittings qw(k_to_kv);`. The twin `k_to_kv_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | number | no unit | loss coefficient | more than 0 |
| `d` | number | metres | inside diameter of the pipe | more than 0 |

- **Result:** A number. The metric flow coefficient Kv. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(k_to_kv);
printf "k_to_kv(2, 0.1) = %.12g\n", k_to_kv(2, 0.1);
```

```text
k_to_kv(2, 0.1) = 282.743338823
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `kv_to_k`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `Math::RiceMath::FluidFittings::kv_to_k(kv, d)`. Import it with `use Math::RiceMath::FluidFittings qw(kv_to_k);`. The twin `kv_to_k_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `kv` | number | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |
| `d` | number | metres | inside diameter of the pipe | more than 0 |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(kv_to_k);
printf "kv_to_k(50, 0.1) = %.12g\n", kv_to_k(50, 0.1);
```

```text
kv_to_k(50, 0.1) = 63.9550365191
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `k_to_cv`

- **In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

- **Call:** `Math::RiceMath::FluidFittings::k_to_cv(k, d)`. Import it with `use Math::RiceMath::FluidFittings qw(k_to_cv);`. The twin `k_to_cv_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | number | no unit | loss coefficient | more than 0 |
| `d` | number | metres | inside diameter of the pipe | more than 0 |

- **Result:** A number. The US flow coefficient Cv. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(k_to_cv);
printf "k_to_cv(2, 0.1) = %.12g\n", k_to_cv(2, 0.1);
```

```text
k_to_cv(2, 0.1) = 326.879355836
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `cv_to_k`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `Math::RiceMath::FluidFittings::cv_to_k(cv, d)`. Import it with `use Math::RiceMath::FluidFittings qw(cv_to_k);`. The twin `cv_to_k_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cv` | number | US gallons per minute at 1 psi | US flow coefficient | more than 0 |
| `d` | number | metres | inside diameter of the pipe | more than 0 |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(cv_to_k);
printf "cv_to_k(50, 0.1) = %.12g\n", cv_to_k(50, 0.1);
```

```text
cv_to_k(50, 0.1) = 85.4800906171
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `change_k_basis`

- **In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

- **Call:** `Math::RiceMath::FluidFittings::change_k_basis(k1, d1, d2)`. Import it with `use Math::RiceMath::FluidFittings qw(change_k_basis);`. The twin `change_k_basis_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k1` | number | no unit | loss coefficient for the old pipe | 0 or more |
| `d1` | number | any one length unit | old pipe diameter | more than 0 |
| `d2` | number | same unit | new pipe diameter | more than 0 |

- **Result:** A number. The loss coefficient K for the new pipe (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: `k1` is below 0, a diameter is 0 or less, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(change_k_basis);
printf "change_k_basis(0.5, 0.05, 0.1) = %.12g\n", change_k_basis(0.5, 0.05, 0.1);
```

```text
change_k_basis(0.5, 0.05, 0.1) = 8
```

- **Method:** Multiplies K by the fourth power of the diameter ratio.

### `pressure_drop`

- **In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

- **Call:** `Math::RiceMath::FluidFittings::pressure_drop(k, rho, v)`. Import it with `use Math::RiceMath::FluidFittings qw(pressure_drop);`. The twin `pressure_drop_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | number | no unit | loss coefficient | 0 or more |
| `rho` | number | kg/m^3 | fluid density | more than 0 |
| `v` | number | m/s | fluid speed in the pipe | any finite number |

- **Result:** A number. The pressure drop in pascals (Pa). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: `k` is below 0, `rho` is 0 or less, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(pressure_drop);
printf "pressure_drop(2, 1000, 3) = %.12g\n", pressure_drop(2, 1000, 3);
```

```text
pressure_drop(2, 1000, 3) = 9000
```

- **Method:** Half of K times density times speed squared.

### `k_from_pressure_drop`

- **In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

- **Call:** `Math::RiceMath::FluidFittings::k_from_pressure_drop(dp, rho, v)`. Import it with `use Math::RiceMath::FluidFittings qw(k_from_pressure_drop);`. The twin `k_from_pressure_drop_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dp` | number | Pa | measured pressure drop | 0 or more |
| `rho` | number | kg/m^3 | fluid density | more than 0 |
| `v` | number | m/s | fluid speed | not 0 |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(k_from_pressure_drop);
printf "k_from_pressure_drop(9000, 1000, 3) = %.12g\n", k_from_pressure_drop(9000, 1000, 3);
```

```text
k_from_pressure_drop(9000, 1000, 3) = 2
```

- **Method:** Twice the pressure drop divided by density times speed squared.

### `expansion_sudden`

- **In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

- **Call:** `Math::RiceMath::FluidFittings::expansion_sudden(d1, d2)`. Import it with `use Math::RiceMath::FluidFittings qw(expansion_sudden);`. The twin `expansion_sudden_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | number | any one length unit | small pipe diameter | more than 0 |
| `d2` | number | same unit | large pipe diameter | more than 0 and not less than `d1` |

- **Result:** A number. The loss coefficient K (no unit), for the speed in the small pipe. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(expansion_sudden);
printf "expansion_sudden(0.05, 0.1) = %.12g\n", expansion_sudden(0.05, 0.1);
```

```text
expansion_sudden(0.05, 0.1) = 0.5625
```

- **Method:** Borda-Carnot momentum balance.

### `contraction_sudden`

- **In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

- **Call:** `Math::RiceMath::FluidFittings::contraction_sudden(d1, d2)`. Import it with `use Math::RiceMath::FluidFittings qw(contraction_sudden);`. The twin `contraction_sudden_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | number | any one length unit | large pipe diameter | more than 0 |
| `d2` | number | same unit | small pipe diameter | more than 0 and not more than `d1` |

- **Result:** A number. The loss coefficient K (no unit), for the speed in the small pipe. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(contraction_sudden);
printf "contraction_sudden(0.1, 0.05) = %.12g\n", contraction_sudden(0.1, 0.05);
```

```text
contraction_sudden(0.1, 0.05) = 0.495580478454
```

- **Method:** A curve fit of the loss against the diameter ratio.

### `contraction_rounded`

- **In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

- **Call:** `Math::RiceMath::FluidFittings::contraction_rounded(d1, d2, rc)`. Import it with `use Math::RiceMath::FluidFittings qw(contraction_rounded);`. The twin `contraction_rounded_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | number | any one length unit | large pipe diameter | more than 0 |
| `d2` | number | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `rc` | number | same unit | radius of the rounded edge | from 0 to `d2` |

- **Result:** A number. The loss coefficient K (no unit), for the speed in the small pipe. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(contraction_rounded);
printf "contraction_rounded(0.1, 0.05, 0.01) = %.12g\n", contraction_rounded(0.1, 0.05, 0.01);
```

```text
contraction_rounded(0.1, 0.05, 0.01) = 0.0876511145484
```

- **Method:** A curve fit against the diameter ratio and the edge radius.

### `contraction_conical`

- **In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

- **Call:** `Math::RiceMath::FluidFittings::contraction_conical(d1, d2, angle, fd)`. Import it with `use Math::RiceMath::FluidFittings qw(contraction_conical);`. The twin `contraction_conical_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | number | any one length unit | large pipe diameter | more than 0 |
| `d2` | number | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `angle` | number | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | number | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** A number. The loss coefficient K (no unit), for the speed in the small pipe. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(contraction_conical);
printf "contraction_conical(0.1, 0.05, 30, 0.02) = %.12g\n", contraction_conical(0.1, 0.05, 30, 0.02);
```

```text
contraction_conical(0.1, 0.05, 30, 0.02) = 0.0503002770155
```

- **Method:** A curve fit that uses the cone angle and the friction factor.

### `contraction_beveled`

- **In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

- **Call:** `Math::RiceMath::FluidFittings::contraction_beveled(d1, d2, l, angle)`. Import it with `use Math::RiceMath::FluidFittings qw(contraction_beveled);`. The twin `contraction_beveled_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | number | any one length unit | large pipe diameter | more than 0 |
| `d2` | number | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `l` | number | same unit | length of the bevel | 0 or more |
| `angle` | number | degrees | full angle of the bevel | more than 0 and below 180 |

- **Result:** A number. The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(contraction_beveled);
printf "contraction_beveled(0.1, 0.05, 0.02, 30) = %.12g\n", contraction_beveled(0.1, 0.05, 0.02, 30);
```

```text
contraction_beveled(0.1, 0.05, 0.02, 30) = 0.354312614043
```

- **Method:** A curve fit that uses the bevel length and angle.

### `diffuser_conical`

- **In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

- **Call:** `Math::RiceMath::FluidFittings::diffuser_conical(d1, d2, angle, fd)`. Import it with `use Math::RiceMath::FluidFittings qw(diffuser_conical);`. The twin `diffuser_conical_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | number | any one length unit | small pipe diameter | more than 0 |
| `d2` | number | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `angle` | number | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | number | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** A number. The loss coefficient K (no unit), for the speed in the small pipe. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(diffuser_conical);
printf "diffuser_conical(0.05, 0.1, 10, 0.02) = %.12g\n", diffuser_conical(0.05, 0.1, 10, 0.02);
```

```text
diffuser_conical(0.05, 0.1, 10, 0.02) = 0.092599211271
```

- **Method:** A curve fit with one branch for small angles and one for large angles.

### `diffuser_curved`

- **In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

- **Call:** `Math::RiceMath::FluidFittings::diffuser_curved(d1, d2, l)`. Import it with `use Math::RiceMath::FluidFittings qw(diffuser_curved);`. The twin `diffuser_curved_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | number | any one length unit | small pipe diameter | more than 0 |
| `d2` | number | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `l` | number | same unit | length of the widening | 0 or more |

- **Result:** A number. The loss coefficient K (no unit), for the speed in the small pipe. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(diffuser_curved);
printf "diffuser_curved(0.05, 0.1, 0.3) = %.12g\n", diffuser_curved(0.05, 0.1, 0.3);
```

```text
diffuser_curved(0.05, 0.1, 0.3) = 0.717283125
```

- **Method:** A curve fit against the diameter ratio and the length.

### `diffuser_pipe_reducer`

- **In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

- **Call:** `Math::RiceMath::FluidFittings::diffuser_pipe_reducer(d1, d2, l, fd1, fd2)`. Import it with `use Math::RiceMath::FluidFittings qw(diffuser_pipe_reducer);`. The twin `diffuser_pipe_reducer_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | number | any one length unit | small pipe diameter | more than 0 |
| `d2` | number | same unit | large pipe diameter | more than `d1` |
| `l` | number | same unit | length of the reducer | more than 0 |
| `fd1` | number | no unit | Darcy friction factor at the small end | 0 or more |
| `fd2` | number | no unit | Darcy friction factor at the large end | 0 or more |

- **Result:** A number. The loss coefficient K (no unit), for the speed in the small pipe. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(diffuser_pipe_reducer);
printf "diffuser_pipe_reducer(0.05, 0.1, 0.3, 0.02, 0.02) = %.12g\n", diffuser_pipe_reducer(0.05, 0.1, 0.3, 0.02, 0.02);
```

```text
diffuser_pipe_reducer(0.05, 0.1, 0.3, 0.02, 0.02) = 0.0338363909227
```

- **Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

### `entrance_sharp`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

- **Call:** `Math::RiceMath::FluidFittings::entrance_sharp()`. Import it with `use Math::RiceMath::FluidFittings qw(entrance_sharp);`. The twin `entrance_sharp_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

This function takes no input.

- **Result:** A number. The loss coefficient K (no unit). It is 0.57. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: It does not fail. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(entrance_sharp);
printf "entrance_sharp() = %.12g\n", entrance_sharp();
```

```text
entrance_sharp() = 0.57
```

- **Method:** Returns the fixed value for a sharp-edged entrance.

### `entrance_rounded`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

- **Call:** `Math::RiceMath::FluidFittings::entrance_rounded(d, rc)`. Import it with `use Math::RiceMath::FluidFittings qw(entrance_rounded);`. The twin `entrance_rounded_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `rc` | number | same unit | radius of the rounded edge | 0 or more; a radius larger than `d` gives the value 0.03 |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: `d` is 0 or less, `rc` is below 0, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(entrance_rounded);
printf "entrance_rounded(0.1, 0.02) = %.12g\n", entrance_rounded(0.1, 0.02);
```

```text
entrance_rounded(0.1, 0.02) = 0.114619668651
```

- **Method:** A curve fit against the radius divided by the diameter.

### `entrance_angled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

- **Call:** `Math::RiceMath::FluidFittings::entrance_angled(angle)`. Import it with `use Math::RiceMath::FluidFittings qw(entrance_angled);`. The twin `entrance_angled_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `angle` | number | degrees | angle of the cut | more than 0 and up to 90 |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: `angle` is 0 or less, above 90, or not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(entrance_angled);
printf "entrance_angled(30) = %.12g\n", entrance_angled(30);
```

```text
entrance_angled(30) = 0.979807621135
```

- **Method:** A formula that uses the cosine of the angle.

### `entrance_beveled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

- **Call:** `Math::RiceMath::FluidFittings::entrance_beveled(d, l, angle)`. Import it with `use Math::RiceMath::FluidFittings qw(entrance_beveled);`. The twin `entrance_beveled_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `l` | number | same unit | length of the bevel | 0 or more |
| `angle` | number | degrees | angle of the bevel | from 0 to 90 |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(entrance_beveled);
printf "entrance_beveled(0.1, 0.02, 30) = %.12g\n", entrance_beveled(0.1, 0.02, 30);
```

```text
entrance_beveled(0.1, 0.02, 30) = 0.320961655274
```

- **Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

### `entrance_beveled_orifice`

- **In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

- **Call:** `Math::RiceMath::FluidFittings::entrance_beveled_orifice(d, d_o, l, angle)`. Import it with `use Math::RiceMath::FluidFittings qw(entrance_beveled_orifice);`. The twin `entrance_beveled_orifice_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `d_o` | number | same unit | hole diameter | more than 0 and not more than `d` |
| `l` | number | same unit | length of the bevel | 0 or more |
| `angle` | number | degrees | angle of the bevel | from 0 to 90 |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(entrance_beveled_orifice);
printf "entrance_beveled_orifice(0.1, 0.05, 0.02, 30) = %.12g\n", entrance_beveled_orifice(0.1, 0.05, 0.02, 30);
```

```text
entrance_beveled_orifice(0.1, 0.05, 0.02, 30) = 1.56788182712
```

- **Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

### `entrance_distance`

- **In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

- **Call:** `Math::RiceMath::FluidFittings::entrance_distance(d, t)`. Import it with `use Math::RiceMath::FluidFittings qw(entrance_distance);`. The twin `entrance_distance_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `t` | number | same unit | distance that the pipe sticks into the tank | 0 or more |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: `d` is 0 or less, `t` is below 0, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(entrance_distance);
printf "entrance_distance(0.1, 0.01) = %.12g\n", entrance_distance(0.1, 0.01);
```

```text
entrance_distance(0.1, 0.01) = 0.57
```

- **Method:** A curve fit against the distance divided by the diameter.

### `exit_normal`

- **In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

- **Call:** `Math::RiceMath::FluidFittings::exit_normal()`. Import it with `use Math::RiceMath::FluidFittings qw(exit_normal);`. The twin `exit_normal_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

This function takes no input.

- **Result:** A number. The loss coefficient K (no unit). It is 1. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: It does not fail. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(exit_normal);
printf "exit_normal() = %.12g\n", exit_normal();
```

```text
exit_normal() = 1
```

- **Method:** Returns the fixed value for an exit into a large space.

### `bend_rounded`

- **In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

- **Call:** `Math::RiceMath::FluidFittings::bend_rounded(d, rc, angle, fd)`. Import it with `use Math::RiceMath::FluidFittings qw(bend_rounded);`. The twin `bend_rounded_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `rc` | number | same unit | radius of the bend | more than 0 |
| `angle` | number | degrees | turn angle of the bend | more than 0 and up to 180 |
| `fd` | number | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(bend_rounded);
printf "bend_rounded(0.1, 0.15, 90, 0.02) = %.12g\n", bend_rounded(0.1, 0.15, 90, 0.02);
```

```text
bend_rounded(0.1, 0.15, 90, 0.02) = 0.242591880944
```

- **Method:** A curve fit that uses the radius, the angle and the friction factor.

### `bend_miter`

- **In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

- **Call:** `Math::RiceMath::FluidFittings::bend_miter(angle)`. Import it with `use Math::RiceMath::FluidFittings qw(bend_miter);`. The twin `bend_miter_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `angle` | number | degrees | turn angle of the bend | more than 0 and up to 180 |

- **Result:** A number. The loss coefficient K (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: `angle` is outside its range or not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(bend_miter);
printf "bend_miter(90) = %.12g\n", bend_miter(90);
```

```text
bend_miter(90) = 1.20208152802
```

- **Method:** A curve fit against the angle.

### `orifice_coefficient`

- **In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

- **Call:** `Math::RiceMath::FluidFittings::orifice_coefficient(d, d_o, re_d, taps)`. Import it with `use Math::RiceMath::FluidFittings qw(orifice_coefficient);`. The twin `orifice_coefficient_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | metres | pipe diameter | more than 0 |
| `d_o` | number | metres | hole diameter | more than 0 and less than `d` |
| `re_d` | number | no unit | Reynolds number of the pipe flow | more than 0 |
| `taps` | integer code | none | where the pressure taps are | 0 (corner), 1 (flange) or 2 (D and D/2) |

- **Result:** A number. The discharge coefficient (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(orifice_coefficient);
printf "orifice_coefficient(0.1, 0.05, 100000, 0) = %.12g\n", orifice_coefficient(0.1, 0.05, 100000, 0);
```

```text
orifice_coefficient(0.1, 0.05, 100000, 0) = 0.606873163265
```

- **Method:** The Reader-Harris/Gallagher equation of ISO 5167-2.

### `orifice_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `Math::RiceMath::FluidFittings::orifice_expansibility(d, d_o, p1, p2, kappa)`. Import it with `use Math::RiceMath::FluidFittings qw(orifice_expansibility);`. The twin `orifice_expansibility_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `d_o` | number | same unit | hole diameter | more than 0 and not more than `d` |
| `p1` | number | any one pressure unit | pressure before the plate | more than 0 |
| `p2` | number | same unit | pressure after the plate | more than 0 and not more than `p1` |
| `kappa` | number | no unit | isentropic exponent of the gas | more than 0 |

- **Result:** A number. The expansibility factor (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(orifice_expansibility);
printf "orifice_expansibility(0.1, 0.05, 200000, 190000, 1.4) = %.12g\n", orifice_expansibility(0.1, 0.05, 200000, 190000, 1.4);
```

```text
orifice_expansibility(0.1, 0.05, 200000, 190000, 1.4) = 0.986666478739
```

- **Method:** The formula of ISO 5167-2.

### `orifice_pressure_loss`

- **In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

- **Call:** `Math::RiceMath::FluidFittings::orifice_pressure_loss(d, d_o, c, dp)`. Import it with `use Math::RiceMath::FluidFittings qw(orifice_pressure_loss);`. The twin `orifice_pressure_loss_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | metres | pipe diameter | more than 0 |
| `d_o` | number | metres | hole diameter | more than 0 and not more than `d` |
| `c` | number | no unit | discharge coefficient | more than 0 |
| `dp` | number | Pa | measured pressure difference | 0 or more |

- **Result:** A number. The permanent pressure loss in pascals (Pa). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(orifice_pressure_loss);
printf "orifice_pressure_loss(0.1, 0.05, 0.6, 5000) = %.12g\n", orifice_pressure_loss(0.1, 0.05, 0.6, 5000);
```

```text
orifice_pressure_loss(0.1, 0.05, 0.6, 5000) = 3672.32656462
```

- **Method:** The formula of ISO 5167-2.

### `orifice_loss_coefficient`

- **In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

- **Call:** `Math::RiceMath::FluidFittings::orifice_loss_coefficient(d, d_o, c)`. Import it with `use Math::RiceMath::FluidFittings qw(orifice_loss_coefficient);`. The twin `orifice_loss_coefficient_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `d_o` | number | same unit | hole diameter | more than 0 and not more than `d` |
| `c` | number | no unit | discharge coefficient | more than 0 |

- **Result:** A number. The loss coefficient K (no unit), for the speed in the pipe. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(orifice_loss_coefficient);
printf "orifice_loss_coefficient(0.1, 0.05, 0.6) = %.12g\n", orifice_loss_coefficient(0.1, 0.05, 0.6);
```

```text
orifice_loss_coefficient(0.1, 0.05, 0.6) = 30.6027213718
```

- **Method:** The formula of ISO 5167-2.

### `orifice_quarter_circle_coefficient`

- **In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

- **Call:** `Math::RiceMath::FluidFittings::orifice_quarter_circle_coefficient(d, d_o)`. Import it with `use Math::RiceMath::FluidFittings qw(orifice_quarter_circle_coefficient);`. The twin `orifice_quarter_circle_coefficient_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | metres | pipe diameter | more than 0 |
| `d_o` | number | metres | hole diameter | more than 0 and less than `d` |

- **Result:** A number. The discharge coefficient (no unit). The function does not check the range of use. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(orifice_quarter_circle_coefficient);
printf "orifice_quarter_circle_coefficient(0.1, 0.05) = %.12g\n", orifice_quarter_circle_coefficient(0.1, 0.05);
```

```text
orifice_quarter_circle_coefficient(0.1, 0.05) = 0.801835
```

- **Method:** A fit against the diameter ratio, as in ISO 15377.

### `orifice_coefficient_from_loss`

- **In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

- **Call:** `Math::RiceMath::FluidFittings::orifice_coefficient_from_loss(d, d_o, k)`. Import it with `use Math::RiceMath::FluidFittings qw(orifice_coefficient_from_loss);`. The twin `orifice_coefficient_from_loss_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `d_o` | number | same unit | hole diameter | more than 0 and less than `d` |
| `k` | number | no unit | loss coefficient | more than 0 |

- **Result:** A number. The discharge coefficient (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(orifice_coefficient_from_loss);
printf "orifice_coefficient_from_loss(0.1, 0.05, 10) = %.12g\n", orifice_coefficient_from_loss(0.1, 0.05, 10);
```

```text
orifice_coefficient_from_loss(0.1, 0.05, 10) = 0.958572464614
```

- **Method:** Solves the loss formula of the orifice for the coefficient.

### `isa_1932_nozzle_coefficient`

- **In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `Math::RiceMath::FluidFittings::isa_1932_nozzle_coefficient(d, d_o, re_d)`. Import it with `use Math::RiceMath::FluidFittings qw(isa_1932_nozzle_coefficient);`. The twin `isa_1932_nozzle_coefficient_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `d_o` | number | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | number | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** A number. The discharge coefficient (no unit). The function does not check the range of use of the standard. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(isa_1932_nozzle_coefficient);
printf "isa_1932_nozzle_coefficient(0.1, 0.05, 100000) = %.12g\n", isa_1932_nozzle_coefficient(0.1, 0.05, 100000);
```

```text
isa_1932_nozzle_coefficient(0.1, 0.05, 100000) = 0.973255060188
```

- **Method:** The equation of ISO 5167-3.

### `long_radius_nozzle_coefficient`

- **In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `Math::RiceMath::FluidFittings::long_radius_nozzle_coefficient(d, d_o, re_d)`. Import it with `use Math::RiceMath::FluidFittings qw(long_radius_nozzle_coefficient);`. The twin `long_radius_nozzle_coefficient_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `d_o` | number | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | number | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** A number. The discharge coefficient (no unit). The function does not check the range of use of the standard. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(long_radius_nozzle_coefficient);
printf "long_radius_nozzle_coefficient(0.1, 0.05, 100000) = %.12g\n", long_radius_nozzle_coefficient(0.1, 0.05, 100000);
```

```text
long_radius_nozzle_coefficient(0.1, 0.05, 100000) = 0.981898476107
```

- **Method:** The equation of ISO 5167-3.

### `venturi_nozzle_coefficient`

- **In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

- **Call:** `Math::RiceMath::FluidFittings::venturi_nozzle_coefficient(d, d_o)`. Import it with `use Math::RiceMath::FluidFittings qw(venturi_nozzle_coefficient);`. The twin `venturi_nozzle_coefficient_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `d_o` | number | same unit | throat diameter | more than 0 and less than `d` |

- **Result:** A number. The discharge coefficient (no unit). The function does not check the range of use of the standard. It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(venturi_nozzle_coefficient);
printf "venturi_nozzle_coefficient(0.1, 0.05) = %.12g\n", venturi_nozzle_coefficient(0.1, 0.05);
```

```text
venturi_nozzle_coefficient(0.1, 0.05) = 0.97713794193
```

- **Method:** The equation of ISO 5167-3.

### `nozzle_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `Math::RiceMath::FluidFittings::nozzle_expansibility(d, d_o, p1, p2, kappa)`. Import it with `use Math::RiceMath::FluidFittings qw(nozzle_expansibility);`. The twin `nozzle_expansibility_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | any one length unit | pipe diameter | more than 0 |
| `d_o` | number | same unit | throat diameter | more than 0 and less than `d` |
| `p1` | number | any one pressure unit | pressure before the nozzle | more than 0 |
| `p2` | number | same unit | pressure after the nozzle | more than 0 and not more than `p1` |
| `kappa` | number | no unit | isentropic exponent of the gas | more than 1 |

- **Result:** A number. The expansibility factor (no unit). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(nozzle_expansibility);
printf "nozzle_expansibility(0.1, 0.05, 200000, 190000, 1.4) = %.12g\n", nozzle_expansibility(0.1, 0.05, 200000, 190000, 1.4);
```

```text
nozzle_expansibility(0.1, 0.05, 200000, 190000, 1.4) = 0.970563399218
```

- **Method:** The formula of ISO 5167-3.

### `mass_flow`

- **In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

- **Call:** `Math::RiceMath::FluidFittings::mass_flow(meter, d, d_o, dp, rho, mu, epsilon)`. Import it with `use Math::RiceMath::FluidFittings qw(mass_flow);`. The twin `mass_flow_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `meter` | integer code | none | the kind of meter | 0, 1 or 2 (orifice: corner, flange, D and D/2 taps), 3 (ISA 1932 nozzle), 4 (long radius nozzle) or 5 (venturi nozzle) |
| `d` | number | metres | pipe diameter | more than 0 |
| `d_o` | number | metres | throat or hole diameter | more than 0 and less than `d` |
| `dp` | number | Pa | measured pressure difference | more than 0 |
| `rho` | number | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | number | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | number | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** A number. The mass flow in kilograms per second (kg/s). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoConvergence`: the repeated solution does not settle in 100 steps. Check that the inputs describe a real flow.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(mass_flow);
printf "mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1) = %.12g\n", mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1);
```

```text
mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1) = 0.564363239934
```

- **Method:** Repeats a guess of the flow until the discharge coefficient and the flow agree.

### `differential_pressure`

- **In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

- **Call:** `Math::RiceMath::FluidFittings::differential_pressure(meter, d, d_o, qm, rho, mu, epsilon)`. Import it with `use Math::RiceMath::FluidFittings qw(differential_pressure);`. The twin `differential_pressure_f32` takes `float32` inputs, computes in `float32` and returns that value.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `meter` | integer code | none | the kind of meter | 0, 1 or 2 (orifice: corner, flange, D and D/2 taps), 3 (ISA 1932 nozzle), 4 (long radius nozzle) or 5 (venturi nozzle) |
| `d` | number | metres | pipe diameter | more than 0 |
| `d_o` | number | metres | throat or hole diameter | more than 0 and less than `d` |
| `qm` | number | kg/s | mass flow | more than 0 |
| `rho` | number | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | number | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | number | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** A number. The pressure difference in pascals (Pa). It is one Perl number.
- **Errors:**

- `Math::RiceMath::FluidFittings::Error::InvalidInput`: An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails. Correct the input that the `field` method gives.
- `Math::RiceMath::FluidFittings::Error::NoValue`: the result is not finite in the chosen precision. Use inputs in a smaller range.

- **Example:**

```perl
use Math::RiceMath::FluidFittings qw(differential_pressure);
printf "differential_pressure(0, 0.1, 0.05, 0.5, 1000, 0.001, 1) = %.12g\n", differential_pressure(0, 0.1, 0.05, 0.5, 1000, 0.001, 1);
```

```text
differential_pressure(0, 0.1, 0.05, 0.5, 1000, 0.001, 1) = 78.0883159661
```

- **Method:** Solves the meter flow equation directly for the pressure difference.

## Uncertain inputs

Every in-scope function accepts a record `{ value => ..., std_dev => ... }` in place of a number, in the same argument order as the plain call. You can mix records and plain numbers. A call with at least one record returns a hash reference with the keys `value`, `std_dev`, `gradient` (one number for each real input, in the argument order) and `near_limit` (the name of the input that is near a limit, or `undef`). The `_f32` twins do not accept records. The `meter` and `taps` arguments stay plain integers. The Rust core does the work through the C library, so Perl has no formula code.

### Plain and measured calls side by side

Both calls below take the same inputs in the same order. The `std_dev` of a record is in the unit of its value. For a temperature, give a standard deviation as a temperature difference. The plain call does not change: its signature, result and errors are the same as before. The library treats the inputs as independent. An input that is a plain number adds no variance.

```perl
use Math::RiceMath::FluidFittings qw(change_k_basis);
my $plain = change_k_basis( 0.5, 0.025, 0.05 );
my $r     = change_k_basis( { value => 0.5, std_dev => 0.05 },
    { value => 0.025, std_dev => 0.0005 }, 0.05 );
printf "plain = %.10g\n",  $plain;
printf "value = %.10g\n",  $r->{value};
printf "equal = %s\n",     $plain == $r->{value} ? 'true' : 'false';
printf "std_dev = %.4g\n", $r->{std_dev};
printf "gradient = %s\n",  join q{ }, map { sprintf '%.10g', $_ } @{ $r->{gradient} };
```

```text
plain = 8
value = 8
equal = true
std_dev = 1.024
gradient = 16 -1280 640
```

### Correlated inputs

When two inputs are not independent, use the gradient `g`, the deviations `u` in the unit of each input and the correlation `r` yourself. The variance is the sum over all pairs of `g[i] * u[i] * r[i][j] * g[j] * u[j]`. Here `d1` and `d2` move together (`r = 1`), so their effects cancel:

```perl
use Math::RiceMath::FluidFittings qw(change_k_basis);
my @u = ( 0.05, 0.0005, 0.001 );
my $c = change_k_basis( { value => 0.5, std_dev => $u[0] },
    { value => 0.025, std_dev => $u[1] }, { value => 0.05, std_dev => $u[2] } );
my @t = map { $c->{gradient}[$_] * $u[$_] } 0 .. 2;
printf "std_dev = %.4g\n", sqrt( $t[0]**2 + ( $t[1] + $t[2] )**2 );
```

```text
std_dev = 0.8
```

A negative, infinite or NaN `std_dev` raises `InvalidInput` with the field `std_dev`. A blessed Uncertain object raises an error, because it would lose the correlation. A value that is within two standard deviations of an input limit gives the full result and a `carp` warning with `near_limit` and the input name. A result that cannot be found because of a nearby jump raises an error, because each Perl function has one output (the core error kind is `NoValue`).

## Errors

- A failed call throws an object. Catch it with `eval`, copy `$@` at once, and test it with `->isa` before you call its methods.
- A wrong number of arguments throws a plain Carp message, not an object.
- Every native error class is a subclass of `Math::RiceMath::FluidFittings::Error`. Stringifying an error gives its message.

```text
my $ok = eval { k_to_kv( -1, 0.1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::FluidFittings::Error::InvalidInput') ) {
        print $error->field, "\n";
    }
}
```

| Subclass (after `Error::`) | Meaning |
| --- | --- |
| `InvalidInput` | An input is outside its range. |
| `NoValue` | The result is not finite in the chosen precision. |
| `NoConvergence` | The flow iteration did not settle. |
| `NullPointer` | A required native pointer is null. |
| `Panic` | The native call panicked. |
| `UnknownError` | An unknown native status. |
| `LibraryNotFound` | The shared library file was not found. |

Fields (methods) of an error object:

- `status`: the status number.
- `kind` and `kind_name`: the kind of error, as a number and as a name.
- `position`: the place of the bad input, from zero. It is `undef` when no input is meant.
- `field`: the name of the bad input.
- `reason`: why the input is bad.
- `message`: the full text.
- `expected`, `found`, `index`, `expected_value`, `found_value`: extra detail. Each is `undef` when the call gives none.

Each call owns its detail, so a later call does not change an earlier error. `LibraryNotFound` has a `message` with the path, and no other detail.

## Number types

- Each function has two forms. The plain name (for example `cv_to_kv`) computes in `float64` (double precision).
- The name with `_f32` (for example `cv_to_kv_f32`) takes `float32` inputs, computes in single precision and returns that value as a Perl number. Single precision uses less memory and has fewer digits.
- Perl holds the result as a normal number (a scalar).
- Selectors (`taps` and `meter`) are whole numbers in both forms. `taps`: 0 corner, 1 flange, 2 D and D/2. `meter`: 0 orifice with corner taps, 1 orifice with flange taps, 2 orifice with D and D/2 taps, 3 ISA 1932 nozzle, 4 long radius nozzle, 5 venturi nozzle.
- The results have the same bits as the Rust results, because the module calls the same code.
- The variable `$Math::RiceMath::FluidFittings::VERSION` holds the version of the module.

## Accuracy

The checks compare each function with a slow, exact calculation that uses 60 digits (mpmath). A second check uses 100 digits. The checks hold 2,905 rows for `float64` and 2,857 rows for `float32`. 445 rows of each type test an error.

The largest error is 27.98 for `float64` and 17.93 for `float32`. The unit is machine epsilon times the size of the result, not percent. Machine epsilon is the smallest step between two numbers that the computer can tell apart. Each function has its own bound. The [validation report](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/validation-report.json) lists the largest error of each function.

These numbers show how well the code matches the formulas. They do not show how well a formula matches a real pipe.

The Perl module returns the same bits as the Rust code, so these numbers hold for Perl.

Not in this language: batch_kernel, change_k_basis_batch, expansion_sudden_batch, k_from_pressure_drop_batch, pressure_drop_batch

The batch functions are in the Rust library only.

## Release notes

Newest first. These notes list what a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/CHANGELOG.md).

### Unreleased

- The Perl module is on CPAN. Install it with `cpanm Math::RiceMath::FluidFittings`, or build the C library from a checkout.
- This page has a section for each function.

### 0.1.1

- The C library (`capi/`) has every function in `float64` and `float32`. The Perl module calls it. You build it from a checkout.
- The Rust crate `ricemath-fluid-fittings` 0.1.1 is on crates.io (2026-12-08).

### 0.1.0

- First release of the Rust crate (2026-12-08). It has 32 functions, each in `float64` and `float32`.

## Help

To report a problem or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-fluid-fittings/issues).

## Technical notes

These notes are for people who work on the Perl module.

- The module uses FFI::Platypus 2.00 or later to call the shared C library from `capi/`. There is no Perl formula code and no compiled Perl extension. See [the C API](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md).
- Domain checks come from the Rust core. The caller must keep each input inside the range of its formula.
- Run `tools/gate.sh` from the root of the repository. Its Perl steps are: `perl -c` on the modules, tests, scripts and `Makefile.PL`, then `podchecker`; `perlcritic` at severity 3 with `perl/.perlcriticrc`; `perltidy --profile=perl/.perltidyrc -st` compared with each file; build of the release C library; then `prove -I perl/lib -r perl/t`.
- The gate skips optional tools when they are absent. It skips the Perl tests with a reason when FFI::Platypus or Test2::V0 is missing. A full gate ends in `GATE GREEN`.
- A lint exception has the form `## no critic (Policy::Name) -- reason`. It must name a policy and give the reason.
- `perl/t/10-replay.t` replays the fixtures against the Rust result bits and error details.
- `perl/t/20-docs.t` checks every exported name, the quick start program and its output, and every function example on this page: it runs the example and compares its output with the text block after it.
- `perl/t/21-dist.t` copies the distribution to a temporary folder and runs `perl Makefile.PL`, `make distcheck` and `make dist`. It skips with a reason when `make` is missing. Nothing goes to CPAN.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
