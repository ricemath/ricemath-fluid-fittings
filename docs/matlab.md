# ricemath.fluidfittings, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. A pipe is not always straight and smooth. It has bends, valves, and places where it gets wider or narrower. Each of these parts takes some pressure away from the flow. This library tells you how much. A plant designer, a plumber or a student uses it to choose a pump or a pipe size. For example, you have a bend with a known turn angle and radius, and you want to know how much pressure it takes. You call `bend_rounded` with the pipe size, the radius and the angle, and it gives you a number that you use in your pressure sum. The library also helps you read a flow meter. You give it the pressure difference that the meter shows, and it gives you the flow.

In MATLAB and Octave you call each function as `ricemath.fluidfittings.<name>(...)`. A function takes numbers or arrays of numbers. It returns an array of numbers.

## Install

The package is not in a package registry. You build it from a checkout of the repository.
You need a Rust toolchain, a C compiler, and Octave 8 or later or MATLAB (the build uses the `-R2018a` API).
The commands are for Linux. Other platforms need their own C library file name and linker options.
The Octave package is a local binary package. Build it for the Octave version and the operating system that will use it.

### Build for Octave

First run the build commands from the checkout root:


```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-fittings-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidfittings_mex.mex
```

In Octave, use these commands to use the checkout and build the package:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_fluidfittings_mex'));
pkg('install', '-local', archive);
```

In a fresh Octave session, load the installed package:

```octave
pkg load ricemath-fluidfittings
ricemath.fluidfittings.version()
```

`build_pkg(out_dir, mex_file)` stages the wrapper, namespace, gateway sources,
MEX binary, DESCRIPTION, generated INDEX and both licences below `out_dir`.
It writes `ricemath-fluidfittings-0.1.2.tar.gz` there and removes its staging folder.
Choose an output directory outside the checkout. The tarball includes `COPYING`
(the MIT licence) as required by Octave, plus `LICENSE-MIT` and `LICENSE-APACHE`.
The INDEX comes from `python3 -I tools/matlab/gen_mex.py --list`.

### Build for MATLAB


Build the Rust C library as for Octave. On Linux, in MATLAB from the checkout root:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_fittings_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidfittings_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Other platforms need their native C library filename and linker options.
The Octave package is for Octave only. The tests of this repository run in Octave.

### Import line

- In Octave, run `pkg load ricemath-fluidfittings`. Then call `ricemath.fluidfittings.<name>(...)`.
- In MATLAB, run `addpath('matlab/src', 'matlab/generated', 'target/matlab')` once. Then call the same names.

### What differs between MATLAB and Octave

- Octave installs the package with `pkg install`. MATLAB uses `addpath`.
- The MEX file is built with `mkoctfile --mex` in Octave and with `mex` in MATLAB.
- Errors from array sizes that do not fit come from the host. Their identifiers can differ between MATLAB and Octave.
- The tests of this repository run in Octave only.

## Quick start

Run this program from the checkout root, after you set the paths above.
It gets results, and it shows an error with the two-output form.
Run it with `eval(fileread('matlab/examples/example.m'))`.
`matlab/tests/test_docs.m` checks the script and its printed output.


```matlab
% Typical fitting and meter calls, including the two-output error form.
% Copyright (c) 2026 Kevin J. Rice
fprintf('cv_to_k(10, 0.05) = %.12g\n', ricemath.fluidfittings.cv_to_k(10, 0.05));
k = ricemath.fluidfittings.expansion_sudden(0.05, 0.1);
fprintf('expansion_sudden(0.05, 0.1) = %.12g\n', k);
fprintf('pressure_drop = %.12g Pa\n', ricemath.fluidfittings.pressure_drop(k, 1000, 2));
fprintf('orifice_coefficient = %.12g\n', ...
        ricemath.fluidfittings.orifice_coefficient(0.1, 0.05, 1e5, 0));
fprintf('mass_flow = %.12g kg/s\n', ...
        ricemath.fluidfittings.mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1));
[result, fault] = ricemath.fluidfittings.k_to_cv(-1, 0.1);
fprintf('k_to_cv(-1, 0.1): status=%.12g kind=%s field=%s\n', ...
        fault.status, fault.kind_name, fault.field);
