# @ricemath/fluid-fittings, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. A pipe is not always straight and smooth. It has bends, valves, and places where it gets wider or narrower. Each of these parts takes some pressure away from the flow. This library tells you how much. A plant designer, a plumber or a student uses it to choose a pump or a pipe size. For example, you have a bend with a known turn angle and radius, and you want to know how much pressure it takes. You call `bend_rounded` with the pipe size, the radius and the angle, and it gives you a number that you use in your pressure sum. The library also helps you read a flow meter. You give it the pressure difference that the meter shows, and it gives you the flow.

This package has all these calculations as JavaScript functions. It has type declarations for TypeScript. It runs the Rust library as a WebAssembly module (a small program that runs in Node and in a browser). The package computes nothing in JavaScript.

## Install

```sh
npm install @ricemath/fluid-fittings
```

- Package: `@ricemath/fluid-fittings` on npm. The latest release is 0.1.1 (2026-12-12).
- Node: use Node 22 or later. A modern browser also works.
- Platforms: any platform that has Node 22 or a browser. The module needs no native code.
- The package is an ES module only. Use `import`, not `require`.

```js
import { load, FluidFittingsError, STATUS } from '@ricemath/fluid-fittings';
```

## Quick start

Node. This program gets a result:

```js
import { load } from '@ricemath/fluid-fittings';

const m = await load();
console.log(m.f64.cvToK(10, 0.1));
console.log(m.f64.expansionSudden(0.05, 0.1));
```

It prints:

```text
2137.0022654286386
0.5625
```

This program shows an error. A bad input throws `FluidFittingsError`:

```js
import { load, FluidFittingsError } from '@ricemath/fluid-fittings';

const m = await load();
try {
  m.f64.expansionSudden(-1, 0.1);
} catch (e) {
  if (!(e instanceof FluidFittingsError)) throw e;
  console.log(e.status, e.code, e.input);
  console.log(e.reason);
}
```

It prints:

```text
257 invalid_input d1
must be finite and greater than 0
```

Browser. Call `load()` with no argument. The browser fetches `fluid-fittings.wasm` from the folder of `fluid-fittings.js`.
A bundler can move the `.wasm` file. Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/fluid-fittings';

const bytes = await (await fetch('/assets/fluid-fittings.wasm')).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compile(bytes));
console.log(m.f64.cvToK(10, 0.1));
```

## Functions

Withdrawn: see [WITHDRAWN.md](../../docs/WITHDRAWN.md). These functions give no value: `cv_to_kv`.

`load()` gives an object `m` with `version`, `exports`, `functionNames`, `f64` and `f32`.
Each of `f64` and `f32` has `call(name, args)` and one camelCase member for each function.
Arguments are positional numbers. Every function gives one number.
`call(name, args)` takes the name in snake_case, for example `m.f64.call('cv_to_kv', [10])`.

| Group | Functions |
|---|---|
| Valve ratings | [`cvToKv`](#cvtokv), [`kvToCv`](#kvtocv), [`kToKv`](#ktokv), [`kvToK`](#kvtok), [`kToCv`](#ktocv), [`cvToK`](#cvtok) Withdrawn: see [WITHDRAWN.md](../../docs/WITHDRAWN.md) for `cvToKv`, `kToKv`, `kvToCv`, `kvToK`. |
| Pressure drop and basis | [`changeKBasis`](#changekbasis), [`pressureDrop`](#pressuredrop), [`kFromPressureDrop`](#kfrompressuredrop) |
| Changes of pipe size | [`expansionSudden`](#expansionsudden), [`contractionSudden`](#contractionsudden), [`contractionRounded`](#contractionrounded), [`contractionConical`](#contractionconical), [`contractionBeveled`](#contractionbeveled), [`diffuserConical`](#diffuserconical), [`diffuserCurved`](#diffusercurved), [`diffuserPipeReducer`](#diffuserpipereducer) |
| Entrances and exits | [`entranceSharp`](#entrancesharp), [`entranceRounded`](#entrancerounded), [`entranceAngled`](#entranceangled), [`entranceBeveled`](#entrancebeveled), [`entranceBeveledOrifice`](#entrancebeveledorifice), [`entranceDistance`](#entrancedistance), [`exitNormal`](#exitnormal) |
| Bends | [`bendRounded`](#bendrounded), [`bendMiter`](#bendmiter) |
| Orifice plates | [`orificeCoefficient`](#orificecoefficient), [`orificeExpansibility`](#orificeexpansibility), [`orificePressureLoss`](#orificepressureloss), [`orificeLossCoefficient`](#orificelosscoefficient), [`orificeQuarterCircleCoefficient`](#orificequartercirclecoefficient), [`orificeCoefficientFromLoss`](#orificecoefficientfromloss) Withdrawn: see [WITHDRAWN.md](../../docs/WITHDRAWN.md) for `orificeQuarterCircleCoefficient`. |
| Nozzles | [`isa1932NozzleCoefficient`](#isa1932nozzlecoefficient), [`longRadiusNozzleCoefficient`](#longradiusnozzlecoefficient), [`venturiNozzleCoefficient`](#venturinozzlecoefficient), [`nozzleExpansibility`](#nozzleexpansibility) Withdrawn: see [WITHDRAWN.md](../../docs/WITHDRAWN.md) for `isa1932NozzleCoefficient`, `longRadiusNozzleCoefficient`, `venturiNozzleCoefficient`. |
| Flow through a meter | [`massFlow`](#massflow), [`differentialPressure`](#differentialpressure) |

### `cvToKv`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

- **Call:** `m.f64.cvToKv(cv: number): number`. The form `m.f32.cvToKv` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cv` | `number` | US gallons per minute at 1 psi | US flow coefficient | more than 0 |

