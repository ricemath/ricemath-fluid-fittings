# ricemath-fluid-fittings for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

## What this library does

This package lets a PHP program calculate the pressure loss of pipe fittings and the flow of flow meters. It has one static method for each function of the C library `ricemath-fluid-fittings-capi`. The package uses the FFI extension of PHP to call that library. It has no other dependency.

You need PHP 8.2 or later with `ext-ffi`. The code runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and it prints no message.

Each method has up to five forms:

- `name(...)`: `float` inputs, computed in double precision. It returns a `float`.
- `nameF32(...)`: the same, computed in single precision.
- `nameMeasured(...)`: each real input is a `Measured` (a value and a standard deviation). It returns a `MeasuredResult`.
- `nameF32Measured(...)`: the single precision form of the call above.
- `namePropagate(...)`: inputs as lists, with an optional correlation matrix. It returns a `PropagateResult` with the gradient.

## Install

The package is not on a package index. Copy the `php/` folder of this repository and build the C library with cargo. Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-fluid-fittings-capi
```

The C library is in `target/release/`: `libricemath_fluid_fittings_capi.so` on Linux, `libricemath_fluid_fittings_capi.dylib` on macOS and `ricemath_fluid_fittings_capi.dll` on Windows.

Copy the `php/` folder into your project, for example to `libs/fluid-fittings/`. Add it as a Composer path repository in the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "libs/fluid-fittings"}],
    "require": {"ricemath/fluid-fittings": "*"}
}
```

Then run `composer update ricemath/fluid-fittings`. Without Composer, load the classes of `php/src/` with your own autoloader. The namespace is `RiceMath\FluidFittings`.

The loader looks for the C library in this order:

1. The environment variable `RICEMATH_FLUID_FITTINGS_LIB`: the path of the library file.
2. The folder `lib/` of the package (`php/lib/`).
3. The search of the system (the name of the file alone).

When no place works, the exception names each place that it tried.

### The FFI extension

The FFI extension must be on, and `ffi.enable` must allow it. In the PHP command line the default is `ffi.enable=1`, so it works at once. A web server is different. The default value of `ffi.enable` is `preload`: FFI works only in a file that PHP preloads. For a web server, choose one of these:

- Set `ffi.enable=1` in `php.ini`. This is the simple way. Any script of the server can then use FFI, so use it only for a server that you control.
- Keep `ffi.enable=preload` and set `opcache.preload` to a file of yours that loads the classes of this package. Preload needs OPcache. Check the setting with `php -r 'var_dump(ini_get("ffi.enable"));'`.

To test a command line program, use `php -d ffi.enable=1 your_program.php`.

## Quick start

A complete program:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\FluidFittings\FluidFittings;
use RiceMath\FluidFittings\Measured;

$plain = FluidFittings::cvToK(10.0, 0.05);
$measured = FluidFittings::cvToKMeasured(new Measured(10.0, 0.5), Measured::exact(0.05));
printf("%.6f\n", $plain);
printf("%.6f\n", $measured->value);
printf("%.6f\n", $measured->stdDev);
echo implode(', ', FluidFittings::entranceAngledMeasured(new Measured(89.9, 0.1))->warnings), "\n";
```

Output:

```text
133.562642
133.562642
13.356264
near_limit: angle
```

## Errors

When the C library rejects an input, the method throws `FluidFittingsException`. It extends `RuntimeException`. The exception has these public fields:

- `kind`: an `ErrorKind` (`InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, `Unavailable` or `LibraryNotFound`);
- `status`: the status code of the C library, or 0;
- `field`: the name of the argument that is wrong, or an empty text;
- `argumentPosition`: the place of that argument, from 0, or `null`;
- `reason`: the reason in words, or an empty text;
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: a number, or `null` when the C library did not set it.

A program that shows an error:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\FluidFittings\FluidFittings;
use RiceMath\FluidFittings\FluidFittingsException;

