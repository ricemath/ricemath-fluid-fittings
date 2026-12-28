// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidFittings

extension FluidFittings {
    /// Valve: Kv from Cv; m^3/h.
    public static func cvToKv(cv: Double) throws -> Double {
        try call { rm_fluidfittings_cv_to_kv(cv, $0, $1) }
    }

    /// Valve: Kv from Cv; m^3/h. In single precision.
    public static func cvToKv(cv: Float) throws -> Float {
        try call { rm_fluidfittings_cv_to_kv_f32(cv, $0, $1) }
    }

    /// Valve: Cv from Kv; US gal/min.
    public static func kvToCv(kv: Double) throws -> Double {
        try call { rm_fluidfittings_kv_to_cv(kv, $0, $1) }
    }

    /// Valve: Cv from Kv; US gal/min. In single precision.
    public static func kvToCv(kv: Float) throws -> Float {
        try call { rm_fluidfittings_kv_to_cv_f32(kv, $0, $1) }
    }

    /// Valve: Kv from K and the pipe diameter; m^3/h.
    public static func kToKv(k: Double, d: Double) throws -> Double {
        try call { rm_fluidfittings_k_to_kv(k, d, $0, $1) }
    }

    /// Valve: Kv from K and the pipe diameter; m^3/h. In single precision.
    public static func kToKv(k: Float, d: Float) throws -> Float {
        try call { rm_fluidfittings_k_to_kv_f32(k, d, $0, $1) }
    }

    /// Valve: K from Kv and the pipe diameter; dimensionless K.
    public static func kvToK(kv: Double, d: Double) throws -> Double {
        try call { rm_fluidfittings_kv_to_k(kv, d, $0, $1) }
    }

    /// Valve: K from Kv and the pipe diameter; dimensionless K. In single precision.
    public static func kvToK(kv: Float, d: Float) throws -> Float {
        try call { rm_fluidfittings_kv_to_k_f32(kv, d, $0, $1) }
    }

    /// Valve: Cv from K and the pipe diameter; US gal/min.
    public static func kToCv(k: Double, d: Double) throws -> Double {
        try call { rm_fluidfittings_k_to_cv(k, d, $0, $1) }
    }

    /// Valve: Cv from K and the pipe diameter; US gal/min. In single precision.
    public static func kToCv(k: Float, d: Float) throws -> Float {
        try call { rm_fluidfittings_k_to_cv_f32(k, d, $0, $1) }
    }

    /// Valve: K from Cv and the pipe diameter; dimensionless K.
    public static func cvToK(cv: Double, d: Double) throws -> Double {
        try call { rm_fluidfittings_cv_to_k(cv, d, $0, $1) }
    }

    /// Valve: K from Cv and the pipe diameter; dimensionless K. In single precision.
    public static func cvToK(cv: Float, d: Float) throws -> Float {
        try call { rm_fluidfittings_cv_to_k_f32(cv, d, $0, $1) }
    }

    /// Basis: K on a new diameter basis; dimensionless K.
    public static func changeKBasis(k1: Double, d1: Double, d2: Double) throws -> Double {
        try call { rm_fluidfittings_change_k_basis(k1, d1, d2, $0, $1) }
    }

    /// Basis: K on a new diameter basis; dimensionless K. In single precision.
    public static func changeKBasis(k1: Float, d1: Float, d2: Float) throws -> Float {
        try call { rm_fluidfittings_change_k_basis_f32(k1, d1, d2, $0, $1) }
    }

    /// Basis: Pressure drop from K, density and velocity; Pa.
    public static func pressureDrop(k: Double, rho: Double, v: Double) throws -> Double {
        try call { rm_fluidfittings_pressure_drop(k, rho, v, $0, $1) }
    }

    /// Basis: Pressure drop from K, density and velocity; Pa. In single precision.
    public static func pressureDrop(k: Float, rho: Float, v: Float) throws -> Float {
        try call { rm_fluidfittings_pressure_drop_f32(k, rho, v, $0, $1) }
    }

    /// Basis: K from pressure drop, density and velocity; dimensionless K.
    public static func kFromPressureDrop(dp: Double, rho: Double, v: Double) throws -> Double {
        try call { rm_fluidfittings_k_from_pressure_drop(dp, rho, v, $0, $1) }
    }