fprintf('reason=%s\n', fault.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
cv_to_k(10, 0.05) = 133.562641589
expansion_sudden(0.05, 0.1) = 0.5625
pressure_drop = 1125 Pa
orifice_coefficient = 0.606873163265
mass_flow = 0.564363239934 kg/s
k_to_cv(-1, 0.1): status=257 kind=invalid_input field=k
reason=must be finite and greater than 0
```

This second program catches an error with `try` and `catch`:

<!-- example-check -->
```matlab
try
    ricemath.fluidfittings.k_to_cv(-1, 0.1);
catch fault
    fprintf('%s\n', fault.identifier);
end
```
```text
ricemath:fluidfittings:invalid_input
```

## Functions

Every function has its own section below. The table is an index.
Use SI units for meter and valve calls: metres, Pa, kg/m³, Pa s, kg/s. Angles are in degrees. Fitting lengths use one common unit.
Use `ricemath.fluidfittings.functions()` to get the names as a cell column. Use `ricemath.fluidfittings.version()` to get the version as text.

| Function | Call | What it gives |
|---|---|---|
| [`cv_to_kv`](#cv_to_kv) | `ricemath.fluidfittings.cv_to_kv(cv)` | The metric flow coefficient Kv, in cubic metres per hour at 1 bar. Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| [`kv_to_cv`](#kv_to_cv) | `ricemath.fluidfittings.kv_to_cv(kv)` | The US flow coefficient Cv. Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| [`k_to_kv`](#k_to_kv) | `ricemath.fluidfittings.k_to_kv(k, d)` | The metric flow coefficient Kv. Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| [`kv_to_k`](#kv_to_k) | `ricemath.fluidfittings.kv_to_k(kv, d)` | The loss coefficient K (no unit). Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| [`k_to_cv`](#k_to_cv) | `ricemath.fluidfittings.k_to_cv(k, d)` | The US flow coefficient Cv. |
| [`cv_to_k`](#cv_to_k) | `ricemath.fluidfittings.cv_to_k(cv, d)` | The loss coefficient K (no unit). |
| [`change_k_basis`](#change_k_basis) | `ricemath.fluidfittings.change_k_basis(k1, d1, d2)` | The loss coefficient K for the new pipe (no unit). |
| [`pressure_drop`](#pressure_drop) | `ricemath.fluidfittings.pressure_drop(k, rho, v)` | The pressure drop in pascals (Pa). |
| [`k_from_pressure_drop`](#k_from_pressure_drop) | `ricemath.fluidfittings.k_from_pressure_drop(dp, rho, v)` | The loss coefficient K (no unit). |
| [`expansion_sudden`](#expansion_sudden) | `ricemath.fluidfittings.expansion_sudden(d1, d2)` | The loss coefficient K (no unit), for the speed in the small pipe. |
| [`entrance_sharp`](#entrance_sharp) | `ricemath.fluidfittings.entrance_sharp()` | The loss coefficient K (no unit). |
| [`exit_normal`](#exit_normal) | `ricemath.fluidfittings.exit_normal()` | The loss coefficient K (no unit). |
| [`entrance_rounded`](#entrance_rounded) | `ricemath.fluidfittings.entrance_rounded(d, rc)` | The loss coefficient K (no unit). |
| [`entrance_angled`](#entrance_angled) | `ricemath.fluidfittings.entrance_angled(angle)` | The loss coefficient K (no unit). |
| [`entrance_beveled`](#entrance_beveled) | `ricemath.fluidfittings.entrance_beveled(d, l, angle)` | The loss coefficient K (no unit). |
| [`entrance_distance`](#entrance_distance) | `ricemath.fluidfittings.entrance_distance(d, t)` | The loss coefficient K (no unit). |
| [`contraction_sudden`](#contraction_sudden) | `ricemath.fluidfittings.contraction_sudden(d1, d2)` | The loss coefficient K (no unit), for the speed in the small pipe. |
| [`contraction_rounded`](#contraction_rounded) | `ricemath.fluidfittings.contraction_rounded(d1, d2, rc)` | The loss coefficient K (no unit), for the speed in the small pipe. |
| [`contraction_conical`](#contraction_conical) | `ricemath.fluidfittings.contraction_conical(d1, d2, angle, fd)` | The loss coefficient K (no unit), for the speed in the small pipe. |
| [`diffuser_conical`](#diffuser_conical) | `ricemath.fluidfittings.diffuser_conical(d1, d2, angle, fd)` | The loss coefficient K (no unit), for the speed in the small pipe. |
| [`bend_rounded`](#bend_rounded) | `ricemath.fluidfittings.bend_rounded(d, rc, angle, fd)` | The loss coefficient K (no unit). |
| [`bend_miter`](#bend_miter) | `ricemath.fluidfittings.bend_miter(angle)` | The loss coefficient K (no unit). |
| [`orifice_expansibility`](#orifice_expansibility) | `ricemath.fluidfittings.orifice_expansibility(d, d_o, p1, p2, kappa)` | The expansibility factor (no unit). |
| [`orifice_pressure_loss`](#orifice_pressure_loss) | `ricemath.fluidfittings.orifice_pressure_loss(d, d_o, c, dp)` | The permanent pressure loss in pascals (Pa). |
| [`orifice_loss_coefficient`](#orifice_loss_coefficient) | `ricemath.fluidfittings.orifice_loss_coefficient(d, d_o, c)` | The loss coefficient K (no unit), for the speed in the pipe. |
| [`isa_1932_nozzle_coefficient`](#isa_1932_nozzle_coefficient) | `ricemath.fluidfittings.isa_1932_nozzle_coefficient(d, d_o, re_d)` | The discharge coefficient (no unit). Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| [`long_radius_nozzle_coefficient`](#long_radius_nozzle_coefficient) | `ricemath.fluidfittings.long_radius_nozzle_coefficient(d, d_o, re_d)` | The discharge coefficient (no unit). Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| [`venturi_nozzle_coefficient`](#venturi_nozzle_coefficient) | `ricemath.fluidfittings.venturi_nozzle_coefficient(d, d_o)` | The discharge coefficient (no unit). Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| [`nozzle_expansibility`](#nozzle_expansibility) | `ricemath.fluidfittings.nozzle_expansibility(d, d_o, p1, p2, kappa)` | The expansibility factor (no unit). |
| [`orifice_coefficient`](#orifice_coefficient) | `ricemath.fluidfittings.orifice_coefficient(d, d_o, re_d, taps)` | The discharge coefficient (no unit). |
| [`mass_flow`](#mass_flow) | `ricemath.fluidfittings.mass_flow(meter, d, d_o, dp, rho, mu, epsilon)` | The mass flow in kilograms per second (kg/s). |
| [`differential_pressure`](#differential_pressure) | `ricemath.fluidfittings.differential_pressure(meter, d, d_o, qm, rho, mu, epsilon)` | The pressure difference in pascals (Pa). |
| [`contraction_beveled`](#contraction_beveled) | `ricemath.fluidfittings.contraction_beveled(d1, d2, l, angle)` | The loss coefficient K (no unit), for the speed in the small pipe. |
| [`diffuser_curved`](#diffuser_curved) | `ricemath.fluidfittings.diffuser_curved(d1, d2, l)` | The loss coefficient K (no unit), for the speed in the small pipe. |
| [`diffuser_pipe_reducer`](#diffuser_pipe_reducer) | `ricemath.fluidfittings.diffuser_pipe_reducer(d1, d2, l, fd1, fd2)` | The loss coefficient K (no unit), for the speed in the small pipe. |
| [`entrance_beveled_orifice`](#entrance_beveled_orifice) | `ricemath.fluidfittings.entrance_beveled_orifice(d, d_o, l, angle)` | The loss coefficient K (no unit). |
| [`orifice_quarter_circle_coefficient`](#orifice_quarter_circle_coefficient) | `ricemath.fluidfittings.orifice_quarter_circle_coefficient(d, d_o)` | The discharge coefficient (no unit). Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| [`orifice_coefficient_from_loss`](#orifice_coefficient_from_loss) | `ricemath.fluidfittings.orifice_coefficient_from_loss(d, d_o, k)` | The discharge coefficient (no unit). |

### `cv_to_kv`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

- **Call:** `ricemath.fluidfittings.cv_to_kv(cv)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cv` | double or single array | US gallons per minute at 1 psi | US flow coefficient | more than 0 |

- **Result:** The metric flow coefficient Kv, in cubic metres per hour at 1 bar. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.cv_to_kv(10));
```
```text
8.64977655442
```

- **Method:** Multiplies by a fixed unit factor.

### `kv_to_cv`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

- **Call:** `ricemath.fluidfittings.kv_to_cv(kv)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kv` | double or single array | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |

- **Result:** The US flow coefficient Cv. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.kv_to_cv(10));
```
```text
11.5609922835
```

- **Method:** Divides by the same fixed unit factor.

### `k_to_kv`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

- **Call:** `ricemath.fluidfittings.k_to_kv(k, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | double or single array | no unit | loss coefficient | more than 0 |
| `d` | double or single array | metres | inside diameter of the pipe | more than 0 |

- **Result:** The metric flow coefficient Kv. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.k_to_kv(0.5, 0.1));
```
```text
565.486677646
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `kv_to_k`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `ricemath.fluidfittings.kv_to_k(kv, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kv` | double or single array | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |
| `d` | double or single array | metres | inside diameter of the pipe | more than 0 |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.kv_to_k(100, 0.1));
```
```text
15.9887591298
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `k_to_cv`

