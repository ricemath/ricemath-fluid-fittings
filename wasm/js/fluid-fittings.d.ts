// Declarations of fluid-fittings.js, written by hand.

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NO_CONVERGENCE: 3;
  NULL_POINTER: 4;
  PANIC: 5;
  UNKNOWN_ERROR: 6;
  BAD_CALL: 100;
}>;

/** The detail record of a failed call. */
export interface ErrorDetail {
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}

export class FluidFittingsError extends Error implements ErrorDetail {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}

/** One member for each function of the module; every function gives one number. */
export interface Functions {
  cvToKv(cv: number): number;
  kvToCv(kv: number): number;
  kToKv(k: number, d: number): number;
  kvToK(kv: number, d: number): number;
  kToCv(k: number, d: number): number;
  cvToK(cv: number, d: number): number;
  changeKBasis(k1: number, d1: number, d2: number): number;
  pressureDrop(k: number, rho: number, v: number): number;
  kFromPressureDrop(dp: number, rho: number, v: number): number;
  expansionSudden(d1: number, d2: number): number;
  entranceSharp(): number;
  exitNormal(): number;
  entranceRounded(d: number, rc: number): number;
  entranceAngled(angle: number): number;
  entranceBeveled(d: number, l: number, angle: number): number;
  entranceDistance(d: number, t: number): number;
  contractionSudden(d1: number, d2: number): number;
  contractionRounded(d1: number, d2: number, rc: number): number;
  contractionConical(d1: number, d2: number, angle: number, fd: number): number;
  diffuserConical(d1: number, d2: number, angle: number, fd: number): number;
  bendRounded(d: number, rc: number, angle: number, fd: number): number;
  bendMiter(angle: number): number;
  orificeExpansibility(d: number, d_o: number, p1: number, p2: number, kappa: number): number;
  orificePressureLoss(d: number, d_o: number, c: number, dp: number): number;
  orificeLossCoefficient(d: number, d_o: number, c: number): number;
  isa1932NozzleCoefficient(d: number, d_o: number, re_d: number): number;
  longRadiusNozzleCoefficient(d: number, d_o: number, re_d: number): number;
  venturiNozzleCoefficient(d: number, d_o: number): number;
  nozzleExpansibility(d: number, d_o: number, p1: number, p2: number, kappa: number): number;
  orificeCoefficient(d: number, d_o: number, re_d: number, taps: number): number;
  massFlow(meter: number, d: number, d_o: number, dp: number, rho: number, mu: number, epsilon: number): number;
  differentialPressure(meter: number, d: number, d_o: number, qm: number, rho: number, mu: number, epsilon: number): number;
  contractionBeveled(d1: number, d2: number, l: number, angle: number): number;
  diffuserCurved(d1: number, d2: number, l: number): number;
  diffuserPipeReducer(d1: number, d2: number, l: number, fd1: number, fd2: number): number;
  entranceBeveledOrifice(d: number, d_o: number, l: number, angle: number): number;
  orificeQuarterCircleCoefficient(d: number, d_o: number): number;
  orificeCoefficientFromLoss(d: number, d_o: number, k: number): number;
}

/** A precision object: `call` by function name, and one member for each function. */
export interface Precision extends Functions {
  call(name: string, args: ArrayLike<number>): number;
}

export interface Module {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

/**
 * Instantiates the module. With no argument, loads the module file `fluid-fittings.wasm` packaged
 * next to the JavaScript file (node:fs in Node, fetch in a browser).
 */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
