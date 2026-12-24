import { load } from "../../wasm/js/fluid-fittings.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as fn from "./functions.ts";
import * as un from "./uncertain.ts";

// Only the parts of the Office.js API that this page uses.
declare const Office: { onReady: () => Promise<unknown> };
declare const CustomFunctions: {
  associate: (id: string, fn: (...args: number[]) => unknown) => void;
  Error: new (code: string, message?: string) => Error;
};
declare const ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };

/** The id of every custom function and its implementation. */
const FUNCTIONS: [string, (...args: number[]) => unknown][] = [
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
  ["CHANGE_K_BASIS_U", un.change_k_basis_u],
  ["PRESSURE_DROP_U", un.pressure_drop_u],
  ["K_FROM_PRESSURE_DROP_U", un.k_from_pressure_drop_u],
  ["BEND_ROUNDED_U", un.bend_rounded_u],
  ["BEND_MITER_U", un.bend_miter_u],
  ["CONTRACTION_SUDDEN_U", un.contraction_sudden_u],
  ["CONTRACTION_ROUNDED_U", un.contraction_rounded_u],
  ["CONTRACTION_CONICAL_U", un.contraction_conical_u],
  ["CONTRACTION_BEVELED_U", un.contraction_beveled_u],
  ["DIFFUSER_CONICAL_U", un.diffuser_conical_u],
  ["DIFFUSER_CURVED_U", un.diffuser_curved_u],
  ["DIFFUSER_PIPE_REDUCER_U", un.diffuser_pipe_reducer_u],
  ["ENTRANCE_ROUNDED_U", un.entrance_rounded_u],
  ["ENTRANCE_ANGLED_U", un.entrance_angled_u],
  ["ENTRANCE_BEVELED_U", un.entrance_beveled_u],
  ["ENTRANCE_BEVELED_ORIFICE_U", un.entrance_beveled_orifice_u],
  ["ENTRANCE_DISTANCE_U", un.entrance_distance_u],
  ["EXPANSION_SUDDEN_U", un.expansion_sudden_u],
  ["ISA_1932_NOZZLE_COEFFICIENT_U", un.isa_1932_nozzle_coefficient_u],
  ["LONG_RADIUS_NOZZLE_COEFFICIENT_U", un.long_radius_nozzle_coefficient_u],
  ["VENTURI_NOZZLE_COEFFICIENT_U", un.venturi_nozzle_coefficient_u],
  ["NOZZLE_EXPANSIBILITY_U", un.nozzle_expansibility_u],
  ["ORIFICE_COEFFICIENT_U", un.orifice_coefficient_u],
  ["ORIFICE_EXPANSIBILITY_U", un.orifice_expansibility_u],
  ["ORIFICE_PRESSURE_LOSS_U", un.orifice_pressure_loss_u],
  ["ORIFICE_LOSS_COEFFICIENT_U", un.orifice_loss_coefficient_u],
  ["ORIFICE_QUARTER_CIRCLE_COEFFICIENT_U", un.orifice_quarter_circle_coefficient_u],
  ["ORIFICE_COEFFICIENT_FROM_LOSS_U", un.orifice_coefficient_from_loss_u],
  ["MASS_FLOW_U", un.mass_flow_u],
  ["DIFFERENTIAL_PRESSURE_U", un.differential_pressure_u],
  ["CV_TO_KV_U", un.cv_to_kv_u],
  ["KV_TO_CV_U", un.kv_to_cv_u],
  ["K_TO_KV_U", un.k_to_kv_u],
  ["KV_TO_K_U", un.kv_to_k_u],
  ["K_TO_CV_U", un.k_to_cv_u],
  ["CV_TO_K_U", un.cv_to_k_u],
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