- **In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

- **Call:** `ricemath.fluidfittings.k_to_cv(k, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | double or single array | no unit | loss coefficient | more than 0 |
| `d` | double or single array | metres | inside diameter of the pipe | more than 0 |

- **Result:** The US flow coefficient Cv. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.k_to_cv(0.5, 0.1));
```
```text
653.758711671
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `cv_to_k`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `ricemath.fluidfittings.cv_to_k(cv, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cv` | double or single array | US gallons per minute at 1 psi | US flow coefficient | more than 0 |
| `d` | double or single array | metres | inside diameter of the pipe | more than 0 |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.cv_to_k(10, 0.1));
```
```text
2137.00226543
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `change_k_basis`

- **In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

- **Call:** `ricemath.fluidfittings.change_k_basis(k1, d1, d2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k1` | double or single array | no unit | loss coefficient for the old pipe | 0 or more |
| `d1` | double or single array | any one length unit | old pipe diameter | more than 0 |
| `d2` | double or single array | same unit | new pipe diameter | more than 0 |

- **Result:** The loss coefficient K for the new pipe (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: `k1` is below 0, a diameter is 0 or less, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.change_k_basis(0.5, 0.1, 0.05));
```
```text
0.03125
```

- **Method:** Multiplies K by the fourth power of the diameter ratio.

### `pressure_drop`

- **In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

- **Call:** `ricemath.fluidfittings.pressure_drop(k, rho, v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | double or single array | no unit | loss coefficient | 0 or more |
| `rho` | double or single array | kg/m^3 | fluid density | more than 0 |
| `v` | double or single array | m/s | fluid speed in the pipe | any finite number |

- **Result:** The pressure drop in pascals (Pa). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: `k` is below 0, `rho` is 0 or less, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.pressure_drop(0.5, 998, 2));
```
```text
998
```

- **Method:** Half of K times density times speed squared.

### `k_from_pressure_drop`

- **In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

- **Call:** `ricemath.fluidfittings.k_from_pressure_drop(dp, rho, v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | double or single array | Pa | measured pressure drop | 0 or more |
| `rho` | double or single array | kg/m^3 | fluid density | more than 0 |
| `v` | double or single array | m/s | fluid speed | not 0 |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.k_from_pressure_drop(5000, 998, 2));
```
```text
2.50501002004
```

- **Method:** Twice the pressure drop divided by density times speed squared.

### `expansion_sudden`

- **In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

- **Call:** `ricemath.fluidfittings.expansion_sudden(d1, d2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | double or single array | any one length unit | small pipe diameter | more than 0 |
| `d2` | double or single array | same unit | large pipe diameter | more than 0 and not less than `d1` |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.expansion_sudden(0.05, 0.1));
```
```text
0.5625
```

- **Method:** Borda-Carnot momentum balance.

### `entrance_sharp`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

- **Call:** `ricemath.fluidfittings.entrance_sharp()`

- **Inputs:**

None. This function takes no input.

- **Result:** The loss coefficient K (no unit). It is 0.57. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: It does not fail. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.entrance_sharp());
```
```text
0.57
```

- **Method:** Returns the fixed value for a sharp-edged entrance.

### `exit_normal`

- **In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

- **Call:** `ricemath.fluidfittings.exit_normal()`

- **Inputs:**

None. This function takes no input.

- **Result:** The loss coefficient K (no unit). It is 1. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: It does not fail. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.exit_normal());
```
```text
1
```

- **Method:** Returns the fixed value for an exit into a large space.

### `entrance_rounded`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

- **Call:** `ricemath.fluidfittings.entrance_rounded(d, rc)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `rc` | double or single array | same unit | radius of the rounded edge | 0 or more; a radius larger than `d` gives the value 0.03 |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: `d` is 0 or less, `rc` is below 0, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.entrance_rounded(0.1, 0.02));
```
```text
0.114619668651
```

- **Method:** A curve fit against the radius divided by the diameter.

### `entrance_angled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

- **Call:** `ricemath.fluidfittings.entrance_angled(angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | double or single array | degrees | angle of the cut | more than 0 and up to 90 |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: `angle` is 0 or less, above 90, or not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.entrance_angled(45));
```
```text
0.882132034356
```

- **Method:** A formula that uses the cosine of the angle.

### `entrance_beveled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

- **Call:** `ricemath.fluidfittings.entrance_beveled(d, l, angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `l` | double or single array | same unit | length of the bevel | 0 or more |
| `angle` | double or single array | degrees | angle of the bevel | from 0 to 90 |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.entrance_beveled(0.1, 0.02, 45));
```
```text
0.310355641155
```

- **Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

### `entrance_distance`

- **In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

- **Call:** `ricemath.fluidfittings.entrance_distance(d, t)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `t` | double or single array | same unit | distance that the pipe sticks into the tank | 0 or more |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: `d` is 0 or less, `t` is below 0, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.entrance_distance(0.1, 0.02));
```
```text
0.57
```

- **Method:** A curve fit against the distance divided by the diameter.

### `contraction_sudden`

- **In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

- **Call:** `ricemath.fluidfittings.contraction_sudden(d1, d2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | double or single array | any one length unit | large pipe diameter | more than 0 |
| `d2` | double or single array | same unit | small pipe diameter | more than 0 and not more than `d1` |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.contraction_sudden(0.1, 0.05));
```
```text
0.495580478454
```

- **Method:** A curve fit of the loss against the diameter ratio.

### `contraction_rounded`

- **In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

- **Call:** `ricemath.fluidfittings.contraction_rounded(d1, d2, rc)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | double or single array | any one length unit | large pipe diameter | more than 0 |
| `d2` | double or single array | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `rc` | double or single array | same unit | radius of the rounded edge | from 0 to `d2` |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.contraction_rounded(0.1, 0.05, 0.01));
```
```text
0.0876511145484
```

- **Method:** A curve fit against the diameter ratio and the edge radius.

### `contraction_conical`

- **In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

- **Call:** `ricemath.fluidfittings.contraction_conical(d1, d2, angle, fd)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | double or single array | any one length unit | large pipe diameter | more than 0 |
| `d2` | double or single array | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `angle` | double or single array | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | double or single array | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.contraction_conical(0.1, 0.05, 30, 0.02));
```
```text
0.0503002770155
```

- **Method:** A curve fit that uses the cone angle and the friction factor.

### `diffuser_conical`

- **In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

- **Call:** `ricemath.fluidfittings.diffuser_conical(d1, d2, angle, fd)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | double or single array | any one length unit | small pipe diameter | more than 0 |
| `d2` | double or single array | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `angle` | double or single array | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | double or single array | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.diffuser_conical(0.05, 0.1, 10, 0.02));
```
```text
0.092599211271
```

- **Method:** A curve fit with one branch for small angles and one for large angles.

### `bend_rounded`

- **In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

- **Call:** `ricemath.fluidfittings.bend_rounded(d, rc, angle, fd)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `rc` | double or single array | same unit | radius of the bend | more than 0 |
| `angle` | double or single array | degrees | turn angle of the bend | more than 0 and up to 180 |
| `fd` | double or single array | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.bend_rounded(0.1, 0.2, 90, 0.02));
```
```text
0.21856776217
```

- **Method:** A curve fit that uses the radius, the angle and the friction factor.

### `bend_miter`

- **In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

- **Call:** `ricemath.fluidfittings.bend_miter(angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | double or single array | degrees | turn angle of the bend | more than 0 and up to 180 |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: `angle` is outside its range or not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.bend_miter(45));
```
```text
0.304196330927
```

- **Method:** A curve fit against the angle.

### `orifice_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `ricemath.fluidfittings.orifice_expansibility(d, d_o, p1, p2, kappa)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `d_o` | double or single array | same unit | hole diameter | more than 0 and not more than `d` |
| `p1` | double or single array | any one pressure unit | pressure before the plate | more than 0 |
| `p2` | double or single array | same unit | pressure after the plate | more than 0 and not more than `p1` |
| `kappa` | double or single array | no unit | isentropic exponent of the gas | more than 0 |

- **Result:** The expansibility factor (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.orifice_expansibility(0.1, 0.05, 200000, 190000, 1.4));
```
```text
0.986666478739
```

- **Method:** The formula of ISO 5167-2.

### `orifice_pressure_loss`

- **In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

- **Call:** `ricemath.fluidfittings.orifice_pressure_loss(d, d_o, c, dp)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | metres | pipe diameter | more than 0 |
| `d_o` | double or single array | metres | hole diameter | more than 0 and not more than `d` |
| `c` | double or single array | no unit | discharge coefficient | more than 0 |
| `dp` | double or single array | Pa | measured pressure difference | 0 or more |

- **Result:** The permanent pressure loss in pascals (Pa). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.orifice_pressure_loss(0.1, 0.05, 0.6, 5000));
```
```text
3672.32656462
```

- **Method:** The formula of ISO 5167-2.

### `orifice_loss_coefficient`

- **In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

- **Call:** `ricemath.fluidfittings.orifice_loss_coefficient(d, d_o, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `d_o` | double or single array | same unit | hole diameter | more than 0 and not more than `d` |
| `c` | double or single array | no unit | discharge coefficient | more than 0 |

- **Result:** The loss coefficient K (no unit), for the speed in the pipe. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.orifice_loss_coefficient(0.1, 0.05, 0.6));
```
```text
30.6027213718
```

- **Method:** The formula of ISO 5167-2.

### `isa_1932_nozzle_coefficient`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `ricemath.fluidfittings.isa_1932_nozzle_coefficient(d, d_o, re_d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `d_o` | double or single array | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | double or single array | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.isa_1932_nozzle_coefficient(0.1, 0.05, 100000));
```
```text
0.973255060188
```

- **Method:** The equation of ISO 5167-3.

### `long_radius_nozzle_coefficient`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `ricemath.fluidfittings.long_radius_nozzle_coefficient(d, d_o, re_d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `d_o` | double or single array | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | double or single array | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.long_radius_nozzle_coefficient(0.1, 0.05, 100000));
```
```text
0.981898476107
```

- **Method:** The equation of ISO 5167-3.

### `venturi_nozzle_coefficient`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

- **Call:** `ricemath.fluidfittings.venturi_nozzle_coefficient(d, d_o)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `d_o` | double or single array | same unit | throat diameter | more than 0 and less than `d` |