- **Result:** The metric flow coefficient Kv, in cubic metres per hour at 1 bar. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. An input is not a finite number (NaN or infinity), or it is outside the range above. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
for (const f of [m.f64, m.f32]) {
  try {
    f.cvToKv(10);
  } catch (e) {
    console.log(e.code, e.reason);
  }
}
```

Printed result (first line `f64`, second line `f32`):

```text
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
```

- **Method:** Multiplies by a fixed unit factor.

### `kvToCv`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

- **Call:** `m.f64.kvToCv(kv: number): number`. The form `m.f32.kvToCv` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kv` | `number` | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |

- **Result:** The US flow coefficient Cv. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. An input is not a finite number (NaN or infinity), or it is outside the range above. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
for (const f of [m.f64, m.f32]) {
  try {
    f.kvToCv(8.65);
  } catch (e) {
    console.log(e.code, e.reason);
  }
}
```

Printed result (first line `f64`, second line `f32`):

```text
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
```

- **Method:** Divides by the same fixed unit factor.

### `kToKv`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

- **Call:** `m.f64.kToKv(k: number, d: number): number`. The form `m.f32.kToKv` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | no unit | loss coefficient | more than 0 |
| `d` | `number` | metres | inside diameter of the pipe | more than 0 |

- **Result:** The metric flow coefficient Kv. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. An input is not a finite number (NaN or infinity), or it is outside the range above. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
for (const f of [m.f64, m.f32]) {
  try {
    f.kToKv(2.5, 0.1);
  } catch (e) {
    console.log(e.code, e.reason);
  }
}
```

Printed result (first line `f64`, second line `f32`):

```text
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `kvToK`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `m.f64.kvToK(kv: number, d: number): number`. The form `m.f32.kvToK` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kv` | `number` | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |
| `d` | `number` | metres | inside diameter of the pipe | more than 0 |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. An input is not a finite number (NaN or infinity), or it is outside the range above. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
for (const f of [m.f64, m.f32]) {
  try {
    f.kvToK(50, 0.1);
  } catch (e) {
    console.log(e.code, e.reason);
  }
}
```

Printed result (first line `f64`, second line `f32`):

```text
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `kToCv`

- **In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

- **Call:** `m.f64.kToCv(k: number, d: number): number`. The form `m.f32.kToCv` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | no unit | loss coefficient | more than 0 |
| `d` | `number` | metres | inside diameter of the pipe | more than 0 |

- **Result:** The US flow coefficient Cv. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. An input is not a finite number (NaN or infinity), or it is outside the range above. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.kToCv(2.5, 0.1));
console.log(m.f32.kToCv(2.5, 0.1));
```

Printed result (first line `f64`, second line `f32`):

```text
292.369784035809
292.3697814941406
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `cvToK`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `m.f64.cvToK(cv: number, d: number): number`. The form `m.f32.cvToK` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cv` | `number` | US gallons per minute at 1 psi | US flow coefficient | more than 0 |
| `d` | `number` | metres | inside diameter of the pipe | more than 0 |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. An input is not a finite number (NaN or infinity), or it is outside the range above. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.cvToK(50, 0.1));
console.log(m.f32.cvToK(50, 0.1));
```

Printed result (first line `f64`, second line `f32`):

```text
85.48009061714558
85.48009490966797
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `changeKBasis`

- **In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

- **Call:** `m.f64.changeKBasis(k1: number, d1: number, d2: number): number`. The form `m.f32.changeKBasis` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k1` | `number` | no unit | loss coefficient for the old pipe | 0 or more |
| `d1` | `number` | any one length unit | old pipe diameter | more than 0 |
| `d2` | `number` | same unit | new pipe diameter | more than 0 |