try {
    FluidFittings::contractionSudden(-0.1, 0.05);
} catch (FluidFittingsException $e) {
    echo $e->kind->value, "\n", $e->field, "\n", $e->reason, "\n";
}
```

Output:

```text
invalid_input
d1
must be finite and greater than 0
```

When a list of inputs has the wrong length, the `Propagate` methods throw `InvalidArgumentException`.

## Results with a standard deviation

A method with `Measured` in its name takes a `Measured` for each real input. A `Measured` is a value and its standard deviation. For an input that you know exactly, use `Measured::exact(10.0)`: its standard deviation is 0. The meter and the taps stay plain: use the enums `Meter` and `Taps`.

The method returns a `MeasuredResult` with these fields:

- `value` and `stdDev`: the result and its standard deviation. The value has the same bits as the plain call.
- `note`: the note of the C library. 0 means that there is nothing to report.
- `available`: `false` when the library cannot give a result. Then `value` and `stdDev` are `NAN`.
- `warnings`: a list of texts. `near_limit: angle` means that the input `angle` is within two standard deviations of a limit of its range. The call still gives the result. Always read `warnings` and `available`.

When the nominal value of an input is outside its range, the method throws `FluidFittingsException`, as the plain call does.

A `Propagate` method takes the real inputs and their standard deviations as two lists, and an optional correlation matrix (row by row, `null` for no correlation). It returns a `PropagateResult`: the same fields as a `MeasuredResult`, and `gradient`, the derivative of the value for each real input.

## Functions

Each function is a static method of `FluidFittings`. The names are in camelCase: `cv_to_k` is `cvToK`. The meter is the enum `Meter` and the taps are the enum `Taps`. The methods `errorKind`, `errorKindName`, `noteText` and `version` give the text and the numbers of the C library. Use the table to find the inputs and the result of each method. A method has no array or callback argument, except the `Propagate` forms.

The functions `cv_to_kv`, `kv_to_k`, `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient` and `venturi_nozzle_coefficient` are withdrawn. They give no value. See [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

<!-- BEGIN generated functions: tools/gen_php.py -->

| PHP methods | Inputs | Result |
|---|---|---|
| `cvToKv`, `cvToKvF32`, `cvToKvPropagate`, `cvToKvMeasured`, `cvToKvF32Measured` | `cv` (US gallons per minute at 1 psi) | The metric flow coefficient Kv, in cubic metres per hour at 1 bar. |
| `kvToCv`, `kvToCvF32`, `kvToCvPropagate`, `kvToCvMeasured`, `kvToCvF32Measured` | `kv` (cubic metres per hour at 1 bar) | The US flow coefficient Cv. |
| `kToKv`, `kToKvF32`, `kToKvPropagate`, `kToKvMeasured`, `kToKvF32Measured` | `k` (no unit); `d` (metres) | The metric flow coefficient Kv. |
| `kvToK`, `kvToKF32`, `kvToKPropagate`, `kvToKMeasured`, `kvToKF32Measured` | `kv` (cubic metres per hour at 1 bar); `d` (metres) | The loss coefficient K (no unit). |
| `kToCv`, `kToCvF32`, `kToCvPropagate`, `kToCvMeasured`, `kToCvF32Measured` | `k` (no unit); `d` (metres) | The US flow coefficient Cv. |
| `cvToK`, `cvToKF32`, `cvToKPropagate`, `cvToKMeasured`, `cvToKF32Measured` | `cv` (US gallons per minute at 1 psi); `d` (metres) | The loss coefficient K (no unit). |
| `changeKBasis`, `changeKBasisF32`, `changeKBasisPropagate`, `changeKBasisMeasured`, `changeKBasisF32Measured` | `k1` (no unit); `d1` (any one length unit); `d2` (same unit) | The loss coefficient K for the new pipe (no unit). |
| `pressureDrop`, `pressureDropF32`, `pressureDropPropagate`, `pressureDropMeasured`, `pressureDropF32Measured` | `k` (no unit); `rho` (kg/m^3); `v` (m/s) | The pressure drop in pascals (Pa). |
| `kFromPressureDrop`, `kFromPressureDropF32`, `kFromPressureDropPropagate`, `kFromPressureDropMeasured`, `kFromPressureDropF32Measured` | `dp` (Pa); `rho` (kg/m^3); `v` (m/s) | The loss coefficient K (no unit). |
| `expansionSudden`, `expansionSuddenF32`, `expansionSuddenPropagate`, `expansionSuddenMeasured`, `expansionSuddenF32Measured` | `d1` (any one length unit); `d2` (same unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `entranceSharp`, `entranceSharpF32` | none | The loss coefficient K (no unit). It is 0.57. |
| `exitNormal`, `exitNormalF32` | none | The loss coefficient K (no unit). It is 1. |
| `entranceRounded`, `entranceRoundedF32`, `entranceRoundedPropagate`, `entranceRoundedMeasured`, `entranceRoundedF32Measured` | `d` (any one length unit); `rc` (same unit) | The loss coefficient K (no unit). |
| `entranceAngled`, `entranceAngledF32`, `entranceAngledPropagate`, `entranceAngledMeasured`, `entranceAngledF32Measured` | `angle` (degrees) | The loss coefficient K (no unit). |
| `entranceBeveled`, `entranceBeveledF32`, `entranceBeveledPropagate`, `entranceBeveledMeasured`, `entranceBeveledF32Measured` | `d` (any one length unit); `l` (same unit); `angle` (degrees) | The loss coefficient K (no unit). |
| `entranceDistance`, `entranceDistanceF32`, `entranceDistancePropagate`, `entranceDistanceMeasured`, `entranceDistanceF32Measured` | `d` (any one length unit); `t` (same unit) | The loss coefficient K (no unit). |
| `contractionSudden`, `contractionSuddenF32`, `contractionSuddenPropagate`, `contractionSuddenMeasured`, `contractionSuddenF32Measured` | `d1` (any one length unit); `d2` (same unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `contractionRounded`, `contractionRoundedF32`, `contractionRoundedPropagate`, `contractionRoundedMeasured`, `contractionRoundedF32Measured` | `d1` (any one length unit); `d2` (same unit); `rc` (same unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `contractionConical`, `contractionConicalF32`, `contractionConicalPropagate`, `contractionConicalMeasured`, `contractionConicalF32Measured` | `d1` (any one length unit); `d2` (same unit); `angle` (degrees); `fd` (no unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `diffuserConical`, `diffuserConicalF32`, `diffuserConicalPropagate`, `diffuserConicalMeasured`, `diffuserConicalF32Measured` | `d1` (any one length unit); `d2` (same unit); `angle` (degrees); `fd` (no unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `bendRounded`, `bendRoundedF32`, `bendRoundedPropagate`, `bendRoundedMeasured`, `bendRoundedF32Measured` | `d` (any one length unit); `rc` (same unit); `angle` (degrees); `fd` (no unit) | The loss coefficient K (no unit). |
| `bendMiter`, `bendMiterF32`, `bendMiterPropagate`, `bendMiterMeasured`, `bendMiterF32Measured` | `angle` (degrees) | The loss coefficient K (no unit). |
| `orificeExpansibility`, `orificeExpansibilityF32`, `orificeExpansibilityPropagate`, `orificeExpansibilityMeasured`, `orificeExpansibilityF32Measured` | `d` (any one length unit); `d_o` (same unit); `p1` (any one pressure unit); `p2` (same unit); `kappa` (no unit) | The expansibility factor (no unit). |
| `orificePressureLoss`, `orificePressureLossF32`, `orificePressureLossPropagate`, `orificePressureLossMeasured`, `orificePressureLossF32Measured` | `d` (metres); `d_o` (metres); `c` (no unit); `dp` (Pa) | The permanent pressure loss in pascals (Pa). |
| `orificeLossCoefficient`, `orificeLossCoefficientF32`, `orificeLossCoefficientPropagate`, `orificeLossCoefficientMeasured`, `orificeLossCoefficientF32Measured` | `d` (any one length unit); `d_o` (same unit); `c` (no unit) | The loss coefficient K (no unit), for the speed in the pipe. |
| `isa1932NozzleCoefficient`, `isa1932NozzleCoefficientF32`, `isa1932NozzleCoefficientPropagate`, `isa1932NozzleCoefficientMeasured`, `isa1932NozzleCoefficientF32Measured` | `d` (any one length unit); `d_o` (same unit); `re_d` (no unit) | The discharge coefficient (no unit). The function does not check the range of use of the standard. |
| `longRadiusNozzleCoefficient`, `longRadiusNozzleCoefficientF32`, `longRadiusNozzleCoefficientPropagate`, `longRadiusNozzleCoefficientMeasured`, `longRadiusNozzleCoefficientF32Measured` | `d` (any one length unit); `d_o` (same unit); `re_d` (no unit) | The discharge coefficient (no unit). The function does not check the range of use of the standard. |
| `venturiNozzleCoefficient`, `venturiNozzleCoefficientF32`, `venturiNozzleCoefficientPropagate`, `venturiNozzleCoefficientMeasured`, `venturiNozzleCoefficientF32Measured` | `d` (any one length unit); `d_o` (same unit) | The discharge coefficient (no unit). The function does not check the range of use of the standard. |
| `nozzleExpansibility`, `nozzleExpansibilityF32`, `nozzleExpansibilityPropagate`, `nozzleExpansibilityMeasured`, `nozzleExpansibilityF32Measured` | `d` (any one length unit); `d_o` (same unit); `p1` (any one pressure unit); `p2` (same unit); `kappa` (no unit) | The expansibility factor (no unit). |
| `orificeCoefficient`, `orificeCoefficientF32`, `orificeCoefficientPropagate` | `d` (metres); `d_o` (metres); `re_d` (no unit); `taps` (no unit) | The discharge coefficient (no unit). |
| `massFlow`, `massFlowF32`, `massFlowPropagate` | `meter` (no unit); `d` (metres); `d_o` (metres); `dp` (Pa); `rho` (kg/m^3); `mu` (Pa s); `epsilon` (no unit) | The mass flow in kilograms per second (kg/s). |
| `differentialPressure`, `differentialPressureF32`, `differentialPressurePropagate` | `meter` (no unit); `d` (metres); `d_o` (metres); `qm` (kg/s); `rho` (kg/m^3); `mu` (Pa s); `epsilon` (no unit) | The pressure difference in pascals (Pa). |
| `contractionBeveled`, `contractionBeveledF32`, `contractionBeveledPropagate`, `contractionBeveledMeasured`, `contractionBeveledF32Measured` | `d1` (any one length unit); `d2` (same unit); `l` (same unit); `angle` (degrees) | The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`. |
| `diffuserCurved`, `diffuserCurvedF32`, `diffuserCurvedPropagate`, `diffuserCurvedMeasured`, `diffuserCurvedF32Measured` | `d1` (any one length unit); `d2` (same unit); `l` (same unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `diffuserPipeReducer`, `diffuserPipeReducerF32`, `diffuserPipeReducerPropagate`, `diffuserPipeReducerMeasured`, `diffuserPipeReducerF32Measured` | `d1` (any one length unit); `d2` (same unit); `l` (same unit); `fd1` (no unit); `fd2` (no unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `entranceBeveledOrifice`, `entranceBeveledOrificeF32`, `entranceBeveledOrificePropagate`, `entranceBeveledOrificeMeasured`, `entranceBeveledOrificeF32Measured` | `d` (any one length unit); `d_o` (same unit); `l` (same unit); `angle` (degrees) | The loss coefficient K (no unit). |
| `orificeQuarterCircleCoefficient`, `orificeQuarterCircleCoefficientF32`, `orificeQuarterCircleCoefficientPropagate`, `orificeQuarterCircleCoefficientMeasured`, `orificeQuarterCircleCoefficientF32Measured` | `d` (metres); `d_o` (metres) | The discharge coefficient (no unit). The function does not check the range of use. |
| `orificeCoefficientFromLoss`, `orificeCoefficientFromLossF32`, `orificeCoefficientFromLossPropagate`, `orificeCoefficientFromLossMeasured`, `orificeCoefficientFromLossF32Measured` | `d` (any one length unit); `d_o` (same unit); `k` (no unit) | The discharge coefficient (no unit). |
| `errorKind` | `code` | Fixed functions: The kind of a status code (`code & 255`). |
| `errorKindName` | `code` | Fixed functions: The name of the kind of a status code, as a static C string. |
| `version` |  | Fixed functions: The version of the core crate, as a static C string. |
| `noteText` | `note` | The static text of a note (0 gives "no issue"). |

### cvToKv

**In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

**Withdrawn:** see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). It gives no value.

**PHP methods:** `cvToKv`, `cvToKvF32`, `cvToKvPropagate`, `cvToKvMeasured`, `cvToKvF32Measured`.

### kvToCv

**In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

**Withdrawn:** see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). It gives no value.