- **Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.venturi_nozzle_coefficient(0.1, 0.05));
```
```text
0.97713794193
```

- **Method:** The equation of ISO 5167-3.

### `nozzle_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `ricemath.fluidfittings.nozzle_expansibility(d, d_o, p1, p2, kappa)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `d_o` | double or single array | same unit | throat diameter | more than 0 and less than `d` |
| `p1` | double or single array | any one pressure unit | pressure before the nozzle | more than 0 |
| `p2` | double or single array | same unit | pressure after the nozzle | more than 0 and not more than `p1` |
| `kappa` | double or single array | no unit | isentropic exponent of the gas | more than 1 |

- **Result:** The expansibility factor (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.nozzle_expansibility(0.1, 0.05, 200000, 190000, 1.4));
```
```text
0.970563399218
```

- **Method:** The formula of ISO 5167-3.

### `orifice_coefficient`

- **In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

- **Call:** `ricemath.fluidfittings.orifice_coefficient(d, d_o, re_d, taps)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | metres | pipe diameter | more than 0 |
| `d_o` | double or single array | metres | hole diameter | more than 0 and less than `d` |
| `re_d` | double or single array | no unit | Reynolds number of the pipe flow | more than 0 |
| `taps` | double or single, integer code 0 to 2 | no unit | where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`) | see the codes in Number types |

