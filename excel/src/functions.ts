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
