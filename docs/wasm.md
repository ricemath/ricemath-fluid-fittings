# WebAssembly module and JavaScript wrapper

`wasm/`: import-free C ABI, no wasm-bindgen. Arguments/results are f64; `call_f32` rounds arguments and runs the core in f32.

## Status

| Part | Content | State |
|---|---|---|
| 1 | The crate `wasm/`: the calls of 38 functions, this document | done |
| 2 | The JavaScript wrapper | done |
| 3 | The gate step: types check and fixture replay | done |
| 4 | The document and the example | done |

## Install from npm

Install the package from npm. Use Node 22 or later.

```sh
npm install @ricemath/fluid-fittings
```

The npm page is https://www.npmjs.com/package/@ricemath/fluid-fittings.

## Build

The owner installs the Rust target once:

```sh
rustup target add wasm32-unknown-unknown
```

From the repository root, build the module:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-fittings-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_fluid_fittings_wasm.wasm`.
The gate also copies it to `target/wasm/ricemath_fluid_fittings_wasm.wasm`.

## Module ABI

All addresses are `u32` offsets into module memory; state is one record per thread.

| Export | Meaning |
|---|---|
| `rm_fluidfittings_wasm_args(count) -> u32` | Clears results and sets the argument list to `count` zeros; returns its address (0 if `count` is above 16777216). |
| `rm_fluidfittings_wasm_call(function) -> i32` | Calls the function with the `f64` arguments; returns the status. |
| `rm_fluidfittings_wasm_call_f32(function) -> i32` | The same, in `f32`. |
| `rm_fluidfittings_wasm_result_ptr() -> u32` | Address of the result list (`f64`). |
| `rm_fluidfittings_wasm_result_len() -> u32` | Number of result values (0 after an error). |
| `rm_fluidfittings_wasm_error_ptr() -> u32` | Address of the detail record. |
| `rm_fluidfittings_wasm_function_count() -> u32` | 38. |
| `rm_fluidfittings_wasm_function_name(function) -> u32` | Address of the zero-ended name; 0 if unknown. |
| `rm_fluidfittings_wasm_status_name(status) -> u32` | Address of the C kind name (`status & 255`), or `bad_call` for kind 100. |
| `rm_fluidfittings_wasm_version() -> u32` | Address of the zero-ended version text. |

Call order: `args(count)`, write f64 arguments, `call(function)` or `call_f32(function)`, then read `result_len` values at `result_ptr` or error details at `error_ptr`.
Recreate memory views after memory growth; pointers last until the next `args` or `call`. The `capi` detail record is 208 bytes; integers are little-endian:

Detail offsets: code i32 at 0; set u32 at 4; expected/found/index u64 at 8/16/24;
expected_value/found_value f64 at 32/40; field/reason zero-terminated UTF-8 arrays of 32/128 bytes at 48/80.

Success: status 0, zero detail record. Core errors: kind 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`), plus 256 times the 1-based argument position when named; no numeric detail bits.
Status 100 (`RM_FLUIDFITTINGS_WASM_BAD_CALL`, `bad_call`): wrong count, unknown function or more than 16777216 arguments; results are empty.
Oversized `args` clears both lists and sets detail code 100; calls return 100 until valid `args` replaces the list.
Enum arguments use integer codes from [C API docs](c-api.md#names-and-arguments); other values are `invalid_input`.
Numbers 0–31 follow C exports; 32–37 are core functions absent from the C ABI. Each returns one f64.

| No | Function | Arguments | Result (one f64) |
|---|---|---|---|
| 0 | `cv_to_kv` | cv | Kv Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| 1 | `kv_to_cv` | kv | Cv Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| 2 | `k_to_kv` | k, d | Kv Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| 3 | `kv_to_k` | kv, d | K Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| 4 | `k_to_cv` | k, d | Cv |
| 5 | `cv_to_k` | cv, d | K |
| 6 | `change_k_basis` | k1, d1, d2 | K |
| 7 | `pressure_drop` | k, rho, v | pressure drop |
| 8 | `k_from_pressure_drop` | dp, rho, v | K |
| 9 | `expansion_sudden` | d1, d2 | K |
| 10 | `entrance_sharp` | none | K |
| 11 | `exit_normal` | none | K |
| 12 | `entrance_rounded` | d, rc | K |
| 13 | `entrance_angled` | angle | K |
| 14 | `entrance_beveled` | d, l, angle | K |
| 15 | `entrance_distance` | d, t | K |
| 16 | `contraction_sudden` | d1, d2 | K |
| 17 | `contraction_rounded` | d1, d2, rc | K |
| 18 | `contraction_conical` | d1, d2, angle, fd | K |
| 19 | `diffuser_conical` | d1, d2, angle, fd | K |
| 20 | `bend_rounded` | d, rc, angle, fd | K |
| 21 | `bend_miter` | angle | K |
| 22 | `orifice_expansibility` | d, d_o, p1, p2, kappa | expansibility |
| 23 | `orifice_pressure_loss` | d, d_o, c, dp | pressure drop |
| 24 | `orifice_loss_coefficient` | d, d_o, c | K |
| 25 | `isa_1932_nozzle_coefficient` | d, d_o, re_d | discharge coefficient Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| 26 | `long_radius_nozzle_coefficient` | d, d_o, re_d | discharge coefficient Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| 27 | `venturi_nozzle_coefficient` | d, d_o | discharge coefficient Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| 28 | `nozzle_expansibility` | d, d_o, p1, p2, kappa | expansibility |
| 29 | `orifice_coefficient` | d, d_o, re_d, taps | discharge coefficient |
| 30 | `mass_flow` | meter, d, d_o, dp, rho, mu, epsilon | mass flow |
| 31 | `differential_pressure` | meter, d, d_o, qm, rho, mu, epsilon | pressure drop |
| 32 | `contraction_beveled` | d1, d2, l, angle | K |
| 33 | `diffuser_curved` | d1, d2, l | K |
| 34 | `diffuser_pipe_reducer` | d1, d2, l, fd1, fd2 | K |
| 35 | `entrance_beveled_orifice` | d, d_o, l, angle | K |
| 36 | `orifice_quarter_circle_coefficient` | d, d_o | discharge coefficient Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| 37 | `orifice_coefficient_from_loss` | d, d_o, k | discharge coefficient |

## JavaScript wrapper

`wasm/js/fluid-fittings.js` is an ES module (Node 22 and browsers; no import, no network). Types: `fluid-fittings.d.ts`. It computes nothing: every number comes from the module.

| Export | Meaning |
|---|---|
| `STATUS` | Frozen object: the C kinds (`OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6) and `BAD_CALL` 100. |
| `FluidFittingsError` | Error class with `status`, `code` (kind name), `input` (detail field) and `reason`. |
| `load(source)` | Takes an `ArrayBuffer`, a typed array or a `WebAssembly.Module`; resolves to `{ version, exports, functionNames, f64, f32 }`. |

A function number is found by its name in `functionNames`. Each of `f64` and `f32` has `call(name, args)` (an unknown name throws status 100 and calls nothing) and one camelCase member per function, made from one table. Arguments are positional, in the order of the table above. Every function gives one number.

| Member | Function | | Member | Function |
|---|---|---|---|---|
| `cvToKv` | `cv_to_kv` | | `contractionConical` | `contraction_conical` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `cv_to_kv`. |
| `kvToCv` | `kv_to_cv` | | `diffuserConical` | `diffuser_conical` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `kv_to_cv`. |
| `kToKv` | `k_to_kv` | | `bendRounded` | `bend_rounded` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `k_to_kv`. |
| `kvToK` | `kv_to_k` | | `bendMiter` | `bend_miter` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `kv_to_k`. |
| `kToCv` | `k_to_cv` | | `orificeExpansibility` | `orifice_expansibility` |
| `cvToK` | `cv_to_k` | | `orificePressureLoss` | `orifice_pressure_loss` |
| `changeKBasis` | `change_k_basis` | | `orificeLossCoefficient` | `orifice_loss_coefficient` |
| `pressureDrop` | `pressure_drop` | | `isa1932NozzleCoefficient` | `isa_1932_nozzle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `isa_1932_nozzle_coefficient`. |
| `kFromPressureDrop` | `k_from_pressure_drop` | | `longRadiusNozzleCoefficient` | `long_radius_nozzle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `long_radius_nozzle_coefficient`. |
| `expansionSudden` | `expansion_sudden` | | `venturiNozzleCoefficient` | `venturi_nozzle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `venturi_nozzle_coefficient`. |
| `entranceSharp` | `entrance_sharp` | | `nozzleExpansibility` | `nozzle_expansibility` |
| `exitNormal` | `exit_normal` | | `orificeCoefficient` | `orifice_coefficient` |
| `entranceRounded` | `entrance_rounded` | | `massFlow` | `mass_flow` |
| `entranceAngled` | `entrance_angled` | | `differentialPressure` | `differential_pressure` |
| `entranceBeveled` | `entrance_beveled` | | `contractionBeveled` | `contraction_beveled` |
| `entranceDistance` | `entrance_distance` | | `diffuserCurved` | `diffuser_curved` |
| `contractionSudden` | `contraction_sudden` | | `diffuserPipeReducer` | `diffuser_pipe_reducer` |
| `contractionRounded` | `contraction_rounded` | | `entranceBeveledOrifice` | `entrance_beveled_orifice` |
| | | | `orificeQuarterCircleCoefficient` | `orifice_quarter_circle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| | | | `orificeCoefficientFromLoss` | `orifice_coefficient_from_loss` |

A failed call throws `FluidFittingsError`: `status` is the C code (kind plus 256 times the argument position), `code` is the kind name, `input` is the detail field and `reason` the detail text. A wrong call has status 100 and code `bad_call`.

## Use from Node

Use Node 22. From the repository root, run the example with the built module path:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_fluid_fittings_wasm.wasm
```

In an ES module saved at the repository root, load the bytes and call members directly:

```js
import { readFile } from 'node:fs/promises';
import { load, FluidFittingsError } from './wasm/js/fluid-fittings.js';

const m = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_fluid_fittings_wasm.wasm'));
console.log(m.f64.cvToK(10, 0.1), m.f32.pressureDrop(0.5, 998, 2));
try {
  m.f64.expansionSudden(-1, 0.1);
} catch (e) {
  if (!(e instanceof FluidFittingsError)) throw e;
  console.log(e.status, e.code, e.input, e.reason);
}
```

## Measured inputs

The module has one more export, `rm_fluidfittings_wasm_propagate(function)`. It uses the numbers of the functions above (not 10 and 11, which take no input). The argument list is the plain argument list, then one standard deviation for each real input; the meter and taps codes keep their place and have no deviation. The result list is value, std_dev, note and the full gradient. The note is 0, or the 1-based position of the input of a `near_limit` warning. A fault gives a status and an error record as for the plain call; the field is `std_dev` for a bad deviation. The core does the propagation (`*_propagate` of the Rust library). The wrapper computes nothing.

### Plain and measured calls side by side

```js
const plain = m.f64.changeKBasis(0.5, 0.1, 0.05);
const measured = m.f64.changeKBasis(0.5, { value: 0.1, stdDev: 0.001 }, 0.05);
console.log(plain, measured.value, measured.stdDev, measured.gradient);
```

The plain call does not change. A call checks for `{ value, stdDev }` records only when an argument is not a number. The inputs are independent. For correlated inputs, use the gradient: the variance is the sum over i and j of `gradient[i] * gradient[j] * stdDev[i] * stdDev[j] * r[i][j]`. Deviations are in the unit of each input; for a temperature difference give the deviation in the unit of the temperatures. A `near_limit` text goes to `warnings` and to `console.warn`. A near jump throws with its reason, because each function has one output. The `.d.ts` file has the plain signature first, then the overload with records. Tests: `wasm/tests/uncertain.mjs`.

## Rules

- Use one module instance per thread. Its argument list, result list and error record are reused by each call.
- The WebAssembly import list is empty (`WebAssembly.Module.imports(module)` is `[]`); no WASI or host functions are needed. The wrapper has no imports; the Node example imports the standard-library file reader and the wrapper.
- JavaScript inputs and results are Numbers (f64). `f32` rounds inputs to f32, computes in f32 and returns each result as an f64 Number with the f32 value.
- The argument list limit is 16777216 values. An oversized list gives status 100 (`bad_call`) and no result. Results must be finite in the chosen precision; a non-finite result gives `no_value`.
- A panic traps as a `WebAssembly.RuntimeError`; it is not a `FluidFittingsError`.
- The package `wasm/js/` is public on npm as `@ricemath/fluid-fittings`. To use a local build, load the local files.

## Example

`wasm/js/example.mjs` calls five members from different modules and prints one input error.
Every computed value and error detail comes from the module. The gate runs the script and
compares its output with the block below; it skips this step when Node or the Rust target is missing.

<!-- expected output of wasm/js/example.mjs -->
```text
cvToK(10, 0.1) = 2137.0022654286386
pressureDrop(0.5, 998, 2) [f32] = 998
expansionSudden(0.05, 0.1) = 0.5625
bendMiter(45) = 0.30419633092708653
orificeCoefficient(0.1, 0.05, 100000, 0) = 0.6068731632649672
expansionSudden(-1, 0.1): status=257 code=invalid_input input=d1 reason=must be finite and greater than 0
```

## Tests and proof of equal bits

One gate step builds the module for `wasm32-unknown-unknown`, copies it to `target/wasm/` and runs two Node scripts (standard library only). The step prints `SKIPPED:` when `node` or the target is missing.

| File | Task |
|---|---|
| `wasm/tests/check-types.mjs` | The value exports of `fluid-fittings.js` equal `Object.keys` of the imported module (no `export {`, no `export default`), each has a declaration in `fluid-fittings.d.ts` and back; the members of `Functions` equal the keys of `f64` without `call`; `package.json` is private and has no dependencies. Prints `types check:`. |
| `wasm/examples/fixture_results.rs` | Native build. Replays the 10 fixture files (`tests/fixtures/values*.tsv`, `tests/data/*.tsv`, read by `include_str!`) through `call`: a value row must give a value, an error row the error of its column, a bad call fails. Prints one `R` line per row (type, function number, case, arguments and results as 16 hex digits of `to_bits`, status, detail field or `-`) and `END <count>`. |
| `wasm/tests/replay.mjs` | Checks that the module has no imports, calls each `R` line through `call` of `f64` or `f32`, and compares status, bits (NaN by bits) and detail field. At most 20 differences are printed. It fails when the count differs from `END` or a function number has no line. Then three named members are checked against `call`. Prints `wasm replay: <n> fixture rows with equal bits`. |

If a result differs only in WebAssembly, change no fixture: correct `wasm/src/lib.rs` or `wasm/js/fluid-fittings.js`.