- **Result:** The discharge coefficient (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.orifice_coefficient(0.1, 0.05, 100000, 0));
```
```text
0.606873163265
```

- **Method:** The Reader-Harris/Gallagher equation of ISO 5167-2.

### `mass_flow`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

- **Call:** `ricemath.fluidfittings.mass_flow(meter, d, d_o, dp, rho, mu, epsilon)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meter` | double or single, integer code 0 to 5 | no unit | the kind of meter | see the codes in Number types |
| `d` | double or single array | metres | pipe diameter | more than 0 |
| `d_o` | double or single array | metres | throat or hole diameter | more than 0 and less than `d` |
| `dp` | double or single array | Pa | measured pressure difference | more than 0 |
| `rho` | double or single array | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | double or single array | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | double or single array | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** The mass flow in kilograms per second (kg/s). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps. Correct the input that the message names (`fault.field`).
  - Identifier `ricemath:fluidfittings:no_convergence`. Cause: the repeated solution did not settle in 100 steps. Check the inputs, or use values nearer to normal use.
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1));
```
```text
0.564363239934
```

- **Method:** Repeats a guess of the flow until the discharge coefficient and the flow agree.

### `differential_pressure`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

- **Call:** `ricemath.fluidfittings.differential_pressure(meter, d, d_o, qm, rho, mu, epsilon)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meter` | double or single, integer code 0 to 5 | no unit | the kind of meter | see the codes in Number types |
| `d` | double or single array | metres | pipe diameter | more than 0 |
| `d_o` | double or single array | metres | throat or hole diameter | more than 0 and less than `d` |
| `qm` | double or single array | kg/s | mass flow | more than 0 |
| `rho` | double or single array | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | double or single array | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | double or single array | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** The pressure difference in pascals (Pa). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.differential_pressure(0, 0.1, 0.05, 0.5, 1000, 0.001, 1));
```
```text
78.0883159661
```

- **Method:** Solves the meter flow equation directly for the pressure difference.

### `contraction_beveled`

- **In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

- **Call:** `ricemath.fluidfittings.contraction_beveled(d1, d2, l, angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | double or single array | any one length unit | large pipe diameter | more than 0 |
| `d2` | double or single array | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `l` | double or single array | same unit | length of the bevel | 0 or more |
| `angle` | double or single array | degrees | full angle of the bevel | more than 0 and below 180 |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.contraction_beveled(0.1, 0.05, 0.02, 30));
```
```text
0.354312614043
```

- **Method:** A curve fit that uses the bevel length and angle.

### `diffuser_curved`

- **In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

- **Call:** `ricemath.fluidfittings.diffuser_curved(d1, d2, l)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | double or single array | any one length unit | small pipe diameter | more than 0 |
| `d2` | double or single array | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `l` | double or single array | same unit | length of the widening | 0 or more |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.diffuser_curved(0.05, 0.1, 0.2));
```
```text
0.229978125
```

- **Method:** A curve fit against the diameter ratio and the length.

### `diffuser_pipe_reducer`

- **In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

- **Call:** `ricemath.fluidfittings.diffuser_pipe_reducer(d1, d2, l, fd1, fd2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | double or single array | any one length unit | small pipe diameter | more than 0 |
| `d2` | double or single array | same unit | large pipe diameter | more than `d1` |
| `l` | double or single array | same unit | length of the reducer | more than 0 |
| `fd1` | double or single array | no unit | Darcy friction factor at the small end | 0 or more |
| `fd2` | double or single array | no unit | Darcy friction factor at the large end | 0 or more |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.diffuser_pipe_reducer(0.05, 0.1, 0.3, 0.02, 0.02));
```
```text
0.0338363909227
```

- **Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

### `entrance_beveled_orifice`

- **In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

- **Call:** `ricemath.fluidfittings.entrance_beveled_orifice(d, d_o, l, angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `d_o` | double or single array | same unit | hole diameter | more than 0 and not more than `d` |
| `l` | double or single array | same unit | length of the bevel | 0 or more |
| `angle` | double or single array | degrees | angle of the bevel | from 0 to 90 |

- **Result:** The loss coefficient K (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.entrance_beveled_orifice(0.1, 0.05, 0.01, 45));
```
```text
1.67890085796
```

- **Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

### `orifice_quarter_circle_coefficient`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

- **Call:** `ricemath.fluidfittings.orifice_quarter_circle_coefficient(d, d_o)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | metres | pipe diameter | more than 0 |
| `d_o` | double or single array | metres | hole diameter | more than 0 and less than `d` |

- **Result:** The discharge coefficient (no unit). The function does not check the range of use. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.orifice_quarter_circle_coefficient(0.1, 0.05));
```
```text
0.801835
```

- **Method:** A fit against the diameter ratio, as in ISO 15377.

### `orifice_coefficient_from_loss`

- **In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

- **Call:** `ricemath.fluidfittings.orifice_coefficient_from_loss(d, d_o, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | double or single array | any one length unit | pipe diameter | more than 0 |
| `d_o` | double or single array | same unit | hole diameter | more than 0 and less than `d` |
| `k` | double or single array | no unit | loss coefficient | more than 0 |

- **Result:** The discharge coefficient (no unit). The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.orifice_coefficient_from_loss(0.1, 0.05, 10));
```
```text
0.958572464614
```

- **Method:** Solves the loss formula of the orifice for the coefficient.

## Errors

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). These functions give no value: `k_to_kv`.

Every function can fail.
There are two output forms:

- `result = ricemath.fluidfittings.k_to_kv(k, d)` throws on a C error.
- `[result, err] = ricemath.fluidfittings.k_to_kv(k, d)` returns `err = []`
  on success, or `result = []` and an error struct on a C failure. A failed
  element discards the whole result array.

The error struct fields are `status` (C status), `kind_name`, `field` (core input
name), `reason` and `message`. When the C detail sets them, `expected`, `found`,
`index`, `expected_value` and `found_value` are also present. Integer detail
values use uint64. This version's core errors do not set optional detail fields.
The status is `kind + 256 * (position + 1)` for a named C argument, whose
position is zero-based; otherwise it is the kind alone.

Thrown identifiers are `ricemath:fluidfittings:invalid_input`,
`ricemath:fluidfittings:no_value`, `ricemath:fluidfittings:no_convergence`,
`ricemath:fluidfittings:null_pointer`, `ricemath:fluidfittings:panic`, and
`ricemath:fluidfittings:unknown_error` (unknown C kinds use `unknown`).
Wrapper and gateway validation errors, including wrong types, selectors or
argument counts, throw even with two outputs. Dimension errors come from
Octave/MATLAB broadcasting and may have host-specific identifiers.

For an example with `try` and `catch`, see [Quick start](#quick-start).

## Measured inputs

Every function that the core can propagate accepts a scalar struct with the fields `value` and `std_dev` in place of a number, in the same argument order as the plain call. You can mix structs and plain numbers. A plain number has a deviation of 0. The gateway looks at a struct only after a plain input has failed the numeric check, so a plain call costs the same as before. A call with at least one struct returns a struct with the fields `value`, `std_dev`, `gradient` (one number for each real input, in the argument order) and `near_limit` (the name of the input that is near a limit, or an empty string). The `meter` and `taps` codes stay plain numbers. Struct arrays are an error. A measured call works on scalars only and returns `double`.

### Plain and measured calls side by side

The plain call does not change. The measured call treats the inputs as independent: the variance is the sum of the squares of the gradient times the deviation of each input.

```matlab
f = @(varargin) ricemath.fluidfittings.change_k_basis(varargin{:});
plain = f(0.5, 0.025, 0.05);
r = f(struct('value', 0.5, 'std_dev', 0.05), 0.025, struct('value', 0.05, 'std_dev', 0.001));
fprintf('plain = %.10g\n', plain);
fprintf('value = %.10g\n', r.value);
fprintf('equal = %d\n', plain == r.value);
fprintf('std_dev = %.4g\n', r.std_dev);
fprintf('gradient = %s\n', sprintf('%.10g ', r.gradient));
```

```text
plain = 8
value = 8
equal = 1
std_dev = 1.024
gradient = 16 -1280 640 
```

### Correlated inputs

When two inputs are not independent, use the gradient `g`, the deviations `u` in the unit of each input and the correlation `r` yourself. The variance is the sum over all pairs of `g(i) * u(i) * r(i, j) * g(j) * u(j)`. Here `d1` and `d2` move together (`r = 1`), so their effects cancel:

```matlab
u = [0.05, 0.0005, 0.001];
c = ricemath.fluidfittings.change_k_basis(struct('value', 0.5, 'std_dev', u(1)), ...
    struct('value', 0.025, 'std_dev', u(2)), struct('value', 0.05, 'std_dev', u(3)));
