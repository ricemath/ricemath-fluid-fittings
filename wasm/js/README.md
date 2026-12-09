# @ricemath/fluid-fittings

This package calculates pipe fitting pressure loss coefficients, valve Cv and Kv conversions, and ISO 5167 orifice and nozzle flow meters.
It is a JavaScript wrapper over a WebAssembly module of the Rust crate `ricemath-fluid-fittings`.
The wrapper computes nothing. Every number comes from the packaged .wasm file.

## Install

```sh
npm install @ricemath/fluid-fittings
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, FluidFittingsError } from '@ricemath/fluid-fittings';

const m = await load();
console.log(m.f64.cvToKv(10)); // prints: 8.649776554423017
console.log(m.f64.expansionSudden(0.05, 0.1)); // prints: 0.5625
try {
  m.f64.kToKv(-1, 0.1);
} catch (e) {
  if (!(e instanceof FluidFittingsError)) throw e;
  console.log(e.code, e.input); // prints: invalid_input k
}
```

## Example (browser)

Call `load()` with no argument. In a browser, `load()` fetches `fluid-fittings.wasm` from the folder of `fluid-fittings.js`.
A bundler can move the .wasm file. Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/fluid-fittings';

const bytes = await (await fetch('/assets/fluid-fittings.wasm')).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compile(bytes));
console.log(m.f64.cvToKv(10));
```

## Functions

`load()` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Each of `f64` and `f32` has `call(name, args)` and one camelCase member for each function.
Arguments are positional numbers. Every function gives one number.

| Export or group | Members | Meaning |
|---|---|---|
| `load(source?)` | | Instantiates the module from the packaged file, bytes or a `WebAssembly.Module`. |
| `STATUS` | `OK`, `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `BAD_CALL` | Frozen object of the status kinds. |
| `FluidFittingsError` | `status`, `code`, `input`, `reason` | Error class of a failed call. |
| Valve | `cvToKv`, `kvToCv`, `kToKv`, `kvToK`, `kToCv`, `cvToK` | Convert between Cv, Kv and the loss coefficient K. |
| Basis and pressure | `changeKBasis`, `pressureDrop`, `kFromPressureDrop` | Change the diameter basis of K, and convert between K and pressure drop. |
| Expansion | `expansionSudden` | Sudden expansion. |
| Entrance and exit | `entranceSharp`, `exitNormal`, `entranceRounded`, `entranceAngled`, `entranceBeveled`, `entranceDistance`, `entranceBeveledOrifice` | Pipe entrances and exit. |
| Contraction | `contractionSudden`, `contractionRounded`, `contractionConical`, `contractionBeveled` | Contractions. |
| Diffuser | `diffuserConical`, `diffuserCurved`, `diffuserPipeReducer` | Diffusers. |
| Bend | `bendRounded`, `bendMiter` | Bends. |
| Orifice | `orificeExpansibility`, `orificePressureLoss`, `orificeLossCoefficient`, `orificeCoefficient`, `orificeQuarterCircleCoefficient`, `orificeCoefficientFromLoss` | ISO 5167 orifice plates. |
| Nozzle | `isa1932NozzleCoefficient`, `longRadiusNozzleCoefficient`, `venturiNozzleCoefficient`, `nozzleExpansibility` | ISO 5167 nozzles. |
| Meter | `massFlow`, `differentialPressure` | Mass flow and differential pressure of a meter. |

## Errors

A failed call throws `FluidFittingsError`.
Its `status` is the C code: the kind plus 256 times the argument position.
Its `code` is the kind name, for example `invalid_input`. Its `input` is the name of the field. Its `reason` is the detail text.
A wrong call has status 100 and code `bad_call`.
A panic traps as a `WebAssembly.RuntimeError`. It is not a `FluidFittingsError`.

## Numbers and accuracy

Inputs and results are JavaScript Numbers (f64).
`f32` rounds the inputs to f32, computes in f32 and returns each result as a Number with the f32 value.
Use one module instance for each thread.
A result must be finite in the chosen precision. A result that is not finite gives `no_value`.
The full list of units and accuracy facts is in the documentation.

## Documentation

The full description of the functions, the statuses and the errors is in [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
