import { uncertain } from "./uncertain_core.ts";

/**
 * Same as CHANGE_K_BASIS with uncertainty: refer a loss coefficient to a new diameter at the same flow and pressure loss. One row: value, std_dev, note.
 * @customfunction CHANGE_K_BASIS_U
 * @param k1 Dimensionless loss coefficient, finite and nonnegative.
 * @param d1 Original diameter, finite and positive, in the same length unit as d2.
 * @param d2 New diameter, finite and positive, in the same length unit as d1.
 * @param k1_sd Standard deviation of k1, in the unit of k1; an empty cell counts as 0.
 * @param d1_sd Standard deviation of d1, in the unit of d1; an empty cell counts as 0.
 * @param d2_sd Standard deviation of d2, in the unit of d2; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function change_k_basis_u(
  k1: number,
  d1: number,
  d2: number,
  k1_sd: number,
  d1_sd: number,
  d2_sd: number,
): (number | string)[][] {
  return uncertain("changeKBasis", [k1, d1, d2], [k1_sd, d1_sd, d2_sd], [false, false, false]);
}

/**
 * Same as PRESSURE_DROP with uncertainty: compute pressure loss from a coefficient, density and reference velocity. One row: value, std_dev, note.
 * @customfunction PRESSURE_DROP_U
 * @param k Dimensionless loss coefficient, finite and nonnegative.
 * @param rho Density in kg/m^3, finite and positive.
 * @param v Reference velocity in m/s, finite; zero and negative values are allowed.
 * @param k_sd Standard deviation of k, in the unit of k; an empty cell counts as 0.
 * @param rho_sd Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @param v_sd Standard deviation of v, in the unit of v; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function pressure_drop_u(
  k: number,
  rho: number,
  v: number,
  k_sd: number,
  rho_sd: number,
  v_sd: number,
): (number | string)[][] {
  return uncertain("pressureDrop", [k, rho, v], [k_sd, rho_sd, v_sd], [false, false, false]);
}

/**
 * Same as K_FROM_PRESSURE_DROP with uncertainty: infer a loss coefficient from pressure loss, density and reference velocity. One row: value, std_dev, note.
 * @customfunction K_FROM_PRESSURE_DROP_U
 * @param dp Pressure drop in Pa, finite and nonnegative.
 * @param rho Density in kg/m^3, finite and positive.
 * @param v Reference velocity in m/s, finite and nonzero; either sign is allowed.
 * @param dp_sd Standard deviation of dp, in the unit of dp; an empty cell counts as 0.
 * @param rho_sd Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @param v_sd Standard deviation of v, in the unit of v; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function k_from_pressure_drop_u(
  dp: number,
  rho: number,
  v: number,
  dp_sd: number,
  rho_sd: number,
  v_sd: number,
): (number | string)[][] {
  return uncertain("kFromPressureDrop", [dp, rho, v], [dp_sd, rho_sd, v_sd], [false, false, false]);
}

/**
 * Same as BEND_ROUNDED with uncertainty: compute a smooth bend loss coefficient referred to the pipe velocity. One row: value, std_dev, note.
 * @customfunction BEND_ROUNDED_U
 * @param d Pipe diameter, finite and positive, in the same length unit as rc.
 * @param rc Bend radius, finite and positive, in the same length unit as d.
 * @param angle Bend angle in degrees, finite and greater than 0 and at most 180.
 * @param fd Dimensionless Darcy friction factor, finite and nonnegative.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param rc_sd Standard deviation of rc, in the unit of rc; an empty cell counts as 0.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @param fd_sd Standard deviation of fd, in the unit of fd; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function bend_rounded_u(
  d: number,
  rc: number,
  angle: number,
  fd: number,
  d_sd: number,
  rc_sd: number,
  angle_sd: number,
  fd_sd: number,
): (number | string)[][] {
  return uncertain(
    "bendRounded",
    [d, rc, angle, fd],
    [d_sd, rc_sd, angle_sd, fd_sd],
    [false, false, false, false],
  );
}

/**
 * Same as BEND_MITER with uncertainty: compute a miter bend loss coefficient referred to the pipe velocity. One row: value, std_dev, note.
 * @customfunction BEND_MITER_U
 * @param angle Bend angle in degrees, finite and greater than 0 and at most 180.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function bend_miter_u(angle: number, angle_sd: number): (number | string)[][] {
  return uncertain("bendMiter", [angle], [angle_sd], [false]);
}

/**
 * Same as CONTRACTION_SUDDEN with uncertainty: compute a sudden contraction loss coefficient referred to velocity in d2. One row: value, std_dev, note.
 * @customfunction CONTRACTION_SUDDEN_U
 * @param d1 Upstream diameter, finite and positive, in the same length unit as d2.
 * @param d2 Downstream diameter, finite and positive, at most d1, in the same unit.
 * @param d1_sd Standard deviation of d1, in the unit of d1; an empty cell counts as 0.
 * @param d2_sd Standard deviation of d2, in the unit of d2; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function contraction_sudden_u(
  d1: number,
  d2: number,
  d1_sd: number,
  d2_sd: number,
): (number | string)[][] {
  return uncertain("contractionSudden", [d1, d2], [d1_sd, d2_sd], [false, false]);
}

/**
 * Same as CONTRACTION_ROUNDED with uncertainty: compute a rounded contraction loss coefficient referred to velocity in d2. One row: value, std_dev, note.
 * @customfunction CONTRACTION_ROUNDED_U
 * @param d1 Upstream diameter, finite and positive, in the same length unit as d2 and rc.
 * @param d2 Downstream diameter, finite and positive, at most d1, in the same unit.
 * @param rc Inlet radius, finite and nonnegative, at most d2, in the same unit.
 * @param d1_sd Standard deviation of d1, in the unit of d1; an empty cell counts as 0.
 * @param d2_sd Standard deviation of d2, in the unit of d2; an empty cell counts as 0.
 * @param rc_sd Standard deviation of rc, in the unit of rc; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function contraction_rounded_u(
  d1: number,
  d2: number,
  rc: number,
  d1_sd: number,
  d2_sd: number,
  rc_sd: number,
): (number | string)[][] {
  return uncertain(
    "contractionRounded",
    [d1, d2, rc],
    [d1_sd, d2_sd, rc_sd],
    [false, false, false],
  );
}

/**
 * Same as CONTRACTION_CONICAL with uncertainty: compute a conical contraction loss coefficient referred to velocity in d2. One row: value, std_dev, note.
 * @customfunction CONTRACTION_CONICAL_U
 * @param d1 Upstream diameter, finite and positive, in the same length unit as d2.
 * @param d2 Downstream diameter, finite and positive, at most d1, in the same unit.
 * @param angle Full cone angle in degrees, finite and greater than 0 and at most 180.
 * @param fd Dimensionless Darcy friction factor, finite and nonnegative.
 * @param d1_sd Standard deviation of d1, in the unit of d1; an empty cell counts as 0.
 * @param d2_sd Standard deviation of d2, in the unit of d2; an empty cell counts as 0.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @param fd_sd Standard deviation of fd, in the unit of fd; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function contraction_conical_u(
  d1: number,
  d2: number,
  angle: number,
  fd: number,
  d1_sd: number,
  d2_sd: number,
  angle_sd: number,
  fd_sd: number,
): (number | string)[][] {
  return uncertain(
    "contractionConical",
    [d1, d2, angle, fd],
    [d1_sd, d2_sd, angle_sd, fd_sd],
    [false, false, false, false],
  );
}

/**
 * Same as CONTRACTION_BEVELED with uncertainty: compute a beveled contraction loss coefficient referred to velocity in d2. One row: value, std_dev, note.
 * @customfunction CONTRACTION_BEVELED_U
 * @param d1 Upstream diameter, finite and positive, in the same length unit as d2 and l.
 * @param d2 Downstream diameter, finite and positive, less than d1, in the same unit.
 * @param l Bevel length, finite and nonnegative, in the same unit as the diameters.
 * @param angle Full bevel angle in degrees, finite and greater than 0 and less than 180.
 * @param d1_sd Standard deviation of d1, in the unit of d1; an empty cell counts as 0.
 * @param d2_sd Standard deviation of d2, in the unit of d2; an empty cell counts as 0.
 * @param l_sd Standard deviation of l, in the unit of l; an empty cell counts as 0.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function contraction_beveled_u(
  d1: number,
  d2: number,
  l: number,
  angle: number,
  d1_sd: number,
  d2_sd: number,
  l_sd: number,
  angle_sd: number,
): (number | string)[][] {
  return uncertain(
    "contractionBeveled",
    [d1, d2, l, angle],
    [d1_sd, d2_sd, l_sd, angle_sd],
    [false, false, false, false],
  );
}

/**
 * Same as DIFFUSER_CONICAL with uncertainty: compute a conical diffuser loss coefficient referred to velocity in d1. One row: value, std_dev, note.
 * @customfunction DIFFUSER_CONICAL_U
 * @param d1 Upstream diameter, finite and positive, at most d2, in the same length unit.
 * @param d2 Downstream diameter, finite and positive, in the same length unit as d1.
 * @param angle Full cone angle in degrees, finite and greater than 0 and at most 180.
 * @param fd Dimensionless Darcy friction factor, finite and nonnegative.
 * @param d1_sd Standard deviation of d1, in the unit of d1; an empty cell counts as 0.
 * @param d2_sd Standard deviation of d2, in the unit of d2; an empty cell counts as 0.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @param fd_sd Standard deviation of fd, in the unit of fd; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function diffuser_conical_u(
  d1: number,
  d2: number,
  angle: number,
  fd: number,
  d1_sd: number,
  d2_sd: number,
  angle_sd: number,
  fd_sd: number,
): (number | string)[][] {
  return uncertain(
    "diffuserConical",
    [d1, d2, angle, fd],
    [d1_sd, d2_sd, angle_sd, fd_sd],
    [false, false, false, false],
  );
}

/**
 * Same as DIFFUSER_CURVED with uncertainty: compute a curved diffuser loss coefficient referred to velocity in d1. One row: value, std_dev, note.
 * @customfunction DIFFUSER_CURVED_U
 * @param d1 Upstream diameter, finite and positive, at most d2, in the same length unit.
 * @param d2 Downstream diameter, finite and positive, in the same length unit as d1 and l.
 * @param l Diffuser length, finite and nonnegative, in the same unit as the diameters.
 * @param d1_sd Standard deviation of d1, in the unit of d1; an empty cell counts as 0.
 * @param d2_sd Standard deviation of d2, in the unit of d2; an empty cell counts as 0.
 * @param l_sd Standard deviation of l, in the unit of l; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function diffuser_curved_u(
  d1: number,
  d2: number,
  l: number,
  d1_sd: number,
  d2_sd: number,
  l_sd: number,
): (number | string)[][] {
  return uncertain("diffuserCurved", [d1, d2, l], [d1_sd, d2_sd, l_sd], [false, false, false]);
}

/**
 * Same as DIFFUSER_PIPE_REDUCER with uncertainty: compute an expanding pipe reducer loss coefficient referred to velocity in d1. One row: value, std_dev, note.
 * @customfunction DIFFUSER_PIPE_REDUCER_U
 * @param d1 Upstream diameter, finite and positive, less than d2, in the same length unit.
 * @param d2 Downstream diameter, finite and positive, in the same length unit as d1 and l.
 * @param l Reducer length, finite and positive, in the same unit as the diameters.
 * @param fd1 Upstream dimensionless Darcy friction factor, finite and nonnegative.
 * @param fd2 Downstream dimensionless Darcy friction factor, finite and nonnegative.
 * @param d1_sd Standard deviation of d1, in the unit of d1; an empty cell counts as 0.
 * @param d2_sd Standard deviation of d2, in the unit of d2; an empty cell counts as 0.
 * @param l_sd Standard deviation of l, in the unit of l; an empty cell counts as 0.
 * @param fd1_sd Standard deviation of fd1, in the unit of fd1; an empty cell counts as 0.
 * @param fd2_sd Standard deviation of fd2, in the unit of fd2; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function diffuser_pipe_reducer_u(
  d1: number,
  d2: number,
  l: number,
  fd1: number,
  fd2: number,
  d1_sd: number,
  d2_sd: number,
  l_sd: number,
  fd1_sd: number,
  fd2_sd: number,
): (number | string)[][] {
  return uncertain(
    "diffuserPipeReducer",
    [d1, d2, l, fd1, fd2],
    [d1_sd, d2_sd, l_sd, fd1_sd, fd2_sd],
    [false, false, false, false, false],
  );
}

/**
 * Same as ENTRANCE_ROUNDED with uncertainty: compute a rounded entrance loss coefficient referred to the pipe velocity. One row: value, std_dev, note.
 * @customfunction ENTRANCE_ROUNDED_U
 * @param d Pipe diameter, finite and positive, in the same length unit as rc.
 * @param rc Inlet radius, finite and nonnegative, in the same length unit as d.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param rc_sd Standard deviation of rc, in the unit of rc; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function entrance_rounded_u(
  d: number,
  rc: number,
  d_sd: number,
  rc_sd: number,
): (number | string)[][] {
  return uncertain("entranceRounded", [d, rc], [d_sd, rc_sd], [false, false]);
}

/**
 * Same as ENTRANCE_ANGLED with uncertainty: compute an angled entrance loss coefficient referred to the pipe velocity. One row: value, std_dev, note.
 * @customfunction ENTRANCE_ANGLED_U
 * @param angle Entrance angle in degrees, finite and greater than 0 and at most 90.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function entrance_angled_u(angle: number, angle_sd: number): (number | string)[][] {
  return uncertain("entranceAngled", [angle], [angle_sd], [false]);
}

/**
 * Same as ENTRANCE_BEVELED with uncertainty: compute a beveled entrance loss coefficient referred to the pipe velocity. One row: value, std_dev, note.
 * @customfunction ENTRANCE_BEVELED_U
 * @param d Pipe diameter, finite and positive, in the same length unit as l.
 * @param l Bevel length, finite and nonnegative, in the same length unit as d.
 * @param angle Bevel angle in degrees, finite and between 0 and 90 inclusive.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param l_sd Standard deviation of l, in the unit of l; an empty cell counts as 0.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function entrance_beveled_u(
  d: number,
  l: number,
  angle: number,
  d_sd: number,
  l_sd: number,
  angle_sd: number,
): (number | string)[][] {
  return uncertain("entranceBeveled", [d, l, angle], [d_sd, l_sd, angle_sd], [false, false, false]);
}

/**
 * Same as ENTRANCE_BEVELED_ORIFICE with uncertainty: compute a beveled orifice entrance loss coefficient referred to the pipe velocity. One row: value, std_dev, note.
 * @customfunction ENTRANCE_BEVELED_ORIFICE_U
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o and l.
 * @param d_o Orifice diameter, finite and positive, at most d, in the same unit.
 * @param l Bevel length, finite and nonnegative, in the same unit as the diameters.
 * @param angle Bevel angle in degrees, finite and between 0 and 90 inclusive.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param l_sd Standard deviation of l, in the unit of l; an empty cell counts as 0.
 * @param angle_sd Standard deviation of angle, in the unit of angle; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function entrance_beveled_orifice_u(
  d: number,
  d_o: number,
  l: number,
  angle: number,
  d_sd: number,
  d_o_sd: number,
  l_sd: number,
  angle_sd: number,
): (number | string)[][] {
  return uncertain(
    "entranceBeveledOrifice",
    [d, d_o, l, angle],
    [d_sd, d_o_sd, l_sd, angle_sd],
    [false, false, false, false],
  );
}

/**
 * Same as ENTRANCE_DISTANCE with uncertainty: compute a projecting entrance loss coefficient referred to the pipe velocity. One row: value, std_dev, note.
 * @customfunction ENTRANCE_DISTANCE_U
 * @param d Pipe diameter, finite and positive, in the same length unit as t.
 * @param t Wall thickness or distance, finite and nonnegative, in the same length unit as d.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param t_sd Standard deviation of t, in the unit of t; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function entrance_distance_u(
  d: number,
  t: number,
  d_sd: number,
  t_sd: number,
): (number | string)[][] {
  return uncertain("entranceDistance", [d, t], [d_sd, t_sd], [false, false]);
}

/**
 * Same as EXPANSION_SUDDEN with uncertainty: compute a sudden expansion loss coefficient referred to velocity in d1. One row: value, std_dev, note.
 * @customfunction EXPANSION_SUDDEN_U
 * @param d1 Upstream diameter, finite and positive, at most d2, in the same length unit.
 * @param d2 Downstream diameter, finite and positive, in the same length unit as d1.
 * @param d1_sd Standard deviation of d1, in the unit of d1; an empty cell counts as 0.
 * @param d2_sd Standard deviation of d2, in the unit of d2; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function expansion_sudden_u(
  d1: number,
  d2: number,
  d1_sd: number,
  d2_sd: number,
): (number | string)[][] {
  return uncertain("expansionSudden", [d1, d2], [d1_sd, d2_sd], [false, false]);
}

/**
 * Same as ISA_1932_NOZZLE_COEFFICIENT with uncertainty: compute the ISA 1932 nozzle discharge coefficient. One row: value, std_dev, note.
 * @customfunction ISA_1932_NOZZLE_COEFFICIENT_U
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o.
 * @param d_o Throat diameter, finite and positive, less than d, in the same unit.
 * @param re_d Dimensionless pipe Reynolds number, finite and positive.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param re_d_sd Standard deviation of re_d, in the unit of re_d; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function isa_1932_nozzle_coefficient_u(
  d: number,
  d_o: number,
  re_d: number,
  d_sd: number,
  d_o_sd: number,
  re_d_sd: number,
): (number | string)[][] {
  return uncertain(
    "isa1932NozzleCoefficient",
    [d, d_o, re_d],
    [d_sd, d_o_sd, re_d_sd],
    [false, false, false],
  );
}

/**
 * Same as LONG_RADIUS_NOZZLE_COEFFICIENT with uncertainty: compute the long radius nozzle discharge coefficient. One row: value, std_dev, note.
 * @customfunction LONG_RADIUS_NOZZLE_COEFFICIENT_U
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o.
 * @param d_o Throat diameter, finite and positive, less than d, in the same unit.
 * @param re_d Dimensionless pipe Reynolds number, finite and positive.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param re_d_sd Standard deviation of re_d, in the unit of re_d; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function long_radius_nozzle_coefficient_u(
  d: number,
  d_o: number,
  re_d: number,
  d_sd: number,
  d_o_sd: number,
  re_d_sd: number,
): (number | string)[][] {
  return uncertain(
    "longRadiusNozzleCoefficient",
    [d, d_o, re_d],
    [d_sd, d_o_sd, re_d_sd],
    [false, false, false],
  );
}

/**
 * Same as VENTURI_NOZZLE_COEFFICIENT with uncertainty: compute the venturi nozzle discharge coefficient. One row: value, std_dev, note.
 * @customfunction VENTURI_NOZZLE_COEFFICIENT_U
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o.
 * @param d_o Throat diameter, finite and positive, less than d, in the same unit.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function venturi_nozzle_coefficient_u(
  d: number,
  d_o: number,
  d_sd: number,
  d_o_sd: number,
): (number | string)[][] {
  return uncertain("venturiNozzleCoefficient", [d, d_o], [d_sd, d_o_sd], [false, false]);
}

/**
 * Same as NOZZLE_EXPANSIBILITY with uncertainty: compute the nozzle gas expansibility factor. One row: value, std_dev, note.
 * @customfunction NOZZLE_EXPANSIBILITY_U
 * @param d Pipe diameter, finite and positive, in the same length unit as d_o.
 * @param d_o Throat diameter, finite and positive, less than d, in the same unit.
 * @param p1 Upstream absolute pressure, finite and positive, in the same pressure unit as p2.
 * @param p2 Downstream absolute pressure, finite and positive, at most p1, in the same unit.
 * @param kappa Dimensionless isentropic exponent, finite and greater than 1.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param p1_sd Standard deviation of p1, in the unit of p1; an empty cell counts as 0.
 * @param p2_sd Standard deviation of p2, in the unit of p2; an empty cell counts as 0.
 * @param kappa_sd Standard deviation of kappa, in the unit of kappa; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function nozzle_expansibility_u(
  d: number,
  d_o: number,
  p1: number,
  p2: number,
  kappa: number,
  d_sd: number,
  d_o_sd: number,
  p1_sd: number,
  p2_sd: number,
  kappa_sd: number,
): (number | string)[][] {
  return uncertain(
    "nozzleExpansibility",
    [d, d_o, p1, p2, kappa],
    [d_sd, d_o_sd, p1_sd, p2_sd, kappa_sd],
    [false, false, false, false, false],
  );
}

/**
 * Same as ORIFICE_COEFFICIENT with uncertainty: compute the sharp-edged orifice discharge coefficient. One row: value, std_dev, note.
 * @customfunction ORIFICE_COEFFICIENT_U
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @param re_d Dimensionless pipe Reynolds number, finite and positive.
 * @param taps Integer tap code: 0 Corner, 1 Flange, 2 DAndHalfD.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param re_d_sd Standard deviation of re_d, in the unit of re_d; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function orifice_coefficient_u(
  d: number,
  d_o: number,
  re_d: number,
  taps: number,
  d_sd: number,
  d_o_sd: number,
  re_d_sd: number,
): (number | string)[][] {
  return uncertain(
    "orificeCoefficient",
    [d, d_o, re_d, taps],
    [d_sd, d_o_sd, re_d_sd],
    [false, false, false, true],
  );
}

/**
 * Same as ORIFICE_EXPANSIBILITY with uncertainty: compute the orifice gas expansibility factor. One row: value, std_dev, note.
 * @customfunction ORIFICE_EXPANSIBILITY_U
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, at most d.
 * @param p1 Upstream absolute pressure in Pa, finite and positive.
 * @param p2 Downstream absolute pressure in Pa, finite and positive, at most p1.
 * @param kappa Dimensionless isentropic exponent, finite and positive.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param p1_sd Standard deviation of p1, in the unit of p1; an empty cell counts as 0.
 * @param p2_sd Standard deviation of p2, in the unit of p2; an empty cell counts as 0.
 * @param kappa_sd Standard deviation of kappa, in the unit of kappa; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function orifice_expansibility_u(
  d: number,
  d_o: number,
  p1: number,
  p2: number,
  kappa: number,
  d_sd: number,
  d_o_sd: number,
  p1_sd: number,
  p2_sd: number,
  kappa_sd: number,
): (number | string)[][] {
  return uncertain(
    "orificeExpansibility",
    [d, d_o, p1, p2, kappa],
    [d_sd, d_o_sd, p1_sd, p2_sd, kappa_sd],
    [false, false, false, false, false],
  );
}

/**
 * Same as ORIFICE_PRESSURE_LOSS with uncertainty: compute the permanent orifice pressure loss. One row: value, std_dev, note.
 * @customfunction ORIFICE_PRESSURE_LOSS_U
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, at most d.
 * @param c Dimensionless discharge coefficient, finite and positive.
 * @param dp Measured differential pressure in Pa, finite and nonnegative.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param c_sd Standard deviation of c, in the unit of c; an empty cell counts as 0.
 * @param dp_sd Standard deviation of dp, in the unit of dp; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function orifice_pressure_loss_u(
  d: number,
  d_o: number,
  c: number,
  dp: number,
  d_sd: number,
  d_o_sd: number,
  c_sd: number,
  dp_sd: number,
): (number | string)[][] {
  return uncertain(
    "orificePressureLoss",
    [d, d_o, c, dp],
    [d_sd, d_o_sd, c_sd, dp_sd],
    [false, false, false, false],
  );
}

/**
 * Same as ORIFICE_LOSS_COEFFICIENT with uncertainty: compute the permanent orifice loss coefficient on pipe velocity. One row: value, std_dev, note.
 * @customfunction ORIFICE_LOSS_COEFFICIENT_U
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, at most d.
 * @param c Dimensionless discharge coefficient, finite and positive.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param c_sd Standard deviation of c, in the unit of c; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function orifice_loss_coefficient_u(
  d: number,
  d_o: number,
  c: number,
  d_sd: number,
  d_o_sd: number,
  c_sd: number,
): (number | string)[][] {
  return uncertain(
    "orificeLossCoefficient",
    [d, d_o, c],
    [d_sd, d_o_sd, c_sd],
    [false, false, false],
  );
}

/**
 * Same as ORIFICE_QUARTER_CIRCLE_COEFFICIENT with uncertainty: compute the quarter-circle orifice discharge coefficient. One row: value, std_dev, note.
 * @customfunction ORIFICE_QUARTER_CIRCLE_COEFFICIENT_U
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function orifice_quarter_circle_coefficient_u(
  d: number,
  d_o: number,
  d_sd: number,
  d_o_sd: number,
): (number | string)[][] {
  return uncertain("orificeQuarterCircleCoefficient", [d, d_o], [d_sd, d_o_sd], [false, false]);
}

/**
 * Same as ORIFICE_COEFFICIENT_FROM_LOSS with uncertainty: recover the orifice discharge coefficient from permanent loss. One row: value, std_dev, note.
 * @customfunction ORIFICE_COEFFICIENT_FROM_LOSS_U
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @param k Dimensionless loss coefficient on pipe velocity, finite and positive.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param k_sd Standard deviation of k, in the unit of k; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function orifice_coefficient_from_loss_u(
  d: number,
  d_o: number,
  k: number,
  d_sd: number,
  d_o_sd: number,
  k_sd: number,
): (number | string)[][] {
  return uncertain(
    "orificeCoefficientFromLoss",
    [d, d_o, k],
    [d_sd, d_o_sd, k_sd],
    [false, false, false],
  );
}

/**
 * Same as MASS_FLOW with uncertainty: compute mass flow from measured differential pressure. One row: value, std_dev, note.
 * @customfunction MASS_FLOW_U
 * @param meter Integer meter code: 0 OrificeCorner, 1 OrificeFlange, 2 OrificeDAndHalfD; 3 Isa1932Nozzle, 4 LongRadiusNozzle, 5 VenturiNozzle.
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @param dp Measured differential pressure in Pa, finite and positive.
 * @param rho Upstream density in kg/m^3, finite and positive.
 * @param mu Dynamic viscosity in Pa s, finite and positive.
 * @param epsilon Dimensionless expansibility, finite, greater than 0 and at most 1; 1 for liquids.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param dp_sd Standard deviation of dp, in the unit of dp; an empty cell counts as 0.
 * @param rho_sd Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @param mu_sd Standard deviation of mu, in the unit of mu; an empty cell counts as 0.
 * @param epsilon_sd Standard deviation of epsilon, in the unit of epsilon; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function mass_flow_u(
  meter: number,
  d: number,
  d_o: number,
  dp: number,
  rho: number,
  mu: number,
  epsilon: number,
  d_sd: number,
  d_o_sd: number,
  dp_sd: number,
  rho_sd: number,
  mu_sd: number,
  epsilon_sd: number,
): (number | string)[][] {
  return uncertain(
    "massFlow",
    [meter, d, d_o, dp, rho, mu, epsilon],
    [d_sd, d_o_sd, dp_sd, rho_sd, mu_sd, epsilon_sd],
    [true, false, false, false, false, false, false],
  );
}

/**
 * Same as DIFFERENTIAL_PRESSURE with uncertainty: compute differential pressure from mass flow. One row: value, std_dev, note.
 * @customfunction DIFFERENTIAL_PRESSURE_U
 * @param meter Integer meter code: 0 OrificeCorner, 1 OrificeFlange, 2 OrificeDAndHalfD; 3 Isa1932Nozzle, 4 LongRadiusNozzle, 5 VenturiNozzle.
 * @param d Pipe diameter in m, finite and positive.
 * @param d_o Bore diameter in m, finite and positive, less than d.
 * @param qm Mass flow in kg/s, finite and positive.
 * @param rho Upstream density in kg/m^3, finite and positive.
 * @param mu Dynamic viscosity in Pa s, finite and positive.
 * @param epsilon Dimensionless expansibility, finite, greater than 0 and at most 1; 1 for liquids.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @param d_o_sd Standard deviation of d_o, in the unit of d_o; an empty cell counts as 0.
 * @param qm_sd Standard deviation of qm, in the unit of qm; an empty cell counts as 0.
 * @param rho_sd Standard deviation of rho, in the unit of rho; an empty cell counts as 0.
 * @param mu_sd Standard deviation of mu, in the unit of mu; an empty cell counts as 0.
 * @param epsilon_sd Standard deviation of epsilon, in the unit of epsilon; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function differential_pressure_u(
  meter: number,
  d: number,
  d_o: number,
  qm: number,
  rho: number,
  mu: number,
  epsilon: number,
  d_sd: number,
  d_o_sd: number,
  qm_sd: number,
  rho_sd: number,
  mu_sd: number,
  epsilon_sd: number,
): (number | string)[][] {
  return uncertain(
    "differentialPressure",
    [meter, d, d_o, qm, rho, mu, epsilon],
    [d_sd, d_o_sd, qm_sd, rho_sd, mu_sd, epsilon_sd],
    [true, false, false, false, false, false, false],
  );
}

/**
 * Same as CV_TO_KV with uncertainty: convert a US valve flow coefficient to metric. One row: value, std_dev, note.
 * @customfunction CV_TO_KV_U
 * @param cv US flow coefficient in US gal/min at 1 psi, finite and positive.
 * @param cv_sd Standard deviation of cv, in the unit of cv; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function cv_to_kv_u(cv: number, cv_sd: number): (number | string)[][] {
  return uncertain("cvToKv", [cv], [cv_sd], [false]);
}

/**
 * Same as KV_TO_CV with uncertainty: convert a metric valve flow coefficient to US units. One row: value, std_dev, note.
 * @customfunction KV_TO_CV_U
 * @param kv Metric flow coefficient in m^3/h at 1 bar, finite and positive.
 * @param kv_sd Standard deviation of kv, in the unit of kv; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function kv_to_cv_u(kv: number, kv_sd: number): (number | string)[][] {
  return uncertain("kvToCv", [kv], [kv_sd], [false]);
}

/**
 * Same as K_TO_KV with uncertainty: convert a pipe loss coefficient to a metric flow coefficient. One row: value, std_dev, note.
 * @customfunction K_TO_KV_U
 * @param k Dimensionless loss coefficient on pipe velocity, finite and positive.
 * @param d Pipe diameter in m, finite and positive.
 * @param k_sd Standard deviation of k, in the unit of k; an empty cell counts as 0.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function k_to_kv_u(k: number, d: number, k_sd: number, d_sd: number): (number | string)[][] {
  return uncertain("kToKv", [k, d], [k_sd, d_sd], [false, false]);
}

/**
 * Same as KV_TO_K with uncertainty: convert a metric flow coefficient to a pipe loss coefficient. One row: value, std_dev, note.
 * @customfunction KV_TO_K_U
 * @param kv Metric flow coefficient in m^3/h at 1 bar, finite and positive.
 * @param d Pipe diameter in m, finite and positive.
 * @param kv_sd Standard deviation of kv, in the unit of kv; an empty cell counts as 0.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function kv_to_k_u(
  kv: number,
  d: number,
  kv_sd: number,
  d_sd: number,
): (number | string)[][] {
  return uncertain("kvToK", [kv, d], [kv_sd, d_sd], [false, false]);
}

/**
 * Same as K_TO_CV with uncertainty: convert a pipe loss coefficient to a US flow coefficient. One row: value, std_dev, note.
 * @customfunction K_TO_CV_U
 * @param k Dimensionless loss coefficient on pipe velocity, finite and positive.
 * @param d Pipe diameter in m, finite and positive.
 * @param k_sd Standard deviation of k, in the unit of k; an empty cell counts as 0.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function k_to_cv_u(k: number, d: number, k_sd: number, d_sd: number): (number | string)[][] {
  return uncertain("kToCv", [k, d], [k_sd, d_sd], [false, false]);
}

/**
 * Same as CV_TO_K with uncertainty: convert a US flow coefficient to a pipe loss coefficient. One row: value, std_dev, note.
 * @customfunction CV_TO_K_U
 * @param cv US flow coefficient in US gal/min at 1 psi, finite and positive.
 * @param d Pipe diameter in m, finite and positive.
 * @param cv_sd Standard deviation of cv, in the unit of cv; an empty cell counts as 0.
 * @param d_sd Standard deviation of d, in the unit of d; an empty cell counts as 0.
 * @returns A row of value, std_dev and note; the note is empty or a near_limit warning.
 */
export function cv_to_k_u(
  cv: number,
  d: number,
  cv_sd: number,
  d_sd: number,
): (number | string)[][] {
  return uncertain("cvToK", [cv, d], [cv_sd, d_sd], [false, false]);
}
