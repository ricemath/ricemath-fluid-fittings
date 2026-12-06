# Excel add-in

`excel/`: an Office.js custom-functions add-in for Excel. It calls the WebAssembly module of [docs/wasm.md](wasm.md); no number is computed in JavaScript.

## Status

Nothing is published: no AppSource entry, no npm package. The XLL chain (`excel-xll/`, see [docs/excel-xll.md](excel-xll.md)) is a separate path and follows its own document.

## Functions

The namespace is `FLUIDFITTINGS`; a formula is `=FLUIDFITTINGS.<ID>(...)`. Every function takes numbers and gives one number, in double precision only (there is no f32 function). The Rust column is the function of the core crate that the WebAssembly module calls. Units are the units of the argument text; lengths use one unit for all the diameters of a call.

| Excel name | Arguments (units and ranges) | Rust function |
|---|---|---|
| `FLUIDFITTINGS.CHANGE_K_BASIS` | `k1`: Dimensionless loss coefficient, finite and nonnegative; `d1`: Original diameter, finite and positive, in the same length unit as d2; `d2`: New diameter, finite and positive, in the same length unit as d1 | `basis::change_k_basis` |
| `FLUIDFITTINGS.PRESSURE_DROP` | `k`: Dimensionless loss coefficient, finite and nonnegative; `rho`: Density in kg/m^3, finite and positive; `v`: Reference velocity in m/s, finite; zero and negative values are allowed | `basis::pressure_drop` |
| `FLUIDFITTINGS.K_FROM_PRESSURE_DROP` | `dp`: Pressure drop in Pa, finite and nonnegative; `rho`: Density in kg/m^3, finite and positive; `v`: Reference velocity in m/s, finite and nonzero; either sign is allowed | `basis::k_from_pressure_drop` |
| `FLUIDFITTINGS.BEND_ROUNDED` | `d`: Pipe diameter, finite and positive, in the same length unit as rc; `rc`: Bend radius, finite and positive, in the same length unit as d; `angle`: Bend angle in degrees, finite and greater than 0 and at most 180; `fd`: Dimensionless Darcy friction factor, finite and nonnegative | `bend::bend_rounded` |
| `FLUIDFITTINGS.BEND_MITER` | `angle`: Bend angle in degrees, finite and greater than 0 and at most 180 | `bend::bend_miter` |
| `FLUIDFITTINGS.CONTRACTION_SUDDEN` | `d1`: Upstream diameter, finite and positive, in the same length unit as d2; `d2`: Downstream diameter, finite and positive, at most d1, in the same unit | `contraction::contraction_sudden` |
| `FLUIDFITTINGS.CONTRACTION_ROUNDED` | `d1`: Upstream diameter, finite and positive, in the same length unit as d2 and rc; `d2`: Downstream diameter, finite and positive, at most d1, in the same unit; `rc`: Inlet radius, finite and nonnegative, at most d2, in the same unit | `contraction::contraction_rounded` |
| `FLUIDFITTINGS.CONTRACTION_CONICAL` | `d1`: Upstream diameter, finite and positive, in the same length unit as d2; `d2`: Downstream diameter, finite and positive, at most d1, in the same unit; `angle`: Full cone angle in degrees, finite and greater than 0 and at most 180; `fd`: Dimensionless Darcy friction factor, finite and nonnegative | `contraction::contraction_conical` |
| `FLUIDFITTINGS.CONTRACTION_BEVELED` | `d1`: Upstream diameter, finite and positive, in the same length unit as d2 and l; `d2`: Downstream diameter, finite and positive, less than d1, in the same unit; `l`: Bevel length, finite and nonnegative, in the same unit as the diameters; `angle`: Full bevel angle in degrees, finite and greater than 0 and less than 180 | `contraction::contraction_beveled` |
| `FLUIDFITTINGS.DIFFUSER_CONICAL` | `d1`: Upstream diameter, finite and positive, at most d2, in the same length unit; `d2`: Downstream diameter, finite and positive, in the same length unit as d1; `angle`: Full cone angle in degrees, finite and greater than 0 and at most 180; `fd`: Dimensionless Darcy friction factor, finite and nonnegative | `diffuser::diffuser_conical` |
| `FLUIDFITTINGS.DIFFUSER_CURVED` | `d1`: Upstream diameter, finite and positive, at most d2, in the same length unit; `d2`: Downstream diameter, finite and positive, in the same length unit as d1 and l; `l`: Diffuser length, finite and nonnegative, in the same unit as the diameters | `diffuser::diffuser_curved` |
| `FLUIDFITTINGS.DIFFUSER_PIPE_REDUCER` | `d1`: Upstream diameter, finite and positive, less than d2, in the same length unit; `d2`: Downstream diameter, finite and positive, in the same length unit as d1 and l; `l`: Reducer length, finite and positive, in the same unit as the diameters; `fd1`: Upstream dimensionless Darcy friction factor, finite and nonnegative; `fd2`: Downstream dimensionless Darcy friction factor, finite and nonnegative | `diffuser::diffuser_pipe_reducer` |
| `FLUIDFITTINGS.ENTRANCE_SHARP` | none | `entrance::entrance_sharp` |
| `FLUIDFITTINGS.ENTRANCE_ROUNDED` | `d`: Pipe diameter, finite and positive, in the same length unit as rc; `rc`: Inlet radius, finite and nonnegative, in the same length unit as d | `entrance::entrance_rounded` |
| `FLUIDFITTINGS.ENTRANCE_ANGLED` | `angle`: Entrance angle in degrees, finite and greater than 0 and at most 90 | `entrance::entrance_angled` |
| `FLUIDFITTINGS.ENTRANCE_BEVELED` | `d`: Pipe diameter, finite and positive, in the same length unit as l; `l`: Bevel length, finite and nonnegative, in the same length unit as d; `angle`: Bevel angle in degrees, finite and between 0 and 90 inclusive | `entrance::entrance_beveled` |
| `FLUIDFITTINGS.ENTRANCE_BEVELED_ORIFICE` | `d`: Pipe diameter, finite and positive, in the same length unit as d_o and l; `d_o`: Orifice diameter, finite and positive, at most d, in the same unit; `l`: Bevel length, finite and nonnegative, in the same unit as the diameters; `angle`: Bevel angle in degrees, finite and between 0 and 90 inclusive | `entrance::entrance_beveled_orifice` |
| `FLUIDFITTINGS.ENTRANCE_DISTANCE` | `d`: Pipe diameter, finite and positive, in the same length unit as t; `t`: Wall thickness or distance, finite and nonnegative, in the same length unit as d | `entrance::entrance_distance` |
| `FLUIDFITTINGS.EXIT_NORMAL` | none | `entrance::exit_normal` |
| `FLUIDFITTINGS.EXPANSION_SUDDEN` | `d1`: Upstream diameter, finite and positive, at most d2, in the same length unit; `d2`: Downstream diameter, finite and positive, in the same length unit as d1 | `expansion::expansion_sudden` |
| `FLUIDFITTINGS.ISA_1932_NOZZLE_COEFFICIENT` | `d`: Pipe diameter, finite and positive, in the same length unit as d_o; `d_o`: Throat diameter, finite and positive, less than d, in the same unit; `re_d`: Dimensionless pipe Reynolds number, finite and positive | `nozzle::isa_1932_nozzle_coefficient` |
| `FLUIDFITTINGS.LONG_RADIUS_NOZZLE_COEFFICIENT` | `d`: Pipe diameter, finite and positive, in the same length unit as d_o; `d_o`: Throat diameter, finite and positive, less than d, in the same unit; `re_d`: Dimensionless pipe Reynolds number, finite and positive | `nozzle::long_radius_nozzle_coefficient` |
| `FLUIDFITTINGS.VENTURI_NOZZLE_COEFFICIENT` | `d`: Pipe diameter, finite and positive, in the same length unit as d_o; `d_o`: Throat diameter, finite and positive, less than d, in the same unit | `nozzle::venturi_nozzle_coefficient` |
| `FLUIDFITTINGS.NOZZLE_EXPANSIBILITY` | `d`: Pipe diameter, finite and positive, in the same length unit as d_o; `d_o`: Throat diameter, finite and positive, less than d, in the same unit; `p1`: Upstream absolute pressure, finite and positive, in the same pressure unit as p2; `p2`: Downstream absolute pressure, finite and positive, at most p1, in the same unit; `kappa`: Dimensionless isentropic exponent, finite and greater than 1 | `nozzle::nozzle_expansibility` |
| `FLUIDFITTINGS.ORIFICE_COEFFICIENT` | `d`: Pipe diameter in m, finite and positive; `d_o`: Bore diameter in m, finite and positive, less than d; `re_d`: Dimensionless pipe Reynolds number, finite and positive; `taps`: Integer tap code: 0 Corner, 1 Flange, 2 DAndHalfD | `orifice::orifice_coefficient` |
| `FLUIDFITTINGS.ORIFICE_EXPANSIBILITY` | `d`: Pipe diameter in m, finite and positive; `d_o`: Bore diameter in m, finite and positive, at most d; `p1`: Upstream absolute pressure in Pa, finite and positive; `p2`: Downstream absolute pressure in Pa, finite and positive, at most p1; `kappa`: Dimensionless isentropic exponent, finite and positive | `orifice::orifice_expansibility` |
| `FLUIDFITTINGS.ORIFICE_PRESSURE_LOSS` | `d`: Pipe diameter in m, finite and positive; `d_o`: Bore diameter in m, finite and positive, at most d; `c`: Dimensionless discharge coefficient, finite and positive; `dp`: Measured differential pressure in Pa, finite and nonnegative | `orifice::orifice_pressure_loss` |
| `FLUIDFITTINGS.ORIFICE_LOSS_COEFFICIENT` | `d`: Pipe diameter in m, finite and positive; `d_o`: Bore diameter in m, finite and positive, at most d; `c`: Dimensionless discharge coefficient, finite and positive | `orifice::orifice_loss_coefficient` |
| `FLUIDFITTINGS.ORIFICE_QUARTER_CIRCLE_COEFFICIENT` | `d`: Pipe diameter in m, finite and positive; `d_o`: Bore diameter in m, finite and positive, less than d | `orifice::orifice_quarter_circle_coefficient` |
| `FLUIDFITTINGS.ORIFICE_COEFFICIENT_FROM_LOSS` | `d`: Pipe diameter in m, finite and positive; `d_o`: Bore diameter in m, finite and positive, less than d; `k`: Dimensionless loss coefficient on pipe velocity, finite and positive | `orifice::orifice_coefficient_from_loss` |
| `FLUIDFITTINGS.MASS_FLOW` | `meter`: Integer meter code: 0 OrificeCorner, 1 OrificeFlange, 2 OrificeDAndHalfD; 3 Isa1932Nozzle, 4 LongRadiusNozzle, 5 VenturiNozzle; `d`: Pipe diameter in m, finite and positive; `d_o`: Bore diameter in m, finite and positive, less than d; `dp`: Measured differential pressure in Pa, finite and positive; `rho`: Upstream density in kg/m^3, finite and positive; `mu`: Dynamic viscosity in Pa s, finite and positive; `epsilon`: Dimensionless expansibility, finite, greater than 0 and at most 1; 1 for liquids | `flow::mass_flow` |
| `FLUIDFITTINGS.DIFFERENTIAL_PRESSURE` | `meter`: Integer meter code: 0 OrificeCorner, 1 OrificeFlange, 2 OrificeDAndHalfD; 3 Isa1932Nozzle, 4 LongRadiusNozzle, 5 VenturiNozzle; `d`: Pipe diameter in m, finite and positive; `d_o`: Bore diameter in m, finite and positive, less than d; `qm`: Mass flow in kg/s, finite and positive; `rho`: Upstream density in kg/m^3, finite and positive; `mu`: Dynamic viscosity in Pa s, finite and positive; `epsilon`: Dimensionless expansibility, finite, greater than 0 and at most 1; 1 for liquids | `flow::differential_pressure` |
| `FLUIDFITTINGS.CV_TO_KV` | `cv`: US flow coefficient in US gal/min at 1 psi, finite and positive | `valve::cv_to_kv` |
| `FLUIDFITTINGS.KV_TO_CV` | `kv`: Metric flow coefficient in m^3/h at 1 bar, finite and positive | `valve::kv_to_cv` |
| `FLUIDFITTINGS.K_TO_KV` | `k`: Dimensionless loss coefficient on pipe velocity, finite and positive; `d`: Pipe diameter in m, finite and positive | `valve::k_to_kv` |
| `FLUIDFITTINGS.KV_TO_K` | `kv`: Metric flow coefficient in m^3/h at 1 bar, finite and positive; `d`: Pipe diameter in m, finite and positive | `valve::kv_to_k` |
| `FLUIDFITTINGS.K_TO_CV` | `k`: Dimensionless loss coefficient on pipe velocity, finite and positive; `d`: Pipe diameter in m, finite and positive | `valve::k_to_cv` |
| `FLUIDFITTINGS.CV_TO_K` | `cv`: US flow coefficient in US gal/min at 1 psi, finite and positive; `d`: Pipe diameter in m, finite and positive | `valve::cv_to_k` |

