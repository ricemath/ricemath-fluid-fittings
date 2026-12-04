import { call, engine } from "./engine.ts";

/**
 * Refer a loss coefficient to a new diameter at the same flow and pressure loss.
 * @customfunction CHANGE_K_BASIS
 * @param k1 Dimensionless loss coefficient, finite and nonnegative.
 * @param d1 Original diameter, finite and positive, in the same length unit as d2.
 * @param d2 New diameter, finite and positive, in the same length unit as d1.
 * @returns Dimensionless loss coefficient at d2.
 */
export function change_k_basis(k1: number, d1: number, d2: number): number {
  return call(() => engine().f64.changeKBasis(k1, d1, d2));
}

/**
 * Compute pressure loss from a coefficient, density and reference velocity.
 * @customfunction PRESSURE_DROP
 * @param k Dimensionless loss coefficient, finite and nonnegative.
 * @param rho Density in kg/m^3, finite and positive.
 * @param v Reference velocity in m/s, finite; zero and negative values are allowed.
 * @returns Pressure drop in Pa.
 */
export function pressure_drop(k: number, rho: number, v: number): number {
  return call(() => engine().f64.pressureDrop(k, rho, v));
}

/**
 * Infer a loss coefficient from pressure loss, density and reference velocity.
 * @customfunction K_FROM_PRESSURE_DROP
 * @param dp Pressure drop in Pa, finite and nonnegative.
 * @param rho Density in kg/m^3, finite and positive.
 * @param v Reference velocity in m/s, finite and nonzero; either sign is allowed.
 * @returns Dimensionless loss coefficient.
 */
export function k_from_pressure_drop(dp: number, rho: number, v: number): number {
  return call(() => engine().f64.kFromPressureDrop(dp, rho, v));
}

/**
 * Compute a smooth bend loss coefficient referred to the pipe velocity.
 * @customfunction BEND_ROUNDED
 * @param d Pipe diameter, finite and positive, in the same length unit as rc.
 * @param rc Bend radius, finite and positive, in the same length unit as d.
 * @param angle Bend angle in degrees, finite and greater than 0 and at most 180.
 * @param fd Dimensionless Darcy friction factor, finite and nonnegative.
 * @returns Dimensionless loss coefficient.
 */
export function bend_rounded(d: number, rc: number, angle: number, fd: number): number {
  return call(() => engine().f64.bendRounded(d, rc, angle, fd));
}

/**
 * Compute a miter bend loss coefficient referred to the pipe velocity.
 * @customfunction BEND_MITER
 * @param angle Bend angle in degrees, finite and greater than 0 and at most 180.
 * @returns Dimensionless loss coefficient.
 */
export function bend_miter(angle: number): number {
  return call(() => engine().f64.bendMiter(angle));
}

/**
 * Compute a sudden contraction loss coefficient referred to velocity in d2.
 * @customfunction CONTRACTION_SUDDEN
 * @param d1 Upstream diameter, finite and positive, in the same length unit as d2.
 * @param d2 Downstream diameter, finite and positive, at most d1, in the same unit.
 * @returns Dimensionless loss coefficient.
 */
export function contraction_sudden(d1: number, d2: number): number {
  return call(() => engine().f64.contractionSudden(d1, d2));
}

/**
 * Compute a rounded contraction loss coefficient referred to velocity in d2.
 * @customfunction CONTRACTION_ROUNDED
 * @param d1 Upstream diameter, finite and positive, in the same length unit as d2 and rc.
 * @param d2 Downstream diameter, finite and positive, at most d1, in the same unit.
 * @param rc Inlet radius, finite and nonnegative, at most d2, in the same unit.
 * @returns Dimensionless loss coefficient.
 */
export function contraction_rounded(d1: number, d2: number, rc: number): number {
  return call(() => engine().f64.contractionRounded(d1, d2, rc));
}

/**
 * Compute a conical contraction loss coefficient referred to velocity in d2.
 * @customfunction CONTRACTION_CONICAL
 * @param d1 Upstream diameter, finite and positive, in the same length unit as d2.
 * @param d2 Downstream diameter, finite and positive, at most d1, in the same unit.
 * @param angle Full cone angle in degrees, finite and greater than 0 and at most 180.
 * @param fd Dimensionless Darcy friction factor, finite and nonnegative.
 * @returns Dimensionless loss coefficient.
 */