**PHP methods:** `kvToCv`, `kvToCvF32`, `kvToCvPropagate`, `kvToCvMeasured`, `kvToCvF32Measured`.

### kToKv

**In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

**Withdrawn:** see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). It gives no value.

**PHP methods:** `kToKv`, `kToKvF32`, `kToKvPropagate`, `kToKvMeasured`, `kToKvF32Measured`.

### kvToK

**In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Withdrawn:** see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). It gives no value.

**PHP methods:** `kvToK`, `kvToKF32`, `kvToKPropagate`, `kvToKMeasured`, `kvToKF32Measured`.

### kToCv

**In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

**PHP methods:** `kToCv`, `kToCvF32`, `kToCvPropagate`, `kToCvMeasured`, `kToCvF32Measured`.

### cvToK

**In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

**PHP methods:** `cvToK`, `cvToKF32`, `cvToKPropagate`, `cvToKMeasured`, `cvToKF32Measured`.

### changeKBasis

**In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

**PHP methods:** `changeKBasis`, `changeKBasisF32`, `changeKBasisPropagate`, `changeKBasisMeasured`, `changeKBasisF32Measured`.

### pressureDrop

**In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

**PHP methods:** `pressureDrop`, `pressureDropF32`, `pressureDropPropagate`, `pressureDropMeasured`, `pressureDropF32Measured`.