## Errors

A failed call shows an Excel error with a hover message. The status of the module gives the error:

| Module kind | Excel error | Hover message |
|---|---|---|
| `invalid_input` (1), `no_value` (2) | `#NUM!` | The text of the module error, for example `invalid_input (k): must be finite and greater than 0`. |
| any other kind, including `bad_call` (100) | `#VALUE!` | The text of the module error, for example `bad_call: unknown function name: no_such`. |

`#N/A` is in the type of the error codes but no call gives it. An error that is not a module error (for example a missing engine) is not mapped and stays a JavaScript error.

## How it works

- `excel/src/functions.html` is the shared runtime page. It loads `excel/src/register.ts`, which waits for `Office.onReady`, loads the WebAssembly module, calls `setEngine` and associates every id with its function through `CustomFunctions.associate`.
- `excel/src/functions.ts` has one function per id; its JSDoc (`@customfunction`, `@param`, `@returns`) is the source of `excel/generated/functions.json`. `node excel/tools/addin.mjs functions-json --check` fails when the file differs from the JSDoc.
- `excel/src/engine.ts` holds the engine and maps a module error to an Excel error.
- The Rust bits are the `wasm/` crate and the core crate; the add-in has none of its own.

## Build and sideload

These are owner steps. The gate builds the add-in but does not sideload it, and needs no Excel.

1. From the repository root, build: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest.

The URLs in `excel/manifest.xml` are placeholders; replace them before use. The online `office-addin-manifest validate` is a check for the owner; the gate runs only the offline manifest check.

## Lint and tests

The gate steps (in `tools/gate.sh`) are: `functions.json` check, `tsc --strict`, eslint (typescript-eslint strict, no warning), `prettier --check`, the manifest check, the Node tests `excel/tests/*.test.ts` (`node:test`, no Excel needed) and the add-in build.

The host tools are in a prefix. Install them once:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

An exception to a lint rule is one line before the code, with a named rule and a reason: `// eslint-disable-next-line <rule> -- <reason>`. The gate refuses any other form of `eslint-disable`.

## Example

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
