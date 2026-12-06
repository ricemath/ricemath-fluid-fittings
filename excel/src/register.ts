import { load } from "../../wasm/js/fluid-fittings.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as fn from "./functions.ts";

// Only the parts of the Office.js API that this page uses.
declare const Office: { onReady: () => Promise<unknown> };
declare const CustomFunctions: {
  associate: (id: string, fn: (...args: number[]) => number) => void;
  Error: new (code: string, message?: string) => Error;
};
declare const ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };

/** The id of every custom function and its implementation. */
const FUNCTIONS: [string, (...args: number[]) => number][] = [
  ["CHANGE_K_BASIS", fn.change_k_basis as (...args: number[]) => number],
  ["PRESSURE_DROP", fn.pressure_drop as (...args: number[]) => number],
  ["K_FROM_PRESSURE_DROP", fn.k_from_pressure_drop as (...args: number[]) => number],
  ["BEND_ROUNDED", fn.bend_rounded as (...args: number[]) => number],
  ["BEND_MITER", fn.bend_miter as (...args: number[]) => number],
  ["CONTRACTION_SUDDEN", fn.contraction_sudden as (...args: number[]) => number],
  ["CONTRACTION_ROUNDED", fn.contraction_rounded as (...args: number[]) => number],
  ["CONTRACTION_CONICAL", fn.contraction_conical as (...args: number[]) => number],
  ["CONTRACTION_BEVELED", fn.contraction_beveled as (...args: number[]) => number],
  ["DIFFUSER_CONICAL", fn.diffuser_conical as (...args: number[]) => number],
  ["DIFFUSER_CURVED", fn.diffuser_curved as (...args: number[]) => number],
  ["DIFFUSER_PIPE_REDUCER", fn.diffuser_pipe_reducer as (...args: number[]) => number],
  ["ENTRANCE_SHARP", fn.entrance_sharp as (...args: number[]) => number],
  ["ENTRANCE_ROUNDED", fn.entrance_rounded as (...args: number[]) => number],
  ["ENTRANCE_ANGLED", fn.entrance_angled as (...args: number[]) => number],
  ["ENTRANCE_BEVELED", fn.entrance_beveled as (...args: number[]) => number],
  ["ENTRANCE_BEVELED_ORIFICE", fn.entrance_beveled_orifice as (...args: number[]) => number],
  ["ENTRANCE_DISTANCE", fn.entrance_distance as (...args: number[]) => number],
  ["EXIT_NORMAL", fn.exit_normal as (...args: number[]) => number],
  ["EXPANSION_SUDDEN", fn.expansion_sudden as (...args: number[]) => number],
  ["ISA_1932_NOZZLE_COEFFICIENT", fn.isa_1932_nozzle_coefficient as (...args: number[]) => number],
  [
    "LONG_RADIUS_NOZZLE_COEFFICIENT",
    fn.long_radius_nozzle_coefficient as (...args: number[]) => number,
  ],
  ["VENTURI_NOZZLE_COEFFICIENT", fn.venturi_nozzle_coefficient as (...args: number[]) => number],
  ["NOZZLE_EXPANSIBILITY", fn.nozzle_expansibility as (...args: number[]) => number],
  ["ORIFICE_COEFFICIENT", fn.orifice_coefficient as (...args: number[]) => number],
  ["ORIFICE_EXPANSIBILITY", fn.orifice_expansibility as (...args: number[]) => number],
  ["ORIFICE_PRESSURE_LOSS", fn.orifice_pressure_loss as (...args: number[]) => number],
  ["ORIFICE_LOSS_COEFFICIENT", fn.orifice_loss_coefficient as (...args: number[]) => number],
  [
    "ORIFICE_QUARTER_CIRCLE_COEFFICIENT",
    fn.orifice_quarter_circle_coefficient as (...args: number[]) => number,
  ],
  [
    "ORIFICE_COEFFICIENT_FROM_LOSS",
    fn.orifice_coefficient_from_loss as (...args: number[]) => number,
  ],
  ["MASS_FLOW", fn.mass_flow as (...args: number[]) => number],
  ["DIFFERENTIAL_PRESSURE", fn.differential_pressure as (...args: number[]) => number],
  ["CV_TO_KV", fn.cv_to_kv as (...args: number[]) => number],
  ["KV_TO_CV", fn.kv_to_cv as (...args: number[]) => number],
  ["K_TO_KV", fn.k_to_kv as (...args: number[]) => number],
  ["KV_TO_K", fn.kv_to_k as (...args: number[]) => number],
  ["K_TO_CV", fn.k_to_cv as (...args: number[]) => number],
  ["CV_TO_K", fn.cv_to_k as (...args: number[]) => number],
];

const CODES: Record<string, string> = {
  "#NUM!": ErrorCode.invalidNumber,
  "#N/A": ErrorCode.notAvailable,
  "#VALUE!": ErrorCode.invalidValue,
};

await Office.onReady();
const response = await fetch(new URL("ricemath_fluid_fittings_wasm.wasm", import.meta.url));
setEngine(await load(await response.arrayBuffer()));
setErrorFactory((code, message) => new CustomFunctions.Error(CODES[code] ?? code, message));
for (const [id, implementation] of FUNCTIONS) CustomFunctions.associate(id, implementation);