    /// Basis: K from pressure drop, density and velocity; dimensionless K. In single precision.
    public static func kFromPressureDrop(dp: Float, rho: Float, v: Float) throws -> Float {
        try call { rm_fluidfittings_k_from_pressure_drop_f32(dp, rho, v, $0, $1) }
    }

    /// Expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K.
    public static func expansionSudden(d1: Double, d2: Double) throws -> Double {
        try call { rm_fluidfittings_expansion_sudden(d1, d2, $0, $1) }
    }

    /// Expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K. In single precision.
    public static func expansionSudden(d1: Float, d2: Float) throws -> Float {
        try call { rm_fluidfittings_expansion_sudden_f32(d1, d2, $0, $1) }
    }

    /// Entrance: K of a sharp entrance; dimensionless K.
    public static func entranceSharp() throws -> Double {
        try call { rm_fluidfittings_entrance_sharp($0, $1) }
    }

    /// Entrance: K of a sharp entrance; dimensionless K. In single precision.
    public static func entranceSharpF32() throws -> Float {
        try call { rm_fluidfittings_entrance_sharp_f32($0, $1) }
    }

    /// Entrance: K of a normal exit; dimensionless K.
    public static func exitNormal() throws -> Double {
        try call { rm_fluidfittings_exit_normal($0, $1) }
    }

    /// Entrance: K of a normal exit; dimensionless K. In single precision.
    public static func exitNormalF32() throws -> Float {
        try call { rm_fluidfittings_exit_normal_f32($0, $1) }
    }

    /// Entrance: K of a rounded entrance; dimensionless K.
    public static func entranceRounded(d: Double, rc: Double) throws -> Double {
        try call { rm_fluidfittings_entrance_rounded(d, rc, $0, $1) }
    }

    /// Entrance: K of a rounded entrance; dimensionless K. In single precision.
    public static func entranceRounded(d: Float, rc: Float) throws -> Float {
        try call { rm_fluidfittings_entrance_rounded_f32(d, rc, $0, $1) }
    }

    /// Entrance: K of an angled entrance; dimensionless K. The angle is in degrees.
    public static func entranceAngled(angle: Double) throws -> Double {
        try call { rm_fluidfittings_entrance_angled(angle, $0, $1) }
    }

    /// Entrance: K of an angled entrance; dimensionless K. The angle is in degrees. In single precision.
    public static func entranceAngled(angle: Float) throws -> Float {
        try call { rm_fluidfittings_entrance_angled_f32(angle, $0, $1) }
    }

    /// Entrance: K of a beveled entrance; dimensionless K. The angle is in degrees.
    public static func entranceBeveled(d: Double, l: Double, angle: Double) throws -> Double {
        try call { rm_fluidfittings_entrance_beveled(d, l, angle, $0, $1) }
    }

    /// Entrance: K of a beveled entrance; dimensionless K. The angle is in degrees. In single precision.
    public static func entranceBeveled(d: Float, l: Float, angle: Float) throws -> Float {
        try call { rm_fluidfittings_entrance_beveled_f32(d, l, angle, $0, $1) }
    }

    /// Entrance: K of an entrance with a protruding pipe; dimensionless K.
    public static func entranceDistance(d: Double, t: Double) throws -> Double {
        try call { rm_fluidfittings_entrance_distance(d, t, $0, $1) }
    }

    /// Entrance: K of an entrance with a protruding pipe; dimensionless K. In single precision.
    public static func entranceDistance(d: Float, t: Float) throws -> Float {
        try call { rm_fluidfittings_entrance_distance_f32(d, t, $0, $1) }
    }

    /// Contraction: K of a sudden contraction; dimensionless K.
    public static func contractionSudden(d1: Double, d2: Double) throws -> Double {
        try call { rm_fluidfittings_contraction_sudden(d1, d2, $0, $1) }
    }

    /// Contraction: K of a sudden contraction; dimensionless K. In single precision.
    public static func contractionSudden(d1: Float, d2: Float) throws -> Float {
        try call { rm_fluidfittings_contraction_sudden_f32(d1, d2, $0, $1) }
    }