### kFromPressureDrop

**In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

**PHP methods:** `kFromPressureDrop`, `kFromPressureDropF32`, `kFromPressureDropPropagate`, `kFromPressureDropMeasured`, `kFromPressureDropF32Measured`.

### expansionSudden

**In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

**PHP methods:** `expansionSudden`, `expansionSuddenF32`, `expansionSuddenPropagate`, `expansionSuddenMeasured`, `expansionSuddenF32Measured`.

### entranceSharp

**In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

**PHP methods:** `entranceSharp`, `entranceSharpF32`.

### exitNormal

**In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

**PHP methods:** `exitNormal`, `exitNormalF32`.

### entranceRounded

**In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

**PHP methods:** `entranceRounded`, `entranceRoundedF32`, `entranceRoundedPropagate`, `entranceRoundedMeasured`, `entranceRoundedF32Measured`.

### entranceAngled

**In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

**PHP methods:** `entranceAngled`, `entranceAngledF32`, `entranceAngledPropagate`, `entranceAngledMeasured`, `entranceAngledF32Measured`.

### entranceBeveled

**In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

**PHP methods:** `entranceBeveled`, `entranceBeveledF32`, `entranceBeveledPropagate`, `entranceBeveledMeasured`, `entranceBeveledF32Measured`.