export function contraction_conical(d1: number, d2: number, angle: number, fd: number): number {
  return call(() => engine().f64.contractionConical(d1, d2, angle, fd));
}

/**
 * Compute a beveled contraction loss coefficient referred to velocity in d2.
 * @customfunction CONTRACTION_BEVELED
 * @param d1 Upstream diameter, finite and positive, in the same length unit as d2 and l.
 * @param d2 Downstream diameter, finite and positive, less than d1, in the same unit.
 * @param l Bevel length, finite and nonnegative, in the same unit as the diameters.
 * @param angle Full bevel angle in degrees, finite and greater than 0 and less than 180.
 * @returns Dimensionless loss coefficient.
 */
export function contraction_beveled(d1: number, d2: number, l: number, angle: number): number {
  return call(() => engine().f64.contractionBeveled(d1, d2, l, angle));
}

/**
 * Compute a conical diffuser loss coefficient referred to velocity in d1.
 * @customfunction DIFFUSER_CONICAL
 * @param d1 Upstream diameter, finite and positive, at most d2, in the same length unit.
 * @param d2 Downstream diameter, finite and positive, in the same length unit as d1.
 * @param angle Full cone angle in degrees, finite and greater than 0 and at most 180.
 * @param fd Dimensionless Darcy friction factor, finite and nonnegative.
 * @returns Dimensionless loss coefficient.
 */
export function diffuser_conical(d1: number, d2: number, angle: number, fd: number): number {
  return call(() => engine().f64.diffuserConical(d1, d2, angle, fd));
}

/**
 * Compute a curved diffuser loss coefficient referred to velocity in d1.
 * @customfunction DIFFUSER_CURVED
 * @param d1 Upstream diameter, finite and positive, at most d2, in the same length unit.
 * @param d2 Downstream diameter, finite and positive, in the same length unit as d1 and l.
 * @param l Diffuser length, finite and nonnegative, in the same unit as the diameters.
 * @returns Dimensionless loss coefficient.
 */
export function diffuser_curved(d1: number, d2: number, l: number): number {
  return call(() => engine().f64.diffuserCurved(d1, d2, l));
}

/**
 * Compute an expanding pipe reducer loss coefficient referred to velocity in d1.
 * @customfunction DIFFUSER_PIPE_REDUCER
 * @param d1 Upstream diameter, finite and positive, less than d2, in the same length unit.
 * @param d2 Downstream diameter, finite and positive, in the same length unit as d1 and l.
 * @param l Reducer length, finite and positive, in the same unit as the diameters.
 * @param fd1 Upstream dimensionless Darcy friction factor, finite and nonnegative.
 * @param fd2 Downstream dimensionless Darcy friction factor, finite and nonnegative.
 * @returns Dimensionless loss coefficient.
 */
export function diffuser_pipe_reducer(
  d1: number,
  d2: number,
  l: number,
  fd1: number,
  fd2: number,
): number {
  return call(() => engine().f64.diffuserPipeReducer(d1, d2, l, fd1, fd2));
}

/**
 * Compute a sharp entrance loss coefficient referred to the pipe velocity.
 * @customfunction ENTRANCE_SHARP
 * @returns Dimensionless loss coefficient.
 */
export function entrance_sharp(): number {
  return call(() => engine().f64.entranceSharp());
}

/**
 * Compute a rounded entrance loss coefficient referred to the pipe velocity.
 * @customfunction ENTRANCE_ROUNDED
 * @param d Pipe diameter, finite and positive, in the same length unit as rc.
 * @param rc Inlet radius, finite and nonnegative, in the same length unit as d.
 * @returns Dimensionless loss coefficient.
 */
export function entrance_rounded(d: number, rc: number): number {
  return call(() => engine().f64.entranceRounded(d, rc));
}

/**
 * Compute an angled entrance loss coefficient referred to the pipe velocity.
 * @customfunction ENTRANCE_ANGLED
 * @param angle Entrance angle in degrees, finite and greater than 0 and at most 90.
 * @returns Dimensionless loss coefficient.
 */