- **Result:** The loss coefficient K for the new pipe (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. `k1` is below 0, a diameter is 0 or less, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.changeKBasis(0.5, 0.1, 0.05));
console.log(m.f32.changeKBasis(0.5, 0.1, 0.05));
```

Printed result (first line `f64`, second line `f32`):

```text
0.03125
0.03125
```

- **Method:** Multiplies K by the fourth power of the diameter ratio.

### `pressureDrop`

- **In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

- **Call:** `m.f64.pressureDrop(k: number, rho: number, v: number): number`. The form `m.f32.pressureDrop` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | no unit | loss coefficient | 0 or more |
| `rho` | `number` | kg/m^3 | fluid density | more than 0 |
| `v` | `number` | m/s | fluid speed in the pipe | any finite number |

- **Result:** The pressure drop in pascals (Pa). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. `k` is below 0, `rho` is 0 or less, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.pressureDrop(0.5, 998, 2));
console.log(m.f32.pressureDrop(0.5, 998, 2));
```

Printed result (first line `f64`, second line `f32`):

```text
998
998
```

- **Method:** Half of K times density times speed squared.

### `kFromPressureDrop`

- **In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

- **Call:** `m.f64.kFromPressureDrop(dp: number, rho: number, v: number): number`. The form `m.f32.kFromPressureDrop` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | `number` | Pa | measured pressure drop | 0 or more |
| `rho` | `number` | kg/m^3 | fluid density | more than 0 |
| `v` | `number` | m/s | fluid speed | not 0 |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.kFromPressureDrop(998, 998, 2));
console.log(m.f32.kFromPressureDrop(998, 998, 2));
```

Printed result (first line `f64`, second line `f32`):

```text
0.5
0.5
```

- **Method:** Twice the pressure drop divided by density times speed squared.

### `expansionSudden`

- **In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

- **Call:** `m.f64.expansionSudden(d1: number, d2: number): number`. The form `m.f32.expansionSudden` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | any one length unit | small pipe diameter | more than 0 |
| `d2` | `number` | same unit | large pipe diameter | more than 0 and not less than `d1` |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.expansionSudden(0.05, 0.1));
console.log(m.f32.expansionSudden(0.05, 0.1));
```

Printed result (first line `f64`, second line `f32`):

```text
0.5625
0.5625
```

- **Method:** Borda-Carnot momentum balance.

### `contractionSudden`

- **In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

- **Call:** `m.f64.contractionSudden(d1: number, d2: number): number`. The form `m.f32.contractionSudden` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | any one length unit | large pipe diameter | more than 0 |
| `d2` | `number` | same unit | small pipe diameter | more than 0 and not more than `d1` |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.contractionSudden(0.1, 0.05));
console.log(m.f32.contractionSudden(0.1, 0.05));
```

Printed result (first line `f64`, second line `f32`):

```text
0.4955804784539305
0.4955804944038391
```

- **Method:** A curve fit of the loss against the diameter ratio.

### `contractionRounded`

- **In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

- **Call:** `m.f64.contractionRounded(d1: number, d2: number, rc: number): number`. The form `m.f32.contractionRounded` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | any one length unit | large pipe diameter | more than 0 |
| `d2` | `number` | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `rc` | `number` | same unit | radius of the rounded edge | from 0 to `d2` |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.contractionRounded(0.1, 0.05, 0.01));
console.log(m.f32.contractionRounded(0.1, 0.05, 0.01));
```

Printed result (first line `f64`, second line `f32`):

```text
0.08765111454841476
0.08765111118555069
```

- **Method:** A curve fit against the diameter ratio and the edge radius.

### `contractionConical`

- **In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

- **Call:** `m.f64.contractionConical(d1: number, d2: number, angle: number, fd: number): number`. The form `m.f32.contractionConical` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | any one length unit | large pipe diameter | more than 0 |
| `d2` | `number` | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `angle` | `number` | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | `number` | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.contractionConical(0.1, 0.05, 30, 0.02));
console.log(m.f32.contractionConical(0.1, 0.05, 30, 0.02));
```

Printed result (first line `f64`, second line `f32`):

```text
0.05030027701545374
0.050300274044275284
```

- **Method:** A curve fit that uses the cone angle and the friction factor.

### `contractionBeveled`

- **In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

- **Call:** `m.f64.contractionBeveled(d1: number, d2: number, l: number, angle: number): number`. The form `m.f32.contractionBeveled` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | any one length unit | large pipe diameter | more than 0 |
| `d2` | `number` | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `l` | `number` | same unit | length of the bevel | 0 or more |
| `angle` | `number` | degrees | full angle of the bevel | more than 0 and below 180 |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.contractionBeveled(0.1, 0.05, 0.05, 30));
console.log(m.f32.contractionBeveled(0.1, 0.05, 0.05, 30));
```