### entranceDistance

**In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

**PHP methods:** `entranceDistance`, `entranceDistanceF32`, `entranceDistancePropagate`, `entranceDistanceMeasured`, `entranceDistanceF32Measured`.

### contractionSudden

**In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

**PHP methods:** `contractionSudden`, `contractionSuddenF32`, `contractionSuddenPropagate`, `contractionSuddenMeasured`, `contractionSuddenF32Measured`.

### contractionRounded

**In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

**PHP methods:** `contractionRounded`, `contractionRoundedF32`, `contractionRoundedPropagate`, `contractionRoundedMeasured`, `contractionRoundedF32Measured`.

### contractionConical

**In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

**PHP methods:** `contractionConical`, `contractionConicalF32`, `contractionConicalPropagate`, `contractionConicalMeasured`, `contractionConicalF32Measured`.

### diffuserConical

**In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

**PHP methods:** `diffuserConical`, `diffuserConicalF32`, `diffuserConicalPropagate`, `diffuserConicalMeasured`, `diffuserConicalF32Measured`.

### bendRounded

**In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

**PHP methods:** `bendRounded`, `bendRoundedF32`, `bendRoundedPropagate`, `bendRoundedMeasured`, `bendRoundedF32Measured`.

### bendMiter

**In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

**PHP methods:** `bendMiter`, `bendMiterF32`, `bendMiterPropagate`, `bendMiterMeasured`, `bendMiterF32Measured`.