export function entrance_angled(angle: number): number {
  return call(() => engine().f64.entranceAngled(angle));
}

/**
 * Compute a beveled entrance loss coefficient referred to the pipe velocity.
 * @customfunction ENTRANCE_BEVELED
 * @param d Pipe diameter, finite and positive, in the same length unit as l.
 * @param l Bevel length, finite and nonnegative, in the same length unit as d.
 * @param angle Bevel angle in degrees, finite and between 0 and 90 inclusive.
 * @returns Dimensionless loss coefficient.
 */
export function entrance_beveled(d: number, l: number, angle: number): number {
  return call(() => engine().f64.entranceBeveled(d, l, angle));
}

/**
 * Compute a beveled orifice entrance loss coefficient referred to the pipe velocity.
 * @customfunction ENTRANCE_BEVELED_ORIFICE
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o and l.
 * @param d_o Orifice diameter, finite and positive, at most d, in the same unit.
 * @param l Bevel length, finite and nonnegative, in the same unit as the diameters.
 * @param angle Bevel angle in degrees, finite and between 0 and 90 inclusive.
 * @returns Dimensionless loss coefficient.
 */
export function entrance_beveled_orifice(d: number, d_o: number, l: number, angle: number): number {
  return call(() => engine().f64.entranceBeveledOrifice(d, d_o, l, angle));
}

/**
 * Compute a projecting entrance loss coefficient referred to the pipe velocity.
 * @customfunction ENTRANCE_DISTANCE
 * @param d Pipe diameter, finite and positive, in the same length unit as t.
 * @param t Wall thickness or distance, finite and nonnegative, in the same length unit as d.
 * @returns Dimensionless loss coefficient.
 */
export function entrance_distance(d: number, t: number): number {
  return call(() => engine().f64.entranceDistance(d, t));
}

/**
 * Compute a normal exit loss coefficient referred to the pipe velocity.
 * @customfunction EXIT_NORMAL
 * @returns Dimensionless loss coefficient.
 */
export function exit_normal(): number {
  return call(() => engine().f64.exitNormal());
}

/**
 * Compute a sudden expansion loss coefficient referred to velocity in d1.
 * @customfunction EXPANSION_SUDDEN
 * @param d1 Upstream diameter, finite and positive, at most d2, in the same length unit.
 * @param d2 Downstream diameter, finite and positive, in the same length unit as d1.
 * @returns Dimensionless loss coefficient.
 */
export function expansion_sudden(d1: number, d2: number): number {
  return call(() => engine().f64.expansionSudden(d1, d2));
}

/**
 * Compute the ISA 1932 nozzle discharge coefficient.
 * @customfunction ISA_1932_NOZZLE_COEFFICIENT
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o.
 * @param d_o Throat diameter, finite and positive, less than d, in the same unit.
 * @param re_d Dimensionless pipe Reynolds number, finite and positive.
 * @returns Dimensionless discharge coefficient.
 */
export function isa_1932_nozzle_coefficient(d: number, d_o: number, re_d: number): number {
  return call(() => engine().f64.isa1932NozzleCoefficient(d, d_o, re_d));
}

/**
 * Compute the long radius nozzle discharge coefficient.
 * @customfunction LONG_RADIUS_NOZZLE_COEFFICIENT
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o.
 * @param d_o Throat diameter, finite and positive, less than d, in the same unit.
 * @param re_d Dimensionless pipe Reynolds number, finite and positive.
 * @returns Dimensionless discharge coefficient.
 */
export function long_radius_nozzle_coefficient(d: number, d_o: number, re_d: number): number {
  return call(() => engine().f64.longRadiusNozzleCoefficient(d, d_o, re_d));
}

/**
 * Compute the venturi nozzle discharge coefficient.
 * @customfunction VENTURI_NOZZLE_COEFFICIENT
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o.
 * @param d_o Throat diameter, finite and positive, less than d, in the same unit.
 * @returns Dimensionless discharge coefficient.
 */