Printed result (first line `f64`, second line `f32`):

```text
0.18806611420474872
0.18806611001491547
```

- **Method:** A curve fit that uses the bevel length and angle.

### `diffuserConical`

- **In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

- **Call:** `m.f64.diffuserConical(d1: number, d2: number, angle: number, fd: number): number`. The form `m.f32.diffuserConical` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | any one length unit | small pipe diameter | more than 0 |
| `d2` | `number` | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `angle` | `number` | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | `number` | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.diffuserConical(0.05, 0.1, 10, 0.02));
console.log(m.f32.diffuserConical(0.05, 0.1, 10, 0.02));
```

Printed result (first line `f64`, second line `f32`):

```text
0.09259921127101209
0.09259921312332153
```

- **Method:** A curve fit with one branch for small angles and one for large angles.

### `diffuserCurved`

- **In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

- **Call:** `m.f64.diffuserCurved(d1: number, d2: number, l: number): number`. The form `m.f32.diffuserCurved` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | any one length unit | small pipe diameter | more than 0 |
| `d2` | `number` | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `l` | `number` | same unit | length of the widening | 0 or more |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.diffuserCurved(0.05, 0.1, 0.3));
console.log(m.f32.diffuserCurved(0.05, 0.1, 0.3));
```

Printed result (first line `f64`, second line `f32`):

```text
0.7172831250000011
0.717283308506012
```

- **Method:** A curve fit against the diameter ratio and the length.

### `diffuserPipeReducer`

- **In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

- **Call:** `m.f64.diffuserPipeReducer(d1: number, d2: number, l: number, fd1: number, fd2: number): number`. The form `m.f32.diffuserPipeReducer` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | any one length unit | small pipe diameter | more than 0 |
| `d2` | `number` | same unit | large pipe diameter | more than `d1` |
| `l` | `number` | same unit | length of the reducer | more than 0 |
| `fd1` | `number` | no unit | Darcy friction factor at the small end | 0 or more |
| `fd2` | `number` | no unit | Darcy friction factor at the large end | 0 or more |

- **Result:** The loss coefficient K (no unit), for the speed in the small pipe. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.diffuserPipeReducer(0.05, 0.1, 0.3, 0.02, 0.02));
console.log(m.f32.diffuserPipeReducer(0.05, 0.1, 0.3, 0.02, 0.02));
```

Printed result (first line `f64`, second line `f32`):

```text
0.033836390922693124
0.03383639082312584
```

- **Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

### `entranceSharp`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

- **Call:** `m.f64.entranceSharp(): number`. The form `m.f32.entranceSharp` has the same arguments.

- **Inputs:**

None. This function has no input.

- **Result:** The loss coefficient K (no unit). It is 0.57. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. It does not fail. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.entranceSharp());
console.log(m.f32.entranceSharp());
```

Printed result (first line `f64`, second line `f32`):

```text
0.57
0.5699999928474426
```

- **Method:** Returns the fixed value for a sharp-edged entrance.

### `entranceRounded`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

- **Call:** `m.f64.entranceRounded(d: number, rc: number): number`. The form `m.f32.entranceRounded` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `rc` | `number` | same unit | radius of the rounded edge | 0 or more; a radius larger than `d` gives the value 0.03 |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. `d` is 0 or less, `rc` is below 0, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.entranceRounded(0.1, 0.02));
console.log(m.f32.entranceRounded(0.1, 0.02));
```

Printed result (first line `f64`, second line `f32`):

```text
0.11461966865143025
0.1146196573972702
```

- **Method:** A curve fit against the radius divided by the diameter.

### `entranceAngled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

- **Call:** `m.f64.entranceAngled(angle: number): number`. The form `m.f32.entranceAngled` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | degrees | angle of the cut | more than 0 and up to 90 |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. `angle` is 0 or less, above 90, or not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.entranceAngled(30));
console.log(m.f32.entranceAngled(30));
```

Printed result (first line `f64`, second line `f32`):

```text
0.9798076211353315
0.9798076152801514
```

- **Method:** A formula that uses the cosine of the angle.

### `entranceBeveled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

