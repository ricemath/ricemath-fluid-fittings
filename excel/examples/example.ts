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
  cell("=FLUIDFITTINGS.CV_TO_K(10, 0.1)", () => fn.cv_to_k(10, 0.1)),
  cell("=FLUIDFITTINGS.PRESSURE_DROP(0.5, 998, 2)", () => fn.pressure_drop(0.5, 998, 2)),
  cell("=FLUIDFITTINGS.EXPANSION_SUDDEN(0.05, 0.1)", () => fn.expansion_sudden(0.05, 0.1)),
  cell("=FLUIDFITTINGS.BEND_MITER(45)", () => fn.bend_miter(45)),
  cell("=FLUIDFITTINGS.ORIFICE_COEFFICIENT(0.1, 0.05, 100000, 0)", () =>
    fn.orifice_coefficient(0.1, 0.05, 100000, 0),
  ),
  cell("=FLUIDFITTINGS.K_TO_CV(-1, 0.1)", () => fn.k_to_cv(-1, 0.1)),
  cell("=FLUIDFITTINGS.<unknown call>()", () => call(() => engine().f64.call("no_such", []))),
];
console.log(rows.join("\n"));