t = c.gradient .* u;
fprintf('std_dev = %.4g\n', sqrt(t(1)^2 + (t(2) + t(3))^2));
```

```text
std_dev = 0.8
```

### Errors, limits and jumps

- A struct array, or a struct without exactly the fields `value` and `std_dev`, throws `ricemath:fluidfittings:invalid_input`.
- A negative, infinite or NaN `std_dev` throws `ricemath:fluidfittings:invalid_input` with the field `std_dev` in the message. A nominal point that the core rejects keeps the core error reason.
- A value that is within two standard deviations of an input limit gives the full result and a warning with the identifier `ricemath:fluidfittings:near_limit`, the text `near_limit` and the input name.
- A result that cannot be found because of a nearby jump throws `ricemath:fluidfittings:unavailable`. Each function has one output, so the loss of an affected output is the loss of the only output.

### A RiceMath Uncertain handle stored as a double

A RiceMath `Uncertain` handle that is stored in a plain `double` variable cannot be recognized. The gateway sees a number and treats it as an exact input, so the correlation is lost without a message. Pass `struct('value', ..., 'std_dev', ...)` for each measured input, and use the gradient for correlated inputs as shown above.

## Number types

- Inputs are full real arrays of class `double` or `single`. Sparse, complex and other classes are errors.
- Arrays that fit together broadcast, and a scalar fits any size. Sizes that do not fit give an error.
- If any input is `single`, all inputs become `single` and the `_f32` C function runs. Otherwise the f64 function runs.
- `entrance_sharp()` and `exit_normal()` have no input. They return `double`. Use `single(...)` to cast.
- Empty inputs that fit together give an empty result.
- `meter` and `taps` are integer-valued codes. `taps` is 0 for corner, 1 for flange, 2 for D and D/2. `meter` is 0, 1 or 2 for an orifice with those taps; 3 for ISA 1932, 4 for long radius, 5 for Venturi nozzle.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/validation-report.json) compares the results of the Rust core with an independent reference. It has a line for each function that has reference rows, for f64 and for f32.
Each row gives the largest error that was found, in units of the machine epsilon of the type (the smallest relative step of that type).
The largest error is 27.98 for f64 and 17.93 for f32. Both are for `differential_pressure`.
The MATLAB and Octave package replays every row of the Rust core and gets equal bits. These checks show that the code matches the formulas. They do not show how accurate a measurement is.

Not in this language: batch_kernel, change_k_basis_batch, expansion_sudden_batch, k_from_pressure_drop_batch, pressure_drop_batch

The batch functions are in the Rust library only.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/CHANGELOG.md).

- **Unreleased:** the MATLAB and Octave functions are in this repository. They have no package registry release. You build them from a checkout.
- **0.1.1 (2026-12-08):** the C library that the MEX file calls has f64 and f32 functions. You build it from a checkout.
- **0.1.0 (2026-12-08):** first release of the Rust core, which holds the formulas.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-fittings/issues).

## Technical notes

The binding calls the C library through one MEX gateway.
Run `tools/gate.sh` from the checkout root to run the MATLAB steps.

### Bits

There is no formula in the binding. Each element calls the Rust core via C,
with the selected precision and its result bits. Broadcasting and mixed precision
conversion happen before that call. The fixture replay compares packed bits,
status codes, and error detail fields against native Rust results for every row.
This checks numerical implementation against the fixtures; it does not establish
measurement accuracy or standard compliance.

### Lint and tests

Run `tools/gate.sh` from the checkout root. Its MATLAB steps check generated files
with `tools/matlab/gen_mex.py --check`, run miss_hit `mh_style`, `mh_lint` and
`mh_metric`, lint the C gateway with the available C tools, build the MEX, and
run every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`.
The replay uses the native `fixture_results` output and generated fixtures.
The documentation tests compare this example's source and output, report the
first changed output line, and require every `--list` function in the API table.
The package test builds, installs, loads, calls and uninstalls the tarball in a
separate Octave process with a temporary prefix and package list, then cleans up.
The Octave tests must finish within one minute.

MATLAB lint exceptions use only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. This row adds no lint exception.
Missing optional tools are reported by the gate as SKIPPED.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