- **Call:** `m.f64.entranceBeveled(d: number, l: number, angle: number): number`. The form `m.f32.entranceBeveled` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `l` | `number` | same unit | length of the bevel | 0 or more |
| `angle` | `number` | degrees | angle of the bevel | from 0 to 90 |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.entranceBeveled(0.1, 0.05, 30));
console.log(m.f32.entranceBeveled(0.1, 0.05, 30));
```

Printed result (first line `f64`, second line `f32`):

```text
0.21972439097530563
0.21972441673278809
```

- **Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

### `entranceBeveledOrifice`

- **In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

- **Call:** `m.f64.entranceBeveledOrifice(d: number, d_o: number, l: number, angle: number): number`. The form `m.f32.entranceBeveledOrifice` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `d_o` | `number` | same unit | hole diameter | more than 0 and not more than `d` |
| `l` | `number` | same unit | length of the bevel | 0 or more |
| `angle` | `number` | degrees | angle of the bevel | from 0 to 90 |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.entranceBeveledOrifice(0.1, 0.05, 0.05, 30));
console.log(m.f32.entranceBeveledOrifice(0.1, 0.05, 0.05, 30));
```

Printed result (first line `f64`, second line `f32`):

```text
1.3646005712686595
1.3646005392074585
```

- **Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

### `entranceDistance`

- **In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

- **Call:** `m.f64.entranceDistance(d: number, t: number): number`. The form `m.f32.entranceDistance` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `t` | `number` | same unit | distance that the pipe sticks into the tank | 0 or more |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. `d` is 0 or less, `t` is below 0, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.entranceDistance(0.1, 0.05));
console.log(m.f32.entranceDistance(0.1, 0.05));
```

Printed result (first line `f64`, second line `f32`):

```text
0.57
0.5699999928474426
```

- **Method:** A curve fit against the distance divided by the diameter.

### `exitNormal`

- **In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

- **Call:** `m.f64.exitNormal(): number`. The form `m.f32.exitNormal` has the same arguments.

- **Inputs:**

None. This function has no input.

- **Result:** The loss coefficient K (no unit). It is 1. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. It does not fail. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.exitNormal());
console.log(m.f32.exitNormal());
```

Printed result (first line `f64`, second line `f32`):

```text
1
1
```

- **Method:** Returns the fixed value for an exit into a large space.

### `bendRounded`

- **In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

- **Call:** `m.f64.bendRounded(d: number, rc: number, angle: number, fd: number): number`. The form `m.f32.bendRounded` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `rc` | `number` | same unit | radius of the bend | more than 0 |
| `angle` | `number` | degrees | turn angle of the bend | more than 0 and up to 180 |
| `fd` | `number` | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.bendRounded(0.1, 0.2, 90, 0.02));
console.log(m.f32.bendRounded(0.1, 0.2, 90, 0.02));
```

Printed result (first line `f64`, second line `f32`):

```text
0.21856776216993354
0.21856775879859924
```

- **Method:** A curve fit that uses the radius, the angle and the friction factor.

### `bendMiter`

- **In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

- **Call:** `m.f64.bendMiter(angle: number): number`. The form `m.f32.bendMiter` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | degrees | turn angle of the bend | more than 0 and up to 180 |

- **Result:** The loss coefficient K (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. `angle` is outside its range or not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.bendMiter(45));
console.log(m.f32.bendMiter(45));
```

Printed result (first line `f64`, second line `f32`):

```text
0.30419633092708653
0.3041963577270508
```

- **Method:** A curve fit against the angle.

### `orificeCoefficient`

- **In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

- **Call:** `m.f64.orificeCoefficient(d: number, d_o: number, re_d: number, taps: number): number`. The form `m.f32.orificeCoefficient` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | metres | pipe diameter | more than 0 |
| `d_o` | `number` | metres | hole diameter | more than 0 and less than `d` |
| `re_d` | `number` | no unit | Reynolds number of the pipe flow | more than 0 |
| `taps` | `number` | code | where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`) | an integer code: 0 corner, 1 flange, 2 D and D/2 |

- **Result:** The discharge coefficient (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.orificeCoefficient(0.1, 0.05, 100000, 1));
console.log(m.f32.orificeCoefficient(0.1, 0.05, 100000, 1));
```

Printed result (first line `f64`, second line `f32`):

```text
0.6062010148156118
0.6062009334564209
```

- **Method:** The Reader-Harris/Gallagher equation of ISO 5167-2.

### `orificeExpansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `m.f64.orificeExpansibility(d: number, d_o: number, p1: number, p2: number, kappa: number): number`. The form `m.f32.orificeExpansibility` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `d_o` | `number` | same unit | hole diameter | more than 0 and not more than `d` |
| `p1` | `number` | any one pressure unit | pressure before the plate | more than 0 |
| `p2` | `number` | same unit | pressure after the plate | more than 0 and not more than `p1` |
| `kappa` | `number` | no unit | isentropic exponent of the gas | more than 0 |