### orificeExpansibility

**In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

**PHP methods:** `orificeExpansibility`, `orificeExpansibilityF32`, `orificeExpansibilityPropagate`, `orificeExpansibilityMeasured`, `orificeExpansibilityF32Measured`.

### orificePressureLoss

**In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

**PHP methods:** `orificePressureLoss`, `orificePressureLossF32`, `orificePressureLossPropagate`, `orificePressureLossMeasured`, `orificePressureLossF32Measured`.

### orificeLossCoefficient

**In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

**PHP methods:** `orificeLossCoefficient`, `orificeLossCoefficientF32`, `orificeLossCoefficientPropagate`, `orificeLossCoefficientMeasured`, `orificeLossCoefficientF32Measured`.

### isa1932NozzleCoefficient

**In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

**Withdrawn:** see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). It gives no value.

**PHP methods:** `isa1932NozzleCoefficient`, `isa1932NozzleCoefficientF32`, `isa1932NozzleCoefficientPropagate`, `isa1932NozzleCoefficientMeasured`, `isa1932NozzleCoefficientF32Measured`.

### longRadiusNozzleCoefficient

**In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

**Withdrawn:** see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). It gives no value.

**PHP methods:** `longRadiusNozzleCoefficient`, `longRadiusNozzleCoefficientF32`, `longRadiusNozzleCoefficientPropagate`, `longRadiusNozzleCoefficientMeasured`, `longRadiusNozzleCoefficientF32Measured`.

### venturiNozzleCoefficient

**In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

**Withdrawn:** see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). It gives no value.

**PHP methods:** `venturiNozzleCoefficient`, `venturiNozzleCoefficientF32`, `venturiNozzleCoefficientPropagate`, `venturiNozzleCoefficientMeasured`, `venturiNozzleCoefficientF32Measured`.

### nozzleExpansibility

**In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

**PHP methods:** `nozzleExpansibility`, `nozzleExpansibilityF32`, `nozzleExpansibilityPropagate`, `nozzleExpansibilityMeasured`, `nozzleExpansibilityF32Measured`.

### orificeCoefficient

**In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

**PHP methods:** `orificeCoefficient`, `orificeCoefficientF32`, `orificeCoefficientPropagate`.

### massFlow

**In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

**PHP methods:** `massFlow`, `massFlowF32`, `massFlowPropagate`.

### differentialPressure

**In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

**PHP methods:** `differentialPressure`, `differentialPressureF32`, `differentialPressurePropagate`.

### contractionBeveled

**In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

**PHP methods:** `contractionBeveled`, `contractionBeveledF32`, `contractionBeveledPropagate`, `contractionBeveledMeasured`, `contractionBeveledF32Measured`.

### diffuserCurved

**In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

**PHP methods:** `diffuserCurved`, `diffuserCurvedF32`, `diffuserCurvedPropagate`, `diffuserCurvedMeasured`, `diffuserCurvedF32Measured`.

### diffuserPipeReducer

**In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

**PHP methods:** `diffuserPipeReducer`, `diffuserPipeReducerF32`, `diffuserPipeReducerPropagate`, `diffuserPipeReducerMeasured`, `diffuserPipeReducerF32Measured`.

### entranceBeveledOrifice

**In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

**PHP methods:** `entranceBeveledOrifice`, `entranceBeveledOrificeF32`, `entranceBeveledOrificePropagate`, `entranceBeveledOrificeMeasured`, `entranceBeveledOrificeF32Measured`.

### orificeQuarterCircleCoefficient

**In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

**Withdrawn:** see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). It gives no value.

**PHP methods:** `orificeQuarterCircleCoefficient`, `orificeQuarterCircleCoefficientF32`, `orificeQuarterCircleCoefficientPropagate`, `orificeQuarterCircleCoefficientMeasured`, `orificeQuarterCircleCoefficientF32Measured`.

### orificeCoefficientFromLoss

**In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

**PHP methods:** `orificeCoefficientFromLoss`, `orificeCoefficientFromLossF32`, `orificeCoefficientFromLossPropagate`, `orificeCoefficientFromLossMeasured`, `orificeCoefficientFromLossF32Measured`.

<!-- END generated functions -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