export function venturi_nozzle_coefficient(d: number, d_o: number): number {
  return call(() => engine().f64.venturiNozzleCoefficient(d, d_o));
}

/**
 * Compute the nozzle gas expansibility factor.
 * @customfunction NOZZLE_EXPANSIBILITY
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o.
 * @param d_o Throat diameter, finite and positive, less than d, in the same unit.
 * @param p1 Upstream absolute pressure, finite and positive, in the same pressure unit as p2.
 * @param p2 Downstream absolute pressure, finite and positive, at most p1, in the same unit.
 * @param kappa Dimensionless isentropic exponent, finite and greater than 1.
 * @returns Dimensionless expansibility factor.
 */
export function nozzle_expansibility(
  d: number,
  d_o: number,
  p1: number,
  p2: number,
  kappa: number,
): number {
  return call(() => engine().f64.nozzleExpansibility(d, d_o, p1, p2, kappa));
}

/**
 * Compute the sharp-edged orifice discharge coefficient.
 * @customfunction ORIFICE_COEFFICIENT
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @param re_d Dimensionless pipe Reynolds number, finite and positive.
 * @param taps Integer tap code: 0 Corner, 1 Flange, 2 DAndHalfD.
 * @returns Dimensionless discharge coefficient.
 */
export function orifice_coefficient(d: number, d_o: number, re_d: number, taps: number): number {
  return call(() => engine().f64.orificeCoefficient(d, d_o, re_d, taps));
}

/**
 * Compute the orifice gas expansibility factor.
 * @customfunction ORIFICE_EXPANSIBILITY
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, at most d.
 * @param p1 Upstream absolute pressure in Pa, finite and positive.
 * @param p2 Downstream absolute pressure in Pa, finite and positive, at most p1.
 * @param kappa Dimensionless isentropic exponent, finite and positive.
 * @returns Dimensionless expansibility factor.
 */
export function orifice_expansibility(
  d: number,
  d_o: number,
  p1: number,
  p2: number,
  kappa: number,
): number {
  return call(() => engine().f64.orificeExpansibility(d, d_o, p1, p2, kappa));
}

/**
 * Compute the permanent orifice pressure loss.
 * @customfunction ORIFICE_PRESSURE_LOSS
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, at most d.
 * @param c Dimensionless discharge coefficient, finite and positive.
 * @param dp Measured differential pressure in Pa, finite and nonnegative.
 * @returns Permanent pressure loss in Pa.
 */
export function orifice_pressure_loss(d: number, d_o: number, c: number, dp: number): number {
  return call(() => engine().f64.orificePressureLoss(d, d_o, c, dp));
}

/**
 * Compute the permanent orifice loss coefficient on pipe velocity.
 * @customfunction ORIFICE_LOSS_COEFFICIENT
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, at most d.
 * @param c Dimensionless discharge coefficient, finite and positive.
 * @returns Dimensionless loss coefficient.
 */
export function orifice_loss_coefficient(d: number, d_o: number, c: number): number {
  return call(() => engine().f64.orificeLossCoefficient(d, d_o, c));
}

/**
 * Compute the quarter-circle orifice discharge coefficient.
 * @customfunction ORIFICE_QUARTER_CIRCLE_COEFFICIENT
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @returns Dimensionless discharge coefficient.
 */
export function orifice_quarter_circle_coefficient(d: number, d_o: number): number {
  return call(() => engine().f64.orificeQuarterCircleCoefficient(d, d_o));
}

/**
 * Recover the orifice discharge coefficient from permanent loss.
 * @customfunction ORIFICE_COEFFICIENT_FROM_LOSS
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @param k Dimensionless loss coefficient on pipe velocity, finite and positive.
 * @returns Dimensionless discharge coefficient.
 */
export function orifice_coefficient_from_loss(d: number, d_o: number, k: number): number {
  return call(() => engine().f64.orificeCoefficientFromLoss(d, d_o, k));
}