- **Result:** The expansibility factor (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.orificeExpansibility(0.1, 0.05, 200000, 190000, 1.4));
console.log(m.f32.orificeExpansibility(0.1, 0.05, 200000, 190000, 1.4));
```

Printed result (first line `f64`, second line `f32`):

```text
0.9866664787385535
0.9866665005683899
```

- **Method:** The formula of ISO 5167-2.

### `orificePressureLoss`

- **In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

- **Call:** `m.f64.orificePressureLoss(d: number, d_o: number, c: number, dp: number): number`. The form `m.f32.orificePressureLoss` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | metres | pipe diameter | more than 0 |
| `d_o` | `number` | metres | hole diameter | more than 0 and not more than `d` |
| `c` | `number` | no unit | discharge coefficient | more than 0 |
| `dp` | `number` | Pa | measured pressure difference | 0 or more |

- **Result:** The permanent pressure loss in pascals (Pa). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.orificePressureLoss(0.1, 0.05, 0.6, 5000));
console.log(m.f32.orificePressureLoss(0.1, 0.05, 0.6, 5000));
```

Printed result (first line `f64`, second line `f32`):

```text
3672.326564618767
3672.326416015625
```

- **Method:** The formula of ISO 5167-2.

### `orificeLossCoefficient`

- **In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

- **Call:** `m.f64.orificeLossCoefficient(d: number, d_o: number, c: number): number`. The form `m.f32.orificeLossCoefficient` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `d_o` | `number` | same unit | hole diameter | more than 0 and not more than `d` |
| `c` | `number` | no unit | discharge coefficient | more than 0 |

- **Result:** The loss coefficient K (no unit), for the speed in the pipe. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.orificeLossCoefficient(0.1, 0.05, 0.6));
console.log(m.f32.orificeLossCoefficient(0.1, 0.05, 0.6));
```

Printed result (first line `f64`, second line `f32`):

```text
30.60272137182306
30.602718353271484
```

- **Method:** The formula of ISO 5167-2.

### `orificeQuarterCircleCoefficient`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

- **Call:** `m.f64.orificeQuarterCircleCoefficient(d: number, d_o: number): number`. The form `m.f32.orificeQuarterCircleCoefficient` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | metres | pipe diameter | more than 0 |
| `d_o` | `number` | metres | hole diameter | more than 0 and less than `d` |

- **Result:** The discharge coefficient (no unit). The function does not check the range of use. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
for (const f of [m.f64, m.f32]) {
  try {
    f.orificeQuarterCircleCoefficient(0.1, 0.05);
  } catch (e) {
    console.log(e.code, e.reason);
  }
}
```

Printed result (first line `f64`, second line `f32`):

```text
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
```

- **Method:** A fit against the diameter ratio, as in ISO 15377.

### `orificeCoefficientFromLoss`

- **In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

- **Call:** `m.f64.orificeCoefficientFromLoss(d: number, d_o: number, k: number): number`. The form `m.f32.orificeCoefficientFromLoss` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `d_o` | `number` | same unit | hole diameter | more than 0 and less than `d` |
| `k` | `number` | no unit | loss coefficient | more than 0 |

- **Result:** The discharge coefficient (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.orificeCoefficientFromLoss(0.1, 0.05, 2));
console.log(m.f32.orificeCoefficientFromLoss(0.1, 0.05, 2));
```

Printed result (first line `f64`, second line `f32`):

```text
1.762555450985362
1.7625553607940674
```

- **Method:** Solves the loss formula of the orifice for the coefficient.

### `isa1932NozzleCoefficient`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `m.f64.isa1932NozzleCoefficient(d: number, d_o: number, re_d: number): number`. The form `m.f32.isa1932NozzleCoefficient` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `d_o` | `number` | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | `number` | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
for (const f of [m.f64, m.f32]) {
  try {
    f.isa1932NozzleCoefficient(0.1, 0.05, 100000);
  } catch (e) {
    console.log(e.code, e.reason);
  }
}
```

Printed result (first line `f64`, second line `f32`):

```text
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
```

- **Method:** The equation of ISO 5167-3.

### `longRadiusNozzleCoefficient`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `m.f64.longRadiusNozzleCoefficient(d: number, d_o: number, re_d: number): number`. The form `m.f32.longRadiusNozzleCoefficient` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `d_o` | `number` | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | `number` | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
for (const f of [m.f64, m.f32]) {
  try {
    f.longRadiusNozzleCoefficient(0.1, 0.05, 100000);
  } catch (e) {
    console.log(e.code, e.reason);
  }
}
```

Printed result (first line `f64`, second line `f32`):

```text
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
```

- **Method:** The equation of ISO 5167-3.

### `venturiNozzleCoefficient`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

- **Call:** `m.f64.venturiNozzleCoefficient(d: number, d_o: number): number`. The form `m.f32.venturiNozzleCoefficient` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `d_o` | `number` | same unit | throat diameter | more than 0 and less than `d` |

- **Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard. The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
for (const f of [m.f64, m.f32]) {
  try {
    f.venturiNozzleCoefficient(0.1, 0.05);
  } catch (e) {
    console.log(e.code, e.reason);
  }
}
```