    /// Contraction: K of a rounded contraction; dimensionless K.
    public static func contractionRounded(d1: Double, d2: Double, rc: Double) throws -> Double {
        try call { rm_fluidfittings_contraction_rounded(d1, d2, rc, $0, $1) }
    }

    /// Contraction: K of a rounded contraction; dimensionless K. In single precision.
    public static func contractionRounded(d1: Float, d2: Float, rc: Float) throws -> Float {
        try call { rm_fluidfittings_contraction_rounded_f32(d1, d2, rc, $0, $1) }
    }

    /// Contraction: K of a conical contraction; dimensionless K. The angle is in degrees.
    public static func contractionConical(d1: Double, d2: Double, angle: Double, fd: Double) throws -> Double {
        try call { rm_fluidfittings_contraction_conical(d1, d2, angle, fd, $0, $1) }
    }

    /// Contraction: K of a conical contraction; dimensionless K. The angle is in degrees. In single precision.
    public static func contractionConical(d1: Float, d2: Float, angle: Float, fd: Float) throws -> Float {
        try call { rm_fluidfittings_contraction_conical_f32(d1, d2, angle, fd, $0, $1) }
    }

    /// Diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees.
    public static func diffuserConical(d1: Double, d2: Double, angle: Double, fd: Double) throws -> Double {
        try call { rm_fluidfittings_diffuser_conical(d1, d2, angle, fd, $0, $1) }
    }

    /// Diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees. In single precision.
    public static func diffuserConical(d1: Float, d2: Float, angle: Float, fd: Float) throws -> Float {
        try call { rm_fluidfittings_diffuser_conical_f32(d1, d2, angle, fd, $0, $1) }
    }

    /// Bend: K of a rounded bend; dimensionless K. The angle is in degrees.
    public static func bendRounded(d: Double, rc: Double, angle: Double, fd: Double) throws -> Double {
        try call { rm_fluidfittings_bend_rounded(d, rc, angle, fd, $0, $1) }
    }

    /// Bend: K of a rounded bend; dimensionless K. The angle is in degrees. In single precision.
    public static func bendRounded(d: Float, rc: Float, angle: Float, fd: Float) throws -> Float {
        try call { rm_fluidfittings_bend_rounded_f32(d, rc, angle, fd, $0, $1) }
    }

    /// Bend: K of a miter bend; dimensionless K. The angle is in degrees.
    public static func bendMiter(angle: Double) throws -> Double {
        try call { rm_fluidfittings_bend_miter(angle, $0, $1) }
    }

    /// Bend: K of a miter bend; dimensionless K. The angle is in degrees. In single precision.
    public static func bendMiter(angle: Float) throws -> Float {
        try call { rm_fluidfittings_bend_miter_f32(angle, $0, $1) }
    }

    /// Orifice: Expansibility of an orifice plate; dimensionless epsilon.
    public static func orificeExpansibility(d: Double, dO: Double, p1: Double, p2: Double, kappa: Double) throws -> Double {
        try call { rm_fluidfittings_orifice_expansibility(d, dO, p1, p2, kappa, $0, $1) }
    }

    /// Orifice: Expansibility of an orifice plate; dimensionless epsilon. In single precision.
    public static func orificeExpansibility(d: Float, dO: Float, p1: Float, p2: Float, kappa: Float) throws -> Float {
        try call { rm_fluidfittings_orifice_expansibility_f32(d, dO, p1, p2, kappa, $0, $1) }
    }

    /// Orifice: Permanent pressure loss of an orifice plate; Pa.
    public static func orificePressureLoss(d: Double, dO: Double, c: Double, dp: Double) throws -> Double {
        try call { rm_fluidfittings_orifice_pressure_loss(d, dO, c, dp, $0, $1) }
    }

    /// Orifice: Permanent pressure loss of an orifice plate; Pa. In single precision.
    public static func orificePressureLoss(d: Float, dO: Float, c: Float, dp: Float) throws -> Float {
        try call { rm_fluidfittings_orifice_pressure_loss_f32(d, dO, c, dp, $0, $1) }
    }

