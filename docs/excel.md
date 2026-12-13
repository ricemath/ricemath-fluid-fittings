# FLUIDFITTINGS, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb)

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. A pipe is not always straight and smooth. It has bends, valves, and places where it gets wider or narrower. Each of these parts takes some pressure away from the flow. This library tells you how much. A plant designer, a plumber or a student uses it to choose a pump or a pipe size. For example, you have a bend with a known turn angle and radius, and you want to know how much pressure it takes. You call `bend_rounded` with the pipe size, the radius and the angle, and it gives you a number that you use in your pressure sum. The library also helps you read a flow meter. You give it the pressure difference that the meter shows, and it gives you the flow.

In Excel you type a formula in a cell: `=FLUIDFITTINGS.<NAME>(...)`. Each function takes numbers and gives one number. There are two ways to add the functions to Excel: the Office add-in and the XLL. Both give the same names and the same results. See [Install](#install) to choose one.

## Install

The library is not in a package registry or an app store. You build it from a checkout of the repository. Choose one way:

- **Office add-in** (`excel/`): it works in Excel on the web, on Mac and on Windows. It runs the library as a WebAssembly module (a small program that runs inside the add-in). Use it when you need Mac or the web.
- **XLL** (`excel-xll/`): a native file for **64-bit Excel for Windows desktop only**. It needs no web server and can be faster on large sheets. It is not signed. Use it for Windows desktop. See [the XLL page](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel-xll.md) for the build and the install steps.

Load only one way at a time. Both use the same function names, and two copies of a name clash.

### Install the Office add-in

You need Node.js and the Rust toolchain (the build steps are in the Technical notes at the end of this page). Then:

1. From the repository root, build: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use **Insert > Add-ins > Upload My Add-in** and choose the manifest `excel/manifest.xml`.

The URLs in `excel/manifest.xml` are placeholders. Replace them before you use the add-in. There is no import line: the functions are ready in every cell after the add-in loads.

### Install the XLL

1. Build the XLL on a computer with the cross build tools. The commands are in [the XLL page](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel-xll.md).
2. Copy `ricemath_fluidfittings.xll` to a trusted folder on the Windows computer. For a downloaded file, right-click it, choose **Properties**, tick **Unblock**, then choose **Apply**.
3. In 64-bit Excel choose **File > Options > Add-ins**. In **Manage** choose **Excel Add-ins**, then **Go > Browse**. Choose the XLL and tick its box.

Windows or Excel may warn about an unsigned add-in. Your organisation may block it.

## Quick start

Type this formula in a cell. It changes a valve rating from Cv (US) to Kv (metric):

<!-- example-check -->
```text
=FLUIDFITTINGS.CV_TO_KV(10)
```
```text
8.64977655442
```

Now type a bad input. A negative loss coefficient is not allowed, so the cell shows `#NUM!`. Hover over the cell to read the cause:

<!-- example-check -->
```text
=FLUIDFITTINGS.K_TO_KV(-1, 0.1)
```
```text
#NUM!
```

The hover message is `invalid_input (k): must be finite and greater than 0`.

## Functions

Each argument is one number. Type it, or point to one cell, for example `=FLUIDFITTINGS.EXPANSION_SUDDEN(A1, B1)`. Results are double precision. Where a page says "any length unit", use one unit for all lengths of one call. Valve and meter functions need metres, pascals and kilograms.

| Function | What it gives |
|---|---|
| [`FLUIDFITTINGS.CHANGE_K_BASIS`](#change_k_basis) | Moves a loss coefficient K from one pipe size to another. |
| [`FLUIDFITTINGS.K_FROM_PRESSURE_DROP`](#k_from_pressure_drop) | Tells you the loss coefficient K of a fitting from a pressure drop that you measured. |
| [`FLUIDFITTINGS.PRESSURE_DROP`](#pressure_drop) | Tells you how much pressure a fitting takes from the flow. |
| [`FLUIDFITTINGS.BEND_MITER`](#bend_miter) | Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together. |
| [`FLUIDFITTINGS.BEND_ROUNDED`](#bend_rounded) | Tells you the loss in a smooth bend. |
| [`FLUIDFITTINGS.CONTRACTION_BEVELED`](#contraction_beveled) | Tells you the loss when a pipe narrows through a short bevel (a sloped cut). |
| [`FLUIDFITTINGS.CONTRACTION_CONICAL`](#contraction_conical) | Tells you the loss in a tapered reducer, where a pipe narrows along a cone. |
| [`FLUIDFITTINGS.CONTRACTION_ROUNDED`](#contraction_rounded) | Tells you the loss when a pipe gets narrower and the edge is rounded. |
| [`FLUIDFITTINGS.CONTRACTION_SUDDEN`](#contraction_sudden) | Tells you the loss when a pipe gets narrower in one step. |
| [`FLUIDFITTINGS.DIFFUSER_CONICAL`](#diffuser_conical) | Tells you the loss in a cone that makes a pipe wider along its length. |
| [`FLUIDFITTINGS.DIFFUSER_CURVED`](#diffuser_curved) | Tells you the loss in a widening pipe with curved walls. |
| [`FLUIDFITTINGS.DIFFUSER_PIPE_REDUCER`](#diffuser_pipe_reducer) | Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end. |
| [`FLUIDFITTINGS.ENTRANCE_ANGLED`](#entrance_angled) | Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. |
| [`FLUIDFITTINGS.ENTRANCE_BEVELED`](#entrance_beveled) | Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall). |
| [`FLUIDFITTINGS.ENTRANCE_BEVELED_ORIFICE`](#entrance_beveled_orifice) | Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge. |
| [`FLUIDFITTINGS.ENTRANCE_DISTANCE`](#entrance_distance) | Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. |
| [`FLUIDFITTINGS.ENTRANCE_ROUNDED`](#entrance_rounded) | Tells you the loss when a fluid enters a pipe through a rounded edge. |
| [`FLUIDFITTINGS.ENTRANCE_SHARP`](#entrance_sharp) | Tells you the loss when a fluid enters a pipe through a sharp square edge. |
| [`FLUIDFITTINGS.EXIT_NORMAL`](#exit_normal) | Tells you the loss when a fluid leaves a pipe into a large tank. |
| [`FLUIDFITTINGS.EXPANSION_SUDDEN`](#expansion_sudden) | Tells you the loss when a pipe gets wider in one step. |
| [`FLUIDFITTINGS.DIFFERENTIAL_PRESSURE`](#differential_pressure) | Tells you the pressure difference that a meter shows for a given flow. |
| [`FLUIDFITTINGS.MASS_FLOW`](#mass_flow) | Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. |
| [`FLUIDFITTINGS.ISA_1932_NOZZLE_COEFFICIENT`](#isa_1932_nozzle_coefficient) | Tells you the discharge coefficient of an ISA 1932 nozzle. |
| [`FLUIDFITTINGS.LONG_RADIUS_NOZZLE_COEFFICIENT`](#long_radius_nozzle_coefficient) | Tells you the discharge coefficient of a long radius nozzle. |
| [`FLUIDFITTINGS.NOZZLE_EXPANSIBILITY`](#nozzle_expansibility) | Tells you the expansion factor of a gas that flows through a nozzle. |
| [`FLUIDFITTINGS.VENTURI_NOZZLE_COEFFICIENT`](#venturi_nozzle_coefficient) | Tells you the discharge coefficient of a venturi nozzle. |
| [`FLUIDFITTINGS.ORIFICE_COEFFICIENT`](#orifice_coefficient) | Tells you the discharge coefficient of an orifice plate. |
| [`FLUIDFITTINGS.ORIFICE_COEFFICIENT_FROM_LOSS`](#orifice_coefficient_from_loss) | Tells you the discharge coefficient of an orifice when you know its loss coefficient K. |
| [`FLUIDFITTINGS.ORIFICE_EXPANSIBILITY`](#orifice_expansibility) | Tells you the expansion factor of a gas that flows through an orifice plate. |
| [`FLUIDFITTINGS.ORIFICE_LOSS_COEFFICIENT`](#orifice_loss_coefficient) | Tells you the loss coefficient K of an orifice plate. |
| [`FLUIDFITTINGS.ORIFICE_PRESSURE_LOSS`](#orifice_pressure_loss) | Tells you how much pressure the orifice plate takes from the flow for good. |
| [`FLUIDFITTINGS.ORIFICE_QUARTER_CIRCLE_COEFFICIENT`](#orifice_quarter_circle_coefficient) | Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. |
| [`FLUIDFITTINGS.CV_TO_K`](#cv_to_k) | Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. |
| [`FLUIDFITTINGS.CV_TO_KV`](#cv_to_kv) | Changes a US valve rating (Cv) into the metric rating (Kv). |
| [`FLUIDFITTINGS.K_TO_CV`](#k_to_cv) | Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. |
| [`FLUIDFITTINGS.K_TO_KV`](#k_to_kv) | Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. |
| [`FLUIDFITTINGS.KV_TO_CV`](#kv_to_cv) | Changes a metric valve rating (Kv) into the US rating (Cv). |
| [`FLUIDFITTINGS.KV_TO_K`](#kv_to_k) | Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. |

### `CHANGE_K_BASIS`

- **In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

- **Call:** `=FLUIDFITTINGS.CHANGE_K_BASIS(k1, d1, d2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k1` | number (one cell or one value) | no unit | Dimensionless loss coefficient | finite and nonnegative |
| `d1` | number (one cell or one value) | any length unit (the same for all lengths) | Original diameter | finite and positive, in the same length unit as d2 |
| `d2` | number (one cell or one value) | any length unit (the same for all lengths) | New diameter | finite and positive, in the same length unit as d1 |

- **Result:** One number. The loss coefficient K for the new pipe (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: `k1` is below 0, a diameter is 0 or less, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.CHANGE_K_BASIS(k1, d1, d2)`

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
fprintf('%.12g\n', ricemath.fluidfittings.change_k_basis(0.5, 0.1, 0.05)
```
```text
0.03125
```

- **Method:** Multiplies K by the fourth power of the diameter ratio.

### `K_FROM_PRESSURE_DROP`

- **In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

- **Call:** `=FLUIDFITTINGS.K_FROM_PRESSURE_DROP(dp, rho, v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | number (one cell or one value) | Pa | Pressure drop in Pa | finite and nonnegative |
| `rho` | number (one cell or one value) | kg/m^3 | Density in kg/m^3 | finite and positive |
| `v` | number (one cell or one value) | m/s | Reference velocity in m/s | finite and nonzero; either sign is allowed |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.K_FROM_PRESSURE_DROP(dp, rho, v)`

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
fprintf('%.12g\n', ricemath.fluidfittings.k_from_pressure_drop(5000, 998, 2)
```
```text
2.50501002004
```

- **Method:** Twice the pressure drop divided by density times speed squared.

### `PRESSURE_DROP`

- **In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

- **Call:** `=FLUIDFITTINGS.PRESSURE_DROP(k, rho, v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number (one cell or one value) | no unit | Dimensionless loss coefficient | finite and nonnegative |
| `rho` | number (one cell or one value) | kg/m^3 | Density in kg/m^3 | finite and positive |
| `v` | number (one cell or one value) | m/s | Reference velocity in m/s | finite; zero and negative values are allowed |

- **Result:** One number. The pressure drop in pascals (Pa).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: `k` is below 0, `rho` is 0 or less, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.PRESSURE_DROP(k, rho, v)`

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
fprintf('%.12g\n', ricemath.fluidfittings.pressure_drop(0.5, 998, 2)
```
```text
998
```

- **Method:** Half of K times density times speed squared.

### `BEND_MITER`

- **In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

- **Call:** `=FLUIDFITTINGS.BEND_MITER(angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | number (one cell or one value) | degrees | Bend angle in degrees | finite and greater than 0 and at most 180 |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: `angle` is outside its range or not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.BEND_MITER(angle)`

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
fprintf('%.12g\n', ricemath.fluidfittings.bend_miter(45)
```
```text
0.304196330927
```

- **Method:** A curve fit against the angle.

### `BEND_ROUNDED`

- **In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

- **Call:** `=FLUIDFITTINGS.BEND_ROUNDED(d, rc, angle, fd)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | any length unit (the same for all lengths) | Pipe diameter | finite and positive, in the same length unit as rc |
| `rc` | number (one cell or one value) | any length unit (the same for all lengths) | Bend radius | finite and positive, in the same length unit as d |
| `angle` | number (one cell or one value) | degrees | Bend angle in degrees | finite and greater than 0 and at most 180 |
| `fd` | number (one cell or one value) | no unit | Dimensionless Darcy friction factor | finite and nonnegative |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.BEND_ROUNDED(d, rc, angle, fd)`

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
fprintf('%.12g\n', ricemath.fluidfittings.bend_rounded(0.1, 0.2, 90, 0.02)
```
```text
0.21856776217
```

- **Method:** A curve fit that uses the radius, the angle and the friction factor.

### `CONTRACTION_BEVELED`

- **In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

- **Call:** `=FLUIDFITTINGS.CONTRACTION_BEVELED(d1, d2, l, angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (one cell or one value) | any length unit (the same for all lengths) | Upstream diameter | finite and positive, in the same length unit as d2 and l |
| `d2` | number (one cell or one value) | any length unit (the same for all lengths) | Downstream diameter | finite and positive, less than d1, in the same unit |
| `l` | number (one cell or one value) | any length unit (the same for all lengths) | Bevel length | finite and nonnegative, in the same unit as the diameters |
| `angle` | number (one cell or one value) | degrees | Full bevel angle in degrees | finite and greater than 0 and less than 180 |

- **Result:** One number. The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.CONTRACTION_BEVELED(d1, d2, l, angle)`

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
fprintf('%.12g\n', ricemath.fluidfittings.contraction_beveled(0.1, 0.05, 0.02, 30)
```
```text
0.354312614043
```

- **Method:** A curve fit that uses the bevel length and angle.

### `CONTRACTION_CONICAL`

- **In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

- **Call:** `=FLUIDFITTINGS.CONTRACTION_CONICAL(d1, d2, angle, fd)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (one cell or one value) | any length unit (the same for all lengths) | Upstream diameter | finite and positive, in the same length unit as d2 |
| `d2` | number (one cell or one value) | any length unit (the same for all lengths) | Downstream diameter | finite and positive, at most d1, in the same unit |
| `angle` | number (one cell or one value) | degrees | Full cone angle in degrees | finite and greater than 0 and at most 180 |
| `fd` | number (one cell or one value) | no unit | Dimensionless Darcy friction factor | finite and nonnegative |

- **Result:** One number. The loss coefficient K (no unit), for the speed in the small pipe.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.CONTRACTION_CONICAL(d1, d2, angle, fd)`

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
fprintf('%.12g\n', ricemath.fluidfittings.contraction_conical(0.1, 0.05, 30, 0.02)
```
```text
0.0503002770155
```

- **Method:** A curve fit that uses the cone angle and the friction factor.

### `CONTRACTION_ROUNDED`

- **In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

- **Call:** `=FLUIDFITTINGS.CONTRACTION_ROUNDED(d1, d2, rc)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (one cell or one value) | any length unit (the same for all lengths) | Upstream diameter | finite and positive, in the same length unit as d2 and rc |
| `d2` | number (one cell or one value) | any length unit (the same for all lengths) | Downstream diameter | finite and positive, at most d1, in the same unit |
| `rc` | number (one cell or one value) | any length unit (the same for all lengths) | Inlet radius | finite and nonnegative, at most d2, in the same unit |

- **Result:** One number. The loss coefficient K (no unit), for the speed in the small pipe.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.CONTRACTION_ROUNDED(d1, d2, rc)`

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
fprintf('%.12g\n', ricemath.fluidfittings.contraction_rounded(0.1, 0.05, 0.01)
```
```text
0.0876511145484
```

- **Method:** A curve fit against the diameter ratio and the edge radius.

### `CONTRACTION_SUDDEN`

- **In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

- **Call:** `=FLUIDFITTINGS.CONTRACTION_SUDDEN(d1, d2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (one cell or one value) | any length unit (the same for all lengths) | Upstream diameter | finite and positive, in the same length unit as d2 |
| `d2` | number (one cell or one value) | any length unit (the same for all lengths) | Downstream diameter | finite and positive, at most d1, in the same unit |

- **Result:** One number. The loss coefficient K (no unit), for the speed in the small pipe.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.CONTRACTION_SUDDEN(d1, d2)`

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
fprintf('%.12g\n', ricemath.fluidfittings.contraction_sudden(0.1, 0.05)
```
```text
0.495580478454
```

- **Method:** A curve fit of the loss against the diameter ratio.

### `DIFFUSER_CONICAL`

- **In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

- **Call:** `=FLUIDFITTINGS.DIFFUSER_CONICAL(d1, d2, angle, fd)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (one cell or one value) | any length unit (the same for all lengths) | Upstream diameter | finite and positive, at most d2, in the same length unit |
| `d2` | number (one cell or one value) | any length unit (the same for all lengths) | Downstream diameter | finite and positive, in the same length unit as d1 |
| `angle` | number (one cell or one value) | degrees | Full cone angle in degrees | finite and greater than 0 and at most 180 |
| `fd` | number (one cell or one value) | no unit | Dimensionless Darcy friction factor | finite and nonnegative |

- **Result:** One number. The loss coefficient K (no unit), for the speed in the small pipe.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.DIFFUSER_CONICAL(d1, d2, angle, fd)`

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
fprintf('%.12g\n', ricemath.fluidfittings.diffuser_conical(0.05, 0.1, 10, 0.02)
```
```text
0.092599211271
```

- **Method:** A curve fit with one branch for small angles and one for large angles.

### `DIFFUSER_CURVED`

- **In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

- **Call:** `=FLUIDFITTINGS.DIFFUSER_CURVED(d1, d2, l)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (one cell or one value) | any length unit (the same for all lengths) | Upstream diameter | finite and positive, at most d2, in the same length unit |
| `d2` | number (one cell or one value) | any length unit (the same for all lengths) | Downstream diameter | finite and positive, in the same length unit as d1 and l |
| `l` | number (one cell or one value) | any length unit (the same for all lengths) | Diffuser length | finite and nonnegative, in the same unit as the diameters |

- **Result:** One number. The loss coefficient K (no unit), for the speed in the small pipe.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.DIFFUSER_CURVED(d1, d2, l)`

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
fprintf('%.12g\n', ricemath.fluidfittings.diffuser_curved(0.05, 0.1, 0.2)
```
```text
0.229978125
```

- **Method:** A curve fit against the diameter ratio and the length.

### `DIFFUSER_PIPE_REDUCER`

- **In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

- **Call:** `=FLUIDFITTINGS.DIFFUSER_PIPE_REDUCER(d1, d2, l, fd1, fd2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (one cell or one value) | any length unit (the same for all lengths) | Upstream diameter | finite and positive, less than d2, in the same length unit |
| `d2` | number (one cell or one value) | any length unit (the same for all lengths) | Downstream diameter | finite and positive, in the same length unit as d1 and l |
| `l` | number (one cell or one value) | any length unit (the same for all lengths) | Reducer length | finite and positive, in the same unit as the diameters |
| `fd1` | number (one cell or one value) | see meaning | Upstream dimensionless Darcy friction factor | finite and nonnegative |
| `fd2` | number (one cell or one value) | see meaning | Downstream dimensionless Darcy friction factor | finite and nonnegative |

- **Result:** One number. The loss coefficient K (no unit), for the speed in the small pipe.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.DIFFUSER_PIPE_REDUCER(d1, d2, l, fd1, fd2)`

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
fprintf('%.12g\n', ricemath.fluidfittings.diffuser_pipe_reducer(0.05, 0.1, 0.3, 0.02, 0.02)
```
```text
0.0338363909227
```

- **Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

### `ENTRANCE_ANGLED`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

- **Call:** `=FLUIDFITTINGS.ENTRANCE_ANGLED(angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | number (one cell or one value) | degrees | Entrance angle in degrees | finite and greater than 0 and at most 90 |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: `angle` is 0 or less, above 90, or not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ENTRANCE_ANGLED(angle)`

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
fprintf('%.12g\n', ricemath.fluidfittings.entrance_angled(45)
```
```text
0.882132034356
```

- **Method:** A formula that uses the cosine of the angle.

### `ENTRANCE_BEVELED`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

- **Call:** `=FLUIDFITTINGS.ENTRANCE_BEVELED(d, l, angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | any length unit (the same for all lengths) | Pipe diameter | finite and positive, in the same length unit as l |
| `l` | number (one cell or one value) | any length unit (the same for all lengths) | Bevel length | finite and nonnegative, in the same length unit as d |
| `angle` | number (one cell or one value) | degrees | Bevel angle in degrees | finite and between 0 and 90 inclusive |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ENTRANCE_BEVELED(d, l, angle)`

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
fprintf('%.12g\n', ricemath.fluidfittings.entrance_beveled(0.1, 0.02, 45)
```
```text
0.310355641155
```

- **Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

### `ENTRANCE_BEVELED_ORIFICE`

- **In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

- **Call:** `=FLUIDFITTINGS.ENTRANCE_BEVELED_ORIFICE(d, d_o, l, angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | any length unit (the same for all lengths) | Pipe diameter | finite and positive, in the same length unit as d_o and l |
| `d_o` | number (one cell or one value) | any length unit (the same for all lengths) | Orifice diameter | finite and positive, at most d, in the same unit |
| `l` | number (one cell or one value) | any length unit (the same for all lengths) | Bevel length | finite and nonnegative, in the same unit as the diameters |
| `angle` | number (one cell or one value) | degrees | Bevel angle in degrees | finite and between 0 and 90 inclusive |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ENTRANCE_BEVELED_ORIFICE(d, d_o, l, angle)`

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
fprintf('%.12g\n', ricemath.fluidfittings.entrance_beveled_orifice(0.1, 0.05, 0.01, 45)
```
```text
1.67890085796
```

- **Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

### `ENTRANCE_DISTANCE`

- **In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

- **Call:** `=FLUIDFITTINGS.ENTRANCE_DISTANCE(d, t)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | any length unit (the same for all lengths) | Pipe diameter | finite and positive, in the same length unit as t |
| `t` | number (one cell or one value) | any length unit (the same for all lengths) | Wall thickness or distance | finite and nonnegative, in the same length unit as d |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: `d` is 0 or less, `t` is below 0, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ENTRANCE_DISTANCE(d, t)`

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
fprintf('%.12g\n', ricemath.fluidfittings.entrance_distance(0.1, 0.02)
```
```text
0.57
```

- **Method:** A curve fit against the distance divided by the diameter.

### `ENTRANCE_ROUNDED`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

- **Call:** `=FLUIDFITTINGS.ENTRANCE_ROUNDED(d, rc)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | any length unit (the same for all lengths) | Pipe diameter | finite and positive, in the same length unit as rc |
| `rc` | number (one cell or one value) | any length unit (the same for all lengths) | Inlet radius | finite and nonnegative, in the same length unit as d |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: `d` is 0 or less, `rc` is below 0, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ENTRANCE_ROUNDED(d, rc)`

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
fprintf('%.12g\n', ricemath.fluidfittings.entrance_rounded(0.1, 0.02)
```
```text
0.114619668651
```

- **Method:** A curve fit against the radius divided by the diameter.

### `ENTRANCE_SHARP`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

- **Call:** `=FLUIDFITTINGS.ENTRANCE_SHARP()`

- **Inputs:**

None. This function takes no argument.

- **Result:** One number. The loss coefficient K (no unit). It is 0.5.

- **Errors:**

  - None. This function does not fail.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ENTRANCE_SHARP()`

- **Inputs:**

None. This function takes no input.

- **Result:** The loss coefficient K (no unit). It is 0.5. The result has the size of the broadcast inputs. It is `double`. It is `single` when any input is `single`, and then the C `_f32` function runs.

- **Errors:**

  - Identifier `ricemath:fluidfittings:invalid_input`. Cause: It does not fail. Correct the input that the message names (`fault.field`).
  - A wrong class, a wrong argument count or a wrong selector also throws. Correct the call.
  - Catch it with `try` and `catch fault`, then read `fault.identifier`. Or use the two-output form `[result, err] = ...`.

- **Example:**

<!-- example-check -->
```matlab
fprintf('%.12g\n', ricemath.fluidfittings.entrance_sharp()
```
```text
0.57
```

- **Method:** Returns the fixed value for a sharp-edged entrance.

### `EXIT_NORMAL`

- **In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

- **Call:** `=FLUIDFITTINGS.EXIT_NORMAL()`

- **Inputs:**

None. This function takes no argument.

- **Result:** One number. The loss coefficient K (no unit). It is 1.

- **Errors:**

  - None. This function does not fail.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.EXIT_NORMAL()`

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
fprintf('%.12g\n', ricemath.fluidfittings.exit_normal()
```
```text
1
```

- **Method:** Returns the fixed value for an exit into a large space.

### `EXPANSION_SUDDEN`

- **In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

- **Call:** `=FLUIDFITTINGS.EXPANSION_SUDDEN(d1, d2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (one cell or one value) | any length unit (the same for all lengths) | Upstream diameter | finite and positive, at most d2, in the same length unit |
| `d2` | number (one cell or one value) | any length unit (the same for all lengths) | Downstream diameter | finite and positive, in the same length unit as d1 |

- **Result:** One number. The loss coefficient K (no unit), for the speed in the small pipe.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.EXPANSION_SUDDEN(d1, d2)`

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
fprintf('%.12g\n', ricemath.fluidfittings.expansion_sudden(0.05, 0.1)
```
```text
0.5625
```

- **Method:** Borda-Carnot momentum balance.

### `DIFFERENTIAL_PRESSURE`

- **In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

- **Call:** `=FLUIDFITTINGS.DIFFERENTIAL_PRESSURE(meter, d, d_o, qm, rho, mu, epsilon)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meter` | number (one cell or one value) | no unit | Integer meter code: 0 OrificeCorner | 1 OrificeFlange, 2 OrificeDAndHalfD; 3 Isa1932Nozzle, 4 LongRadiusNozzle, 5 VenturiNozzle |
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |
| `d_o` | number (one cell or one value) | m | Bore diameter in m | finite and positive, less than d |
| `qm` | number (one cell or one value) | see meaning | Mass flow in kg/s | finite and positive |
| `rho` | number (one cell or one value) | kg/m^3 | Upstream density in kg/m^3 | finite and positive |
| `mu` | number (one cell or one value) | Pa | Dynamic viscosity in Pa s | finite and positive |
| `epsilon` | number (one cell or one value) | no unit | Dimensionless expansibility | finite, greater than 0 and at most 1; 1 for liquids |

- **Result:** One number. The pressure difference in pascals (Pa).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.DIFFERENTIAL_PRESSURE(meter, d, d_o, qm, rho, mu, epsilon)`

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
fprintf('%.12g\n', ricemath.fluidfittings.differential_pressure(0, 0.1, 0.05, 0.5, 1000, 0.001, 1)
```
```text
78.0883159661
```

- **Method:** Solves the meter flow equation directly for the pressure difference.

### `MASS_FLOW`

- **In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

- **Call:** `=FLUIDFITTINGS.MASS_FLOW(meter, d, d_o, dp, rho, mu, epsilon)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meter` | number (one cell or one value) | no unit | Integer meter code: 0 OrificeCorner | 1 OrificeFlange, 2 OrificeDAndHalfD; 3 Isa1932Nozzle, 4 LongRadiusNozzle, 5 VenturiNozzle |
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |
| `d_o` | number (one cell or one value) | m | Bore diameter in m | finite and positive, less than d |
| `dp` | number (one cell or one value) | Pa | Measured differential pressure in Pa | finite and positive |
| `rho` | number (one cell or one value) | kg/m^3 | Upstream density in kg/m^3 | finite and positive |
| `mu` | number (one cell or one value) | Pa | Dynamic viscosity in Pa s | finite and positive |
| `epsilon` | number (one cell or one value) | no unit | Dimensionless expansibility | finite, greater than 0 and at most 1; 1 for liquids |

- **Result:** One number. The mass flow in kilograms per second (kg/s).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps. Correct the argument that the hover message names.
  - `#VALUE!` (`no_convergence`). Cause: the repeated solution did not settle in 100 steps. Check the inputs, or use values nearer to normal use. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.MASS_FLOW(meter, d, d_o, dp, rho, mu, epsilon)`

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
fprintf('%.12g\n', ricemath.fluidfittings.mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1)
```
```text
0.564363239934
```

- **Method:** Repeats a guess of the flow until the discharge coefficient and the flow agree.

### `ISA_1932_NOZZLE_COEFFICIENT`

- **In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `=FLUIDFITTINGS.ISA_1932_NOZZLE_COEFFICIENT(d, d_o, re_d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | any length unit (the same for all lengths) | Pipe diameter | finite and positive, in the same length unit as d_o |
| `d_o` | number (one cell or one value) | any length unit (the same for all lengths) | Throat diameter | finite and positive, less than d, in the same unit |
| `re_d` | number (one cell or one value) | no unit | Dimensionless pipe Reynolds number | finite and positive |

- **Result:** One number. The discharge coefficient (no unit). The function does not check the range of use of the standard.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ISA_1932_NOZZLE_COEFFICIENT(d, d_o, re_d)`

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
fprintf('%.12g\n', ricemath.fluidfittings.isa_1932_nozzle_coefficient(0.1, 0.05, 100000)
```
```text
0.973255060188
```

- **Method:** The equation of ISO 5167-3.

### `LONG_RADIUS_NOZZLE_COEFFICIENT`

- **In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `=FLUIDFITTINGS.LONG_RADIUS_NOZZLE_COEFFICIENT(d, d_o, re_d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | any length unit (the same for all lengths) | Pipe diameter | finite and positive, in the same length unit as d_o |
| `d_o` | number (one cell or one value) | any length unit (the same for all lengths) | Throat diameter | finite and positive, less than d, in the same unit |
| `re_d` | number (one cell or one value) | no unit | Dimensionless pipe Reynolds number | finite and positive |

- **Result:** One number. The discharge coefficient (no unit). The function does not check the range of use of the standard.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.LONG_RADIUS_NOZZLE_COEFFICIENT(d, d_o, re_d)`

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
fprintf('%.12g\n', ricemath.fluidfittings.long_radius_nozzle_coefficient(0.1, 0.05, 100000)
```
```text
0.981898476107
```

- **Method:** The equation of ISO 5167-3.

### `NOZZLE_EXPANSIBILITY`

- **In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `=FLUIDFITTINGS.NOZZLE_EXPANSIBILITY(d, d_o, p1, p2, kappa)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | any length unit (the same for all lengths) | Pipe diameter | finite and positive, in the same length unit as d_o |
| `d_o` | number (one cell or one value) | any length unit (the same for all lengths) | Throat diameter | finite and positive, less than d, in the same unit |
| `p1` | number (one cell or one value) | any pressure unit (the same for both) | Upstream absolute pressure | finite and positive, in the same pressure unit as p2 |
| `p2` | number (one cell or one value) | any length unit (the same for all lengths) | Downstream absolute pressure | finite and positive, at most p1, in the same unit |
| `kappa` | number (one cell or one value) | no unit | Dimensionless isentropic exponent | finite and greater than 1 |

- **Result:** One number. The expansibility factor (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.NOZZLE_EXPANSIBILITY(d, d_o, p1, p2, kappa)`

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
fprintf('%.12g\n', ricemath.fluidfittings.nozzle_expansibility(0.1, 0.05, 200000, 190000, 1.4)
```
```text
0.970563399218
```

- **Method:** The formula of ISO 5167-3.

### `VENTURI_NOZZLE_COEFFICIENT`

- **In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

- **Call:** `=FLUIDFITTINGS.VENTURI_NOZZLE_COEFFICIENT(d, d_o)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | any length unit (the same for all lengths) | Pipe diameter | finite and positive, in the same length unit as d_o |
| `d_o` | number (one cell or one value) | any length unit (the same for all lengths) | Throat diameter | finite and positive, less than d, in the same unit |

- **Result:** One number. The discharge coefficient (no unit). The function does not check the range of use of the standard.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.VENTURI_NOZZLE_COEFFICIENT(d, d_o)`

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
fprintf('%.12g\n', ricemath.fluidfittings.venturi_nozzle_coefficient(0.1, 0.05)
```
```text
0.97713794193
```

- **Method:** The equation of ISO 5167-3.

### `ORIFICE_COEFFICIENT`

- **In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

- **Call:** `=FLUIDFITTINGS.ORIFICE_COEFFICIENT(d, d_o, re_d, taps)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |
| `d_o` | number (one cell or one value) | m | Bore diameter in m | finite and positive, less than d |
| `re_d` | number (one cell or one value) | no unit | Dimensionless pipe Reynolds number | finite and positive |
| `taps` | number (one cell or one value) | no unit | Integer tap code: 0 Corner | 1 Flange, 2 DAndHalfD |

- **Result:** One number. The discharge coefficient (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ORIFICE_COEFFICIENT(d, d_o, re_d, taps)`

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
fprintf('%.12g\n', ricemath.fluidfittings.orifice_coefficient(0.1, 0.05, 100000, 0)
```
```text
0.606873163265
```

- **Method:** The Reader-Harris/Gallagher equation of ISO 5167-2.

### `ORIFICE_COEFFICIENT_FROM_LOSS`

- **In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

- **Call:** `=FLUIDFITTINGS.ORIFICE_COEFFICIENT_FROM_LOSS(d, d_o, k)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |
| `d_o` | number (one cell or one value) | m | Bore diameter in m | finite and positive, less than d |
| `k` | number (one cell or one value) | no unit | Dimensionless loss coefficient on pipe velocity | finite and positive |

- **Result:** One number. The discharge coefficient (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ORIFICE_COEFFICIENT_FROM_LOSS(d, d_o, k)`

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
fprintf('%.12g\n', ricemath.fluidfittings.orifice_coefficient_from_loss(0.1, 0.05, 10)
```
```text
0.958572464614
```

- **Method:** Solves the loss formula of the orifice for the coefficient.

### `ORIFICE_EXPANSIBILITY`

- **In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `=FLUIDFITTINGS.ORIFICE_EXPANSIBILITY(d, d_o, p1, p2, kappa)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |
| `d_o` | number (one cell or one value) | m | Bore diameter in m | finite and positive, at most d |
| `p1` | number (one cell or one value) | Pa | Upstream absolute pressure in Pa | finite and positive |
| `p2` | number (one cell or one value) | Pa | Downstream absolute pressure in Pa | finite and positive, at most p1 |
| `kappa` | number (one cell or one value) | no unit | Dimensionless isentropic exponent | finite and positive |

- **Result:** One number. The expansibility factor (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ORIFICE_EXPANSIBILITY(d, d_o, p1, p2, kappa)`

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
fprintf('%.12g\n', ricemath.fluidfittings.orifice_expansibility(0.1, 0.05, 200000, 190000, 1.4)
```
```text
0.986666478739
```

- **Method:** The formula of ISO 5167-2.

### `ORIFICE_LOSS_COEFFICIENT`

- **In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

- **Call:** `=FLUIDFITTINGS.ORIFICE_LOSS_COEFFICIENT(d, d_o, c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |
| `d_o` | number (one cell or one value) | m | Bore diameter in m | finite and positive, at most d |
| `c` | number (one cell or one value) | no unit | Dimensionless discharge coefficient | finite and positive |

- **Result:** One number. The loss coefficient K (no unit), for the speed in the pipe.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ORIFICE_LOSS_COEFFICIENT(d, d_o, c)`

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
fprintf('%.12g\n', ricemath.fluidfittings.orifice_loss_coefficient(0.1, 0.05, 0.6)
```
```text
30.6027213718
```

- **Method:** The formula of ISO 5167-2.

### `ORIFICE_PRESSURE_LOSS`

- **In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

- **Call:** `=FLUIDFITTINGS.ORIFICE_PRESSURE_LOSS(d, d_o, c, dp)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |
| `d_o` | number (one cell or one value) | m | Bore diameter in m | finite and positive, at most d |
| `c` | number (one cell or one value) | no unit | Dimensionless discharge coefficient | finite and positive |
| `dp` | number (one cell or one value) | Pa | Measured differential pressure in Pa | finite and nonnegative |

- **Result:** One number. The permanent pressure loss in pascals (Pa).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ORIFICE_PRESSURE_LOSS(d, d_o, c, dp)`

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
fprintf('%.12g\n', ricemath.fluidfittings.orifice_pressure_loss(0.1, 0.05, 0.6, 5000)
```
```text
3672.32656462
```

- **Method:** The formula of ISO 5167-2.

### `ORIFICE_QUARTER_CIRCLE_COEFFICIENT`

- **In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

- **Call:** `=FLUIDFITTINGS.ORIFICE_QUARTER_CIRCLE_COEFFICIENT(d, d_o)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |
| `d_o` | number (one cell or one value) | m | Bore diameter in m | finite and positive, less than d |

- **Result:** One number. The discharge coefficient (no unit). The function does not check the range of use.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.ORIFICE_QUARTER_CIRCLE_COEFFICIENT(d, d_o)`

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
fprintf('%.12g\n', ricemath.fluidfittings.orifice_quarter_circle_coefficient(0.1, 0.05)
```
```text
0.801835
```

- **Method:** A fit against the diameter ratio, as in ISO 15377.

### `CV_TO_K`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `=FLUIDFITTINGS.CV_TO_K(cv, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cv` | number (one cell or one value) | US gal/min at 1 psi | US flow coefficient in US gal/min at 1 psi | finite and positive |
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.CV_TO_K(cv, d)`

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
fprintf('%.12g\n', ricemath.fluidfittings.cv_to_k(10, 0.1)
```
```text
2137.00226543
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `CV_TO_KV`

- **In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

- **Call:** `=FLUIDFITTINGS.CV_TO_KV(cv)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cv` | number (one cell or one value) | US gal/min at 1 psi | US flow coefficient in US gal/min at 1 psi | finite and positive |

- **Result:** One number. The metric flow coefficient Kv, in cubic metres per hour at 1 bar.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.CV_TO_KV(cv)`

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
fprintf('%.12g\n', ricemath.fluidfittings.cv_to_kv(10)
```
```text
8.64977655442
```

- **Method:** Multiplies by a fixed unit factor.

### `K_TO_CV`

- **In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

- **Call:** `=FLUIDFITTINGS.K_TO_CV(k, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number (one cell or one value) | no unit | Dimensionless loss coefficient on pipe velocity | finite and positive |
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |

- **Result:** One number. The US flow coefficient Cv.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.K_TO_CV(k, d)`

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
fprintf('%.12g\n', ricemath.fluidfittings.k_to_cv(0.5, 0.1)
```
```text
653.758711671
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `K_TO_KV`

- **In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

- **Call:** `=FLUIDFITTINGS.K_TO_KV(k, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number (one cell or one value) | no unit | Dimensionless loss coefficient on pipe velocity | finite and positive |
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |

- **Result:** One number. The metric flow coefficient Kv.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.K_TO_KV(k, d)`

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
fprintf('%.12g\n', ricemath.fluidfittings.k_to_kv(0.5, 0.1)
```
```text
565.486677646
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `KV_TO_CV`

- **In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

- **Call:** `=FLUIDFITTINGS.KV_TO_CV(kv)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kv` | number (one cell or one value) | m^3/h at 1 bar | Metric flow coefficient in m^3/h at 1 bar | finite and positive |

- **Result:** One number. The US flow coefficient Cv.

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.KV_TO_CV(kv)`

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
fprintf('%.12g\n', ricemath.fluidfittings.kv_to_cv(10)
```
```text
11.5609922835
```

- **Method:** Divides by the same fixed unit factor.

### `KV_TO_K`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `=FLUIDFITTINGS.KV_TO_K(kv, d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kv` | number (one cell or one value) | m^3/h at 1 bar | Metric flow coefficient in m^3/h at 1 bar | finite and positive |
| `d` | number (one cell or one value) | m | Pipe diameter in m | finite and positive |

- **Result:** One number. The loss coefficient K (no unit).

- **Errors:**

  - `#NUM!` (`invalid_input`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that the hover message names.
  - Hover over the cell to read the message.

- **Example:**

<!-- example-check -->
```text
=FLUIDFITTINGS.KV_TO_K(kv, d)`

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
fprintf('%.12g\n', ricemath.fluidfittings.kv_to_k(100, 0.1)
```
```text
15.9887591298
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

## Errors

A failed call shows an Excel error with a hover message. The hover message is the text of the error from the library.

| Excel error | Cause |
|---|---|
| `#NUM!` | An argument is not a finite number or is outside its limits (`invalid_input`), or no value exists (`no_value`). Example hover message: `invalid_input (k): must be finite and greater than 0`. |
| `#VALUE!` | Any other kind of error, for example `bad_call` or `no_convergence`. Example hover message: `bad_call: unknown function name: no_such`. |

`#N/A` is in the type of the error codes, but no call gives it. To correct an error, read the hover message, find the argument it names, and change it to be inside the limits in the function section.

## Number types

- Every argument is one number, and every result is one number in double precision (64 bits). There is no single-precision function in Excel.
- `meter` and `taps` are whole-number codes. `taps` is 0 for corner, 1 for flange, 2 for D and D/2. `meter` is 0, 1 or 2 for an orifice with those taps; 3 for ISA 1932, 4 for long radius, 5 for Venturi nozzle.
- This page shows 12 significant digits.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/validation-report.json) compares the results of the Rust core with an independent reference. It covers 32 functions: 2,905 f64 rows and 2,857 f32 rows. Each row gives the largest error that was found, in units of the machine epsilon of the type (the smallest relative step of that type). The largest error is 27.98 for f64 and 17.93 for f32. Both are for `differential_pressure`. The add-in test replays the rows of the Rust core through the WebAssembly module and the add-in code. These checks show that the code matches the formulas. They do not show how accurate a measurement is.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/CHANGELOG.md).

- **Unreleased:** the Excel add-in and the XLL are in this repository. They have no registry or app store release. You build them from a checkout.
- **0.1.1 (2026-12-08):** the library files that the add-in and the XLL use have f64 functions. You build them from a checkout.
- **0.1.0 (2026-12-08):** first release of the Rust core, which holds the formulas.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-fittings/issues).

## Technical notes

### How it works

- `excel/src/functions.html` is the shared runtime page. It loads `excel/src/register.ts`, which waits for `Office.onReady`, loads the WebAssembly module, calls `setEngine` and associates every id with its function through `CustomFunctions.associate`.
- `excel/src/functions.ts` has one function per id; its JSDoc (`@customfunction`, `@param`, `@returns`) is the source of `excel/generated/functions.json`. `node excel/tools/addin.mjs functions-json --check` fails when the file differs from the JSDoc.
- `excel/src/engine.ts` holds the engine and maps a module error to an Excel error.
- The Rust bits are the `wasm/` crate and the core crate; the add-in has none of its own.

### Build and sideload

These are owner steps. The gate builds the add-in but does not sideload it, and needs no Excel.

1. From the repository root, build: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest.

The URLs in `excel/manifest.xml` are placeholders; replace them before use. The online `office-addin-manifest validate` is a check for the owner; the gate runs only the offline manifest check.

### Lint and tests

The gate steps (in `tools/gate.sh`) are: `functions.json` check, `tsc --strict`, eslint (typescript-eslint strict, no warning), `prettier --check`, the manifest check, the Node tests `excel/tests/*.test.ts` (`node:test`, no Excel needed) and the add-in build.

The host tools are in a prefix. Install them once:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

An exception to a lint rule is one line before the code, with a named rule and a reason: `// eslint-disable-next-line <rule> -- <reason>`. The gate refuses any other form of `eslint-disable`.

### Example

`excel/examples/example.ts` calls five functions of different modules and shows two error cells, as an Excel user sees them. Run it with the built module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_fluid_fittings_wasm.wasm
```

`excel/tests/docs.test.ts` runs it and compares its output with the block below, and compares the source with the `ts` block.

<!-- expected output of excel/examples/example.ts -->
```text
=FLUIDFITTINGS.CV_TO_KV(10) -> 8.64977655442
=FLUIDFITTINGS.PRESSURE_DROP(0.5, 998, 2) -> 998
=FLUIDFITTINGS.EXPANSION_SUDDEN(0.05, 0.1) -> 0.5625
=FLUIDFITTINGS.BEND_MITER(45) -> 0.304196330927
=FLUIDFITTINGS.ORIFICE_COEFFICIENT(0.1, 0.05, 100000, 0) -> 0.606873163265
=FLUIDFITTINGS.K_TO_KV(-1, 0.1) -> #NUM!: invalid_input (k): must be finite and greater than 0
=FLUIDFITTINGS.<unknown call>() -> #VALUE!: bad_call: unknown function name: no_such
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/fluid-fittings.js";
import { call, engine, setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

const path = process.argv[2];
if (path === undefined) throw new Error("usage: example.ts <path of the wasm module>");
setEngine(await load(await readFile(path)));

/** A value as a cell shows it: 12 significant digits. */
function shown(value: number): string {
  return String(Number(value.toPrecision(12)));
}

/** One row of the table: the formula and what the cell shows. */
function cell(formula: string, run: () => number): string {
  try {
    return `${formula} -> ${shown(run())}`;
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    return `${formula} -> ${error.message}`;
  }
}

const rows: string[] = [
  cell("=FLUIDFITTINGS.CV_TO_KV(10)", () => fn.cv_to_kv(10)),
  cell("=FLUIDFITTINGS.PRESSURE_DROP(0.5, 998, 2)", () => fn.pressure_drop(0.5, 998, 2)),
  cell("=FLUIDFITTINGS.EXPANSION_SUDDEN(0.05, 0.1)", () => fn.expansion_sudden(0.05, 0.1)),
  cell("=FLUIDFITTINGS.BEND_MITER(45)", () => fn.bend_miter(45)),
  cell("=FLUIDFITTINGS.ORIFICE_COEFFICIENT(0.1, 0.05, 100000, 0)", () =>
    fn.orifice_coefficient(0.1, 0.05, 100000, 0),
  ),
  cell("=FLUIDFITTINGS.K_TO_KV(-1, 0.1)", () => fn.k_to_kv(-1, 0.1)),
  cell("=FLUIDFITTINGS.<unknown call>()", () => call(() => engine().f64.call("no_such", []))),
];
console.log(rows.join("\n"));
```

The XLL route has its own page, [docs/excel-xll.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel-xll.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