Printed result (first line `f64`, second line `f32`):

```text
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
no_value withdrawn: no clear free source, see docs/WITHDRAWN.md
```

- **Method:** The equation of ISO 5167-3.

### `nozzleExpansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `m.f64.nozzleExpansibility(d: number, d_o: number, p1: number, p2: number, kappa: number): number`. The form `m.f32.nozzleExpansibility` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `number` | any one length unit | pipe diameter | more than 0 |
| `d_o` | `number` | same unit | throat diameter | more than 0 and less than `d` |
| `p1` | `number` | any one pressure unit | pressure before the nozzle | more than 0 |
| `p2` | `number` | same unit | pressure after the nozzle | more than 0 and not more than `p1` |
| `kappa` | `number` | no unit | isentropic exponent of the gas | more than 1 |

- **Result:** The expansibility factor (no unit). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.nozzleExpansibility(0.1, 0.05, 200000, 190000, 1.4));
console.log(m.f32.nozzleExpansibility(0.1, 0.05, 200000, 190000, 1.4));
```

Printed result (first line `f64`, second line `f32`):

```text
0.970563399218139
0.9705634117126465
```

- **Method:** The formula of ISO 5167-3.

### `massFlow`

Withdrawn: see [WITHDRAWN.md](../../docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

- **Call:** `m.f64.massFlow(meter: number, d: number, d_o: number, dp: number, rho: number, mu: number, epsilon: number): number`. The form `m.f32.massFlow` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meter` | `number` | code | the kind of meter | an integer code from 0 to 5: 0 orifice corner taps, 1 orifice flange taps, 2 orifice D and D/2 taps, 3 ISA 1932 nozzle, 4 long radius nozzle, 5 venturi nozzle |
| `d` | `number` | metres | pipe diameter | more than 0 |
| `d_o` | `number` | metres | throat or hole diameter | more than 0 and less than `d` |
| `dp` | `number` | Pa | measured pressure difference | more than 0 |
| `rho` | `number` | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | `number` | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | `number` | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** The mass flow in kilograms per second (kg/s). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.massFlow(0, 0.1, 0.05, 100, 998, 0.001, 1));
console.log(m.f32.massFlow(0, 0.1, 0.05, 100, 998, 0.001, 1));
```

Printed result (first line `f64`, second line `f32`):

```text
0.5638098550621276
0.5638098120689392
```

- **Method:** Repeats a guess of the flow until the discharge coefficient and the flow agree.

### `differentialPressure`

Withdrawn: see [WITHDRAWN.md](../../docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

- **Call:** `m.f64.differentialPressure(meter: number, d: number, d_o: number, qm: number, rho: number, mu: number, epsilon: number): number`. The form `m.f32.differentialPressure` has the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meter` | `number` | code | the kind of meter | an integer code from 0 to 5: 0 orifice corner taps, 1 orifice flange taps, 2 orifice D and D/2 taps, 3 ISA 1932 nozzle, 4 long radius nozzle, 5 venturi nozzle |
| `d` | `number` | metres | pipe diameter | more than 0 |
| `d_o` | `number` | metres | throat or hole diameter | more than 0 and less than `d` |
| `qm` | `number` | kg/s | mass flow | more than 0 |
| `rho` | `number` | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | `number` | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | `number` | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** The pressure difference in pascals (Pa). The type is `number`. The `f32` form gives a `number` that holds the single precision value.

- **Errors:** A failed call throws `FluidFittingsError`. An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails. The `code` is `invalid_input`, `no_value` or `no_convergence`, and `input` names the bad argument. Correct the argument that `input` names.

- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.differentialPressure(0, 0.1, 0.05, 0.9, 998, 0.001, 1));
console.log(m.f32.differentialPressure(0, 0.1, 0.05, 0.9, 998, 0.001, 1));
```

Printed result (first line `f64`, second line `f32`):

```text
258.97751496117365
258.9775085449219
```

- **Method:** Solves the meter flow equation directly for the pressure difference.

## Errors

A failed call throws `FluidFittingsError`. It has four fields:

| Field | Type | Meaning |
|---|---|---|
| `status` | number | The C code: the kind plus 256 times (the argument position plus 1). |
| `code` | string | The kind name: `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `unknown_error` or `bad_call`. |
| `input` | string | The name of the bad argument. |
| `reason` | string | The detail text. |

