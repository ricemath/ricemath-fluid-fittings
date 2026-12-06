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
  ["CHANGE_K_BASIS", fn.change_k_basis],
  ["PRESSURE_DROP", fn.pressure_drop],
  ["K_FROM_PRESSURE_DROP", fn.k_from_pressure_drop],
  ["BEND_ROUNDED", fn.bend_rounded],
  ["BEND_MITER", fn.bend_miter],
  ["CONTRACTION_SUDDEN", fn.contraction_sudden],
  ["CONTRACTION_ROUNDED", fn.contraction_rounded],
  ["CONTRACTION_CONICAL", fn.contraction_conical],
  ["CONTRACTION_BEVELED", fn.contraction_beveled],
  ["DIFFUSER_CONICAL", fn.diffuser_conical],
  ["DIFFUSER_CURVED", fn.diffuser_curved],
  ["DIFFUSER_PIPE_REDUCER", fn.diffuser_pipe_reducer],
  ["ENTRANCE_SHARP", fn.entrance_sharp],
  ["ENTRANCE_ROUNDED", fn.entrance_rounded],
  ["ENTRANCE_ANGLED", fn.entrance_angled],
  ["ENTRANCE_BEVELED", fn.entrance_beveled],
  ["ENTRANCE_BEVELED_ORIFICE", fn.entrance_beveled_orifice],
  ["ENTRANCE_DISTANCE", fn.entrance_distance],
  ["EXIT_NORMAL", fn.exit_normal],
  ["EXPANSION_SUDDEN", fn.expansion_sudden],
  ["ISA_1932_NOZZLE_COEFFICIENT", fn.isa_1932_nozzle_coefficient],
  ["LONG_RADIUS_NOZZLE_COEFFICIENT", fn.long_radius_nozzle_coefficient],
  ["VENTURI_NOZZLE_COEFFICIENT", fn.venturi_nozzle_coefficient],
  ["NOZZLE_EXPANSIBILITY", fn.nozzle_expansibility],
  ["ORIFICE_COEFFICIENT", fn.orifice_coefficient],
  ["ORIFICE_EXPANSIBILITY", fn.orifice_expansibility],
  ["ORIFICE_PRESSURE_LOSS", fn.orifice_pressure_loss],
  ["ORIFICE_LOSS_COEFFICIENT", fn.orifice_loss_coefficient],
  ["ORIFICE_QUARTER_CIRCLE_COEFFICIENT", fn.orifice_quarter_circle_coefficient],
  ["ORIFICE_COEFFICIENT_FROM_LOSS", fn.orifice_coefficient_from_loss],
  ["MASS_FLOW", fn.mass_flow],
  ["DIFFERENTIAL_PRESSURE", fn.differential_pressure],
  ["CV_TO_KV", fn.cv_to_kv],
  ["KV_TO_CV", fn.kv_to_cv],
  ["K_TO_KV", fn.k_to_kv],
  ["KV_TO_K", fn.kv_to_k],
  ["K_TO_CV", fn.k_to_cv],
  ["CV_TO_K", fn.cv_to_k],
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