/**
 * Compute mass flow from measured differential pressure.
 * @customfunction MASS_FLOW
 * @param meter Integer meter code: 0 OrificeCorner, 1 OrificeFlange, 2 OrificeDAndHalfD; 3 Isa1932Nozzle, 4 LongRadiusNozzle, 5 VenturiNozzle.
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @param dp Measured differential pressure in Pa, finite and positive.
 * @param rho Upstream density in kg/m^3, finite and positive.
 * @param mu Dynamic viscosity in Pa s, finite and positive.
 * @param epsilon Dimensionless expansibility, finite, greater than 0 and at most 1; 1 for liquids.
 * @returns Mass flow in kg/s.
 */
export function mass_flow(
  meter: number,
  d: number,
  d_o: number,
  dp: number,
  rho: number,
  mu: number,
  epsilon: number,
): number {
  return call(() => engine().f64.massFlow(meter, d, d_o, dp, rho, mu, epsilon));
}

/**
 * Compute differential pressure from mass flow.
 * @customfunction DIFFERENTIAL_PRESSURE
 * @param meter Integer meter code: 0 OrificeCorner, 1 OrificeFlange, 2 OrificeDAndHalfD; 3 Isa1932Nozzle, 4 LongRadiusNozzle, 5 VenturiNozzle.
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @param qm Mass flow in kg/s, finite and positive.
 * @param rho Upstream density in kg/m^3, finite and positive.
 * @param mu Dynamic viscosity in Pa s, finite and positive.
 * @param epsilon Dimensionless expansibility, finite, greater than 0 and at most 1; 1 for liquids.
 * @returns Differential pressure in Pa.
 */
export function differential_pressure(
  meter: number,
  d: number,
  d_o: number,
  qm: number,
  rho: number,
  mu: number,
  epsilon: number,
): number {
  return call(() => engine().f64.differentialPressure(meter, d, d_o, qm, rho, mu, epsilon));
}

/**
 * Convert a US valve flow coefficient to metric.
 * @customfunction CV_TO_KV
 * @param cv US flow coefficient in US gal/min at 1 psi, finite and positive.
 * @returns Metric flow coefficient in m^3/h at 1 bar.
 */
export function cv_to_kv(cv: number): number {
  return call(() => engine().f64.cvToKv(cv));
}

/**
 * Convert a metric valve flow coefficient to US units.
 * @customfunction KV_TO_CV
 * @param kv Metric flow coefficient in m^3/h at 1 bar, finite and positive.
 * @returns US flow coefficient in US gal/min at 1 psi.
 */
export function kv_to_cv(kv: number): number {
  return call(() => engine().f64.kvToCv(kv));
}

/**
 * Convert a pipe loss coefficient to a metric flow coefficient.
 * @customfunction K_TO_KV
 * @param k Dimensionless loss coefficient on pipe velocity, finite and positive.
 * @param d Pipe diameter in m, finite and positive.
 * @returns Metric flow coefficient in m^3/h at 1 bar.
 */
export function k_to_kv(k: number, d: number): number {
  return call(() => engine().f64.kToKv(k, d));
}

/**
 * Convert a metric flow coefficient to a pipe loss coefficient.
 * @customfunction KV_TO_K
 * @param kv Metric flow coefficient in m^3/h at 1 bar, finite and positive.
 * @param d Pipe diameter in m, finite and positive.
 * @returns Dimensionless loss coefficient on pipe velocity.
 */
export function kv_to_k(kv: number, d: number): number {
  return call(() => engine().f64.kvToK(kv, d));
}

/**
 * Convert a pipe loss coefficient to a US flow coefficient.
 * @customfunction K_TO_CV
 * @param k Dimensionless loss coefficient on pipe velocity, finite and positive.
 * @param d Pipe diameter in m, finite and positive.
 * @returns US flow coefficient in US gal/min at 1 psi.
 */
export function k_to_cv(k: number, d: number): number {
  return call(() => engine().f64.kToCv(k, d));
}

/**
 * Convert a US flow coefficient to a pipe loss coefficient.
 * @customfunction CV_TO_K
 * @param cv US flow coefficient in US gal/min at 1 psi, finite and positive.
 * @param d Pipe diameter in m, finite and positive.
 * @returns Dimensionless loss coefficient on pipe velocity.
 */
export function cv_to_k(cv: number, d: number): number {
  return call(() => engine().f64.cvToK(cv, d));
}
