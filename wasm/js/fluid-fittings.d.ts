// Declarations of fluid-fittings.js; number forms are generated separately.
import type { NumberForms } from './number-forms.js';
export type { Ratio, RatioInput } from './number-forms.js';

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

/** A measured number: a value and its standard deviation in the unit of the value. */
export interface Measured {
  readonly value: number;
  readonly stdDev: number;
}

/** A plain number, or a measured number; the plain number is exact. */
export type Input = number | Measured;

/** The result of a call with at least one measured input. */
export interface MeasuredResult {
  readonly value: number;
  readonly stdDev: number;
  /** The full gradient: the partial derivative for each real input, in argument order. */
  readonly gradient: readonly number[];
  /** Warnings, for example `near_limit: d`. */
  readonly warnings: readonly string[];
  /** Outputs with no correct deviation, with the reason. Empty: every function has one output. */
  readonly unavailable: Readonly<Record<string, string>>;
}

/**
 * One member for each function of the module. The plain overload comes first and gives one number;
 * the second overload takes `{ value, stdDev }` records mixed with plain numbers.
 */
export interface Functions extends NumberForms {
  cvToKv(cv: number): number;
  cvToKv(cv: Input): MeasuredResult;
  kvToCv(kv: number): number;
  kvToCv(kv: Input): MeasuredResult;
  kToKv(k: number, d: number): number;
  kToKv(k: Input, d: Input): MeasuredResult;
  kvToK(kv: number, d: number): number;
  kvToK(kv: Input, d: Input): MeasuredResult;
  kToCv(k: number, d: number): number;
  kToCv(k: Input, d: Input): MeasuredResult;
  cvToK(cv: number, d: number): number;
  cvToK(cv: Input, d: Input): MeasuredResult;
  changeKBasis(k1: number, d1: number, d2: number): number;
  changeKBasis(k1: Input, d1: Input, d2: Input): MeasuredResult;
  pressureDrop(k: number, rho: number, v: number): number;
  pressureDrop(k: Input, rho: Input, v: Input): MeasuredResult;
  kFromPressureDrop(dp: number, rho: number, v: number): number;
  kFromPressureDrop(dp: Input, rho: Input, v: Input): MeasuredResult;
  expansionSudden(d1: number, d2: number): number;
  expansionSudden(d1: Input, d2: Input): MeasuredResult;
  entranceSharp(): number;
  exitNormal(): number;
  entranceRounded(d: number, rc: number): number;
  entranceRounded(d: Input, rc: Input): MeasuredResult;
  entranceAngled(angle: number): number;
  entranceAngled(angle: Input): MeasuredResult;
  entranceBeveled(d: number, l: number, angle: number): number;
  entranceBeveled(d: Input, l: Input, angle: Input): MeasuredResult;
  entranceDistance(d: number, t: number): number;
  entranceDistance(d: Input, t: Input): MeasuredResult;
  contractionSudden(d1: number, d2: number): number;
  contractionSudden(d1: Input, d2: Input): MeasuredResult;
  contractionRounded(d1: number, d2: number, rc: number): number;
  contractionRounded(d1: Input, d2: Input, rc: Input): MeasuredResult;
  contractionConical(d1: number, d2: number, angle: number, fd: number): number;
  contractionConical(d1: Input, d2: Input, angle: Input, fd: Input): MeasuredResult;
  diffuserConical(d1: number, d2: number, angle: number, fd: number): number;
  diffuserConical(d1: Input, d2: Input, angle: Input, fd: Input): MeasuredResult;
  bendRounded(d: number, rc: number, angle: number, fd: number): number;
  bendRounded(d: Input, rc: Input, angle: Input, fd: Input): MeasuredResult;
  bendMiter(angle: number): number;
  bendMiter(angle: Input): MeasuredResult;
  orificeExpansibility(d: number, d_o: number, p1: number, p2: number, kappa: number): number;
  orificeExpansibility(d: Input, d_o: Input, p1: Input, p2: Input, kappa: Input): MeasuredResult;
  orificePressureLoss(d: number, d_o: number, c: number, dp: number): number;
  orificePressureLoss(d: Input, d_o: Input, c: Input, dp: Input): MeasuredResult;
  orificeLossCoefficient(d: number, d_o: number, c: number): number;
  orificeLossCoefficient(d: Input, d_o: Input, c: Input): MeasuredResult;
  isa1932NozzleCoefficient(d: number, d_o: number, re_d: number): number;
  isa1932NozzleCoefficient(d: Input, d_o: Input, re_d: Input): MeasuredResult;
  longRadiusNozzleCoefficient(d: number, d_o: number, re_d: number): number;
  longRadiusNozzleCoefficient(d: Input, d_o: Input, re_d: Input): MeasuredResult;
  venturiNozzleCoefficient(d: number, d_o: number): number;
  venturiNozzleCoefficient(d: Input, d_o: Input): MeasuredResult;
  nozzleExpansibility(d: number, d_o: number, p1: number, p2: number, kappa: number): number;
  nozzleExpansibility(d: Input, d_o: Input, p1: Input, p2: Input, kappa: Input): MeasuredResult;
  orificeCoefficient(d: number, d_o: number, re_d: number, taps: number): number;
  orificeCoefficient(d: Input, d_o: Input, re_d: Input, taps: number): MeasuredResult;
  massFlow(meter: number, d: number, d_o: number, dp: number, rho: number, mu: number, epsilon: number): number;
  massFlow(meter: number, d: Input, d_o: Input, dp: Input, rho: Input, mu: Input, epsilon: Input): MeasuredResult;
  differentialPressure(meter: number, d: number, d_o: number, qm: number, rho: number, mu: number, epsilon: number): number;
  differentialPressure(meter: number, d: Input, d_o: Input, qm: Input, rho: Input, mu: Input, epsilon: Input): MeasuredResult;
  contractionBeveled(d1: number, d2: number, l: number, angle: number): number;
  contractionBeveled(d1: Input, d2: Input, l: Input, angle: Input): MeasuredResult;
  diffuserCurved(d1: number, d2: number, l: number): number;
  diffuserCurved(d1: Input, d2: Input, l: Input): MeasuredResult;
  diffuserPipeReducer(d1: number, d2: number, l: number, fd1: number, fd2: number): number;
  diffuserPipeReducer(d1: Input, d2: Input, l: Input, fd1: Input, fd2: Input): MeasuredResult;
  entranceBeveledOrifice(d: number, d_o: number, l: number, angle: number): number;
  entranceBeveledOrifice(d: Input, d_o: Input, l: Input, angle: Input): MeasuredResult;
  orificeQuarterCircleCoefficient(d: number, d_o: number): number;
  orificeQuarterCircleCoefficient(d: Input, d_o: Input): MeasuredResult;
  orificeCoefficientFromLoss(d: number, d_o: number, k: number): number;
  orificeCoefficientFromLoss(d: Input, d_o: Input, k: Input): MeasuredResult;
}

/** A precision object: `call` by function name, and one member for each function. */
export interface Precision extends Functions {
  call(name: string, args: ArrayLike<number>): number;
  call(name: string, args: ArrayLike<Input>): MeasuredResult;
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