- `invalid_input`: an argument is not finite or is out of its limits. Change the argument that `input` names.
- `no_value`: the result is not finite in the chosen precision. Use other inputs.
- `no_convergence`: an iteration did not settle (for example in `massFlow`). Check the inputs.
- `bad_call`: status 100. The call has a wrong name or a wrong number of arguments.
- A panic traps as a `WebAssembly.RuntimeError`. It is not a `FluidFittingsError`.
- `STATUS` is a frozen object with the status kinds: `OK`, `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and `BAD_CALL`.

## Number types

- Inputs and results are JavaScript Numbers (`f64`, double precision).
- `m.f32` rounds each input to single precision (`f32`), computes in `f32` and returns each result as a Number with the `f32` value.
- Codes such as `meter` and `taps` are whole Numbers.
- A result must be finite in the chosen precision. A result that is not finite gives `no_value`.
- Use one module instance for each thread.

## Measured inputs

Each function also takes a measured number: a record `{ value, stdDev }` in place of a plain number. The standard deviation has the unit of the value. A temperature difference is a difference of two temperatures in one unit, so give its standard deviation in that unit. The function name and the order of the arguments do not change. Plain numbers and records can be mixed. Only the `f64` object takes records.

Plain call and measured call, side by side:

```js
import { load } from '@ricemath/fluid-fittings';

const m = await load();
console.log(m.f64.changeKBasis(0.5, 0.1, 0.05));
const r = m.f64.changeKBasis(0.5, { value: 0.1, stdDev: 0.001 }, 0.05);
console.log(r.value, r.stdDev, r.gradient);
```

The plain call does not change: the same signature, the same errors, the same bits and the same speed. The call checks for records only when an argument is not a number. This version treats the inputs as independent. The result has `value` (the same bits as the plain result), `stdDev`, `gradient` (one partial derivative for each real input, in argument order), `warnings` and `unavailable`.

For inputs that are not independent, use the gradient. The variance is the sum over i and j of `gradient[i] * gradient[j] * stdDev[i] * stdDev[j] * r[i][j]`, with `r` the correlation matrix and the deviations in the unit of each input. For independent inputs `r` is the identity.

```js
const g = r.gradient;
const sd = [0, 0.001, 0];
const rho = 0.8; // correlation of inputs 1 and 2, for example two diameters from one gauge
const sd2 = [0, 0.001, 0.001];
const variance = g[1] * g[1] * sd[1] * sd[1] + g[2] * g[2] * sd2[2] * sd2[2] + 2 * rho * g[1] * g[2] * sd2[1] * sd2[2];
```

A call that loses the correlation, for example an object with a `std_dev` field, throws `FluidFittingsError`. A deviation that is negative, infinite or NaN throws an error that names `std_dev`. When an input plus or minus two standard deviations leaves its range, the result has a `near_limit` entry in `warnings` and `console.warn` gets the same text. When a jump is near, the call throws with the reason, because every function has one output.

## Accuracy

The checks compared the results of the library with reference values from formulas worked out with high-precision arithmetic (60 digits). The [validation report](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/validation-report.json) has a line for each function that has reference rows, for `f64` and for `f32`. Many rows also compare with the `fluids` Python package.
The largest error is 27.98 for `f64` and 17.93 for `f32`. The unit is machine epsilon times a scale for the function, not a percent. Machine epsilon is the smallest step between two numbers next to 1.
The WebAssembly module gives the same bits as the Rust code for every row of the checks.
These values compare calculations with formulas. They do not compare predictions with measurements.

Not in this language: batch_kernel, change_k_basis_batch, expansion_sudden_batch, k_from_pressure_drop_batch, pressure_drop_batch

The batch functions are in the Rust library only.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/CHANGELOG.md) has all changes.

- Unreleased: plain-language pages for the library and for every function.
- 0.1.1 (npm, 2026-12-12): the package `@ricemath/fluid-fittings` runs the library as WebAssembly and works with `f64` and `f32`.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-fittings/issues).

## Technical notes

- The wrapper `fluid-fittings.js` computes nothing. Every number comes from the packaged `.wasm` file.
- The WebAssembly import list is empty. No WASI and no host function is needed.
- Each call reuses the argument list, the result list and the error record of its module instance.
- The argument list limit is 16777216 values. A longer list gives status 100 (`bad_call`).
- The test `wasm/tests/readme.mjs` runs each example of this page and compares its output with the block after it.
- The full description of the module is in [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