    /// Orifice: Loss coefficient of an orifice plate; dimensionless K.
    public static func orificeLossCoefficient(d: Double, dO: Double, c: Double) throws -> Double {
        try call { rm_fluidfittings_orifice_loss_coefficient(d, dO, c, $0, $1) }
    }

    /// Orifice: Loss coefficient of an orifice plate; dimensionless K. In single precision.
    public static func orificeLossCoefficient(d: Float, dO: Float, c: Float) throws -> Float {
        try call { rm_fluidfittings_orifice_loss_coefficient_f32(d, dO, c, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C.
    public static func isa1932NozzleCoefficient(d: Double, dO: Double, reD: Double) throws -> Double {
        try call { rm_fluidfittings_isa_1932_nozzle_coefficient(d, dO, reD, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C. In single precision.
    public static func isa1932NozzleCoefficient(d: Float, dO: Float, reD: Float) throws -> Float {
        try call { rm_fluidfittings_isa_1932_nozzle_coefficient_f32(d, dO, reD, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of a long radius nozzle; dimensionless C.
    public static func longRadiusNozzleCoefficient(d: Double, dO: Double, reD: Double) throws -> Double {
        try call { rm_fluidfittings_long_radius_nozzle_coefficient(d, dO, reD, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of a long radius nozzle; dimensionless C. In single precision.
    public static func longRadiusNozzleCoefficient(d: Float, dO: Float, reD: Float) throws -> Float {
        try call { rm_fluidfittings_long_radius_nozzle_coefficient_f32(d, dO, reD, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of a venturi nozzle; dimensionless C.
    public static func venturiNozzleCoefficient(d: Double, dO: Double) throws -> Double {
        try call { rm_fluidfittings_venturi_nozzle_coefficient(d, dO, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of a venturi nozzle; dimensionless C. In single precision.
    public static func venturiNozzleCoefficient(d: Float, dO: Float) throws -> Float {
        try call { rm_fluidfittings_venturi_nozzle_coefficient_f32(d, dO, $0, $1) }
    }

    /// Nozzle: Expansibility of a nozzle; dimensionless epsilon.
    public static func nozzleExpansibility(d: Double, dO: Double, p1: Double, p2: Double, kappa: Double) throws -> Double {
        try call { rm_fluidfittings_nozzle_expansibility(d, dO, p1, p2, kappa, $0, $1) }
    }

    /// Nozzle: Expansibility of a nozzle; dimensionless epsilon. In single precision.
    public static func nozzleExpansibility(d: Float, dO: Float, p1: Float, p2: Float, kappa: Float) throws -> Float {
        try call { rm_fluidfittings_nozzle_expansibility_f32(d, dO, p1, p2, kappa, $0, $1) }
    }

    /// Orifice: Discharge coefficient of an orifice plate; dimensionless C. `taps` is 0 (corner), 1 (flange) or 2 (D and D/2).
    public static func orificeCoefficient(d: Double, dO: Double, reD: Double, taps: Taps) throws -> Double {
        try call { rm_fluidfittings_orifice_coefficient(d, dO, reD, taps.rawValue, $0, $1) }
    }

    /// Orifice: Discharge coefficient of an orifice plate; dimensionless C. `taps` is 0 (corner), 1 (flange) or 2 (D and D/2). In single precision.
    public static func orificeCoefficient(d: Float, dO: Float, reD: Float, taps: Taps) throws -> Float {
        try call { rm_fluidfittings_orifice_coefficient_f32(d, dO, reD, taps.rawValue, $0, $1) }
    }

    public static func massFlow(meter: Meter, d: Double, dO: Double, dp: Double, rho: Double, mu: Double, epsilon: Double) throws -> Double {
        try call { rm_fluidfittings_mass_flow(meter.rawValue, d, dO, dp, rho, mu, epsilon, $0, $1) }
    }

    ///  In single precision.
    public static func massFlow(meter: Meter, d: Float, dO: Float, dp: Float, rho: Float, mu: Float, epsilon: Float) throws -> Float {
        try call { rm_fluidfittings_mass_flow_f32(meter.rawValue, d, dO, dp, rho, mu, epsilon, $0, $1) }
    }

    public static func differentialPressure(meter: Meter, d: Double, dO: Double, qm: Double, rho: Double, mu: Double, epsilon: Double) throws -> Double {
        try call { rm_fluidfittings_differential_pressure(meter.rawValue, d, dO, qm, rho, mu, epsilon, $0, $1) }
    }

    ///  In single precision.
    public static func differentialPressure(meter: Meter, d: Float, dO: Float, qm: Float, rho: Float, mu: Float, epsilon: Float) throws -> Float {
        try call { rm_fluidfittings_differential_pressure_f32(meter.rawValue, d, dO, qm, rho, mu, epsilon, $0, $1) }
    }

    /// Contraction: K of contraction beveled; dimensionless K.
    public static func contractionBeveled(d1: Double, d2: Double, l: Double, angle: Double) throws -> Double {
        try call { rm_fluidfittings_contraction_beveled(d1, d2, l, angle, $0, $1) }
    }

    /// Contraction: K of contraction beveled; dimensionless K. In single precision.
    public static func contractionBeveled(d1: Float, d2: Float, l: Float, angle: Float) throws -> Float {
        try call { rm_fluidfittings_contraction_beveled_f32(d1, d2, l, angle, $0, $1) }
    }

    /// Diffuser: K of diffuser curved; dimensionless K.
    public static func diffuserCurved(d1: Double, d2: Double, l: Double) throws -> Double {
        try call { rm_fluidfittings_diffuser_curved(d1, d2, l, $0, $1) }
    }

    /// Diffuser: K of diffuser curved; dimensionless K. In single precision.
    public static func diffuserCurved(d1: Float, d2: Float, l: Float) throws -> Float {
        try call { rm_fluidfittings_diffuser_curved_f32(d1, d2, l, $0, $1) }
    }

    /// Diffuser: K of diffuser pipe reducer; dimensionless K.
    public static func diffuserPipeReducer(d1: Double, d2: Double, l: Double, fd1: Double, fd2: Double) throws -> Double {
        try call { rm_fluidfittings_diffuser_pipe_reducer(d1, d2, l, fd1, fd2, $0, $1) }
    }

    /// Diffuser: K of diffuser pipe reducer; dimensionless K. In single precision.
    public static func diffuserPipeReducer(d1: Float, d2: Float, l: Float, fd1: Float, fd2: Float) throws -> Float {
        try call { rm_fluidfittings_diffuser_pipe_reducer_f32(d1, d2, l, fd1, fd2, $0, $1) }
    }

    /// Entrance: K of entrance beveled orifice; dimensionless K.
    public static func entranceBeveledOrifice(d: Double, dO: Double, l: Double, angle: Double) throws -> Double {
        try call { rm_fluidfittings_entrance_beveled_orifice(d, dO, l, angle, $0, $1) }
    }

    /// Entrance: K of entrance beveled orifice; dimensionless K. In single precision.
    public static func entranceBeveledOrifice(d: Float, dO: Float, l: Float, angle: Float) throws -> Float {
        try call { rm_fluidfittings_entrance_beveled_orifice_f32(d, dO, l, angle, $0, $1) }
    }

    /// Orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C.
    public static func orificeQuarterCircleCoefficient(d: Double, dO: Double) throws -> Double {
        try call { rm_fluidfittings_orifice_quarter_circle_coefficient(d, dO, $0, $1) }
    }

    /// Orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C. In single precision.
    public static func orificeQuarterCircleCoefficient(d: Float, dO: Float) throws -> Float {
        try call { rm_fluidfittings_orifice_quarter_circle_coefficient_f32(d, dO, $0, $1) }
    }

    /// Orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C.
    public static func orificeCoefficientFromLoss(d: Double, dO: Double, k: Double) throws -> Double {
        try call { rm_fluidfittings_orifice_coefficient_from_loss(d, dO, k, $0, $1) }
    }

    /// Orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. In single precision.
    public static func orificeCoefficientFromLoss(d: Float, dO: Float, k: Float) throws -> Float {
        try call { rm_fluidfittings_orifice_coefficient_from_loss_f32(d, dO, k, $0, $1) }
    }
}
