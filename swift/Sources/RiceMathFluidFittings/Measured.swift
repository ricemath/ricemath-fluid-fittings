// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidFittings

extension FluidFittings {
    /// Valve: Kv from Cv; m^3/h.
    public static func cvToKv(cv: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_cv_to_kv_u(cv.c, $0, $1) }
    }

    /// Valve: Kv from Cv; m^3/h.
    public static func cvToKv(cv: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_cv_to_kv_f32_u(cv.c, $0, $1) }
    }

    /// Valve: Cv from Kv; US gal/min.
    public static func kvToCv(kv: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_kv_to_cv_u(kv.c, $0, $1) }
    }

    /// Valve: Cv from Kv; US gal/min.
    public static func kvToCv(kv: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_kv_to_cv_f32_u(kv.c, $0, $1) }
    }

    /// Valve: Kv from K and the pipe diameter; m^3/h.
    public static func kToKv(k: Measured, d: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_k_to_kv_u(k.c, d.c, $0, $1) }
    }

    /// Valve: Kv from K and the pipe diameter; m^3/h.
    public static func kToKv(k: MeasuredF32, d: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_k_to_kv_f32_u(k.c, d.c, $0, $1) }
    }

    /// Valve: K from Kv and the pipe diameter; dimensionless K.
    public static func kvToK(kv: Measured, d: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_kv_to_k_u(kv.c, d.c, $0, $1) }
    }

    /// Valve: K from Kv and the pipe diameter; dimensionless K.
    public static func kvToK(kv: MeasuredF32, d: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_kv_to_k_f32_u(kv.c, d.c, $0, $1) }
    }

    /// Valve: Cv from K and the pipe diameter; US gal/min.
    public static func kToCv(k: Measured, d: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_k_to_cv_u(k.c, d.c, $0, $1) }
    }

    /// Valve: Cv from K and the pipe diameter; US gal/min.
    public static func kToCv(k: MeasuredF32, d: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_k_to_cv_f32_u(k.c, d.c, $0, $1) }
    }

    /// Valve: K from Cv and the pipe diameter; dimensionless K.
    public static func cvToK(cv: Measured, d: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_cv_to_k_u(cv.c, d.c, $0, $1) }
    }

    /// Valve: K from Cv and the pipe diameter; dimensionless K.
    public static func cvToK(cv: MeasuredF32, d: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_cv_to_k_f32_u(cv.c, d.c, $0, $1) }
    }

    /// Basis: K on a new diameter basis; dimensionless K.
    public static func changeKBasis(k1: Measured, d1: Measured, d2: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_change_k_basis_u(k1.c, d1.c, d2.c, $0, $1) }
    }

    /// Basis: K on a new diameter basis; dimensionless K.
    public static func changeKBasis(k1: MeasuredF32, d1: MeasuredF32, d2: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_change_k_basis_f32_u(k1.c, d1.c, d2.c, $0, $1) }
    }

    /// Basis: Pressure drop from K, density and velocity; Pa.
    public static func pressureDrop(k: Measured, rho: Measured, v: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_pressure_drop_u(k.c, rho.c, v.c, $0, $1) }
    }

    /// Basis: Pressure drop from K, density and velocity; Pa.
    public static func pressureDrop(k: MeasuredF32, rho: MeasuredF32, v: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_pressure_drop_f32_u(k.c, rho.c, v.c, $0, $1) }
    }

    /// Basis: K from pressure drop, density and velocity; dimensionless K.
    public static func kFromPressureDrop(dp: Measured, rho: Measured, v: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_k_from_pressure_drop_u(dp.c, rho.c, v.c, $0, $1) }
    }

    /// Basis: K from pressure drop, density and velocity; dimensionless K.
    public static func kFromPressureDrop(dp: MeasuredF32, rho: MeasuredF32, v: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_k_from_pressure_drop_f32_u(dp.c, rho.c, v.c, $0, $1) }
    }

    /// Expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K.
    public static func expansionSudden(d1: Measured, d2: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_expansion_sudden_u(d1.c, d2.c, $0, $1) }
    }

    /// Expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K.
    public static func expansionSudden(d1: MeasuredF32, d2: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_expansion_sudden_f32_u(d1.c, d2.c, $0, $1) }
    }

    /// Entrance: K of a rounded entrance; dimensionless K.
    public static func entranceRounded(d: Measured, rc: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_entrance_rounded_u(d.c, rc.c, $0, $1) }
    }

    /// Entrance: K of a rounded entrance; dimensionless K.
    public static func entranceRounded(d: MeasuredF32, rc: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_entrance_rounded_f32_u(d.c, rc.c, $0, $1) }
    }

    /// Entrance: K of an angled entrance; dimensionless K. The angle is in degrees.
    public static func entranceAngled(angle: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_entrance_angled_u(angle.c, $0, $1) }
    }

    /// Entrance: K of an angled entrance; dimensionless K. The angle is in degrees.
    public static func entranceAngled(angle: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_entrance_angled_f32_u(angle.c, $0, $1) }
    }

    /// Entrance: K of a beveled entrance; dimensionless K. The angle is in degrees.
    public static func entranceBeveled(d: Measured, l: Measured, angle: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_entrance_beveled_u(d.c, l.c, angle.c, $0, $1) }
    }

    /// Entrance: K of a beveled entrance; dimensionless K. The angle is in degrees.
    public static func entranceBeveled(d: MeasuredF32, l: MeasuredF32, angle: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_entrance_beveled_f32_u(d.c, l.c, angle.c, $0, $1) }
    }

    /// Entrance: K of an entrance with a protruding pipe; dimensionless K.
    public static func entranceDistance(d: Measured, t: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_entrance_distance_u(d.c, t.c, $0, $1) }
    }

    /// Entrance: K of an entrance with a protruding pipe; dimensionless K.
    public static func entranceDistance(d: MeasuredF32, t: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_entrance_distance_f32_u(d.c, t.c, $0, $1) }
    }

    /// Contraction: K of a sudden contraction; dimensionless K.
    public static func contractionSudden(d1: Measured, d2: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_contraction_sudden_u(d1.c, d2.c, $0, $1) }
    }

    /// Contraction: K of a sudden contraction; dimensionless K.
    public static func contractionSudden(d1: MeasuredF32, d2: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_contraction_sudden_f32_u(d1.c, d2.c, $0, $1) }
    }

    /// Contraction: K of a rounded contraction; dimensionless K.
    public static func contractionRounded(d1: Measured, d2: Measured, rc: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_contraction_rounded_u(d1.c, d2.c, rc.c, $0, $1) }
    }

    /// Contraction: K of a rounded contraction; dimensionless K.
    public static func contractionRounded(d1: MeasuredF32, d2: MeasuredF32, rc: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_contraction_rounded_f32_u(d1.c, d2.c, rc.c, $0, $1) }
    }

    /// Contraction: K of a conical contraction; dimensionless K. The angle is in degrees.
    public static func contractionConical(d1: Measured, d2: Measured, angle: Measured, fd: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_contraction_conical_u(d1.c, d2.c, angle.c, fd.c, $0, $1) }
    }

    /// Contraction: K of a conical contraction; dimensionless K. The angle is in degrees.
    public static func contractionConical(d1: MeasuredF32, d2: MeasuredF32, angle: MeasuredF32, fd: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_contraction_conical_f32_u(d1.c, d2.c, angle.c, fd.c, $0, $1) }
    }

    /// Diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees.
    public static func diffuserConical(d1: Measured, d2: Measured, angle: Measured, fd: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_diffuser_conical_u(d1.c, d2.c, angle.c, fd.c, $0, $1) }
    }

    /// Diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees.
    public static func diffuserConical(d1: MeasuredF32, d2: MeasuredF32, angle: MeasuredF32, fd: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_diffuser_conical_f32_u(d1.c, d2.c, angle.c, fd.c, $0, $1) }
    }

    /// Bend: K of a rounded bend; dimensionless K. The angle is in degrees.
    public static func bendRounded(d: Measured, rc: Measured, angle: Measured, fd: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_bend_rounded_u(d.c, rc.c, angle.c, fd.c, $0, $1) }
    }

    /// Bend: K of a rounded bend; dimensionless K. The angle is in degrees.
    public static func bendRounded(d: MeasuredF32, rc: MeasuredF32, angle: MeasuredF32, fd: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_bend_rounded_f32_u(d.c, rc.c, angle.c, fd.c, $0, $1) }
    }

    /// Bend: K of a miter bend; dimensionless K. The angle is in degrees.
    public static func bendMiter(angle: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_bend_miter_u(angle.c, $0, $1) }
    }

    /// Bend: K of a miter bend; dimensionless K. The angle is in degrees.
    public static func bendMiter(angle: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_bend_miter_f32_u(angle.c, $0, $1) }
    }

    /// Orifice: Expansibility of an orifice plate; dimensionless epsilon.
    public static func orificeExpansibility(d: Measured, dO: Measured, p1: Measured, p2: Measured, kappa: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_orifice_expansibility_u(d.c, dO.c, p1.c, p2.c, kappa.c, $0, $1) }
    }

    /// Orifice: Expansibility of an orifice plate; dimensionless epsilon.
    public static func orificeExpansibility(d: MeasuredF32, dO: MeasuredF32, p1: MeasuredF32, p2: MeasuredF32, kappa: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_orifice_expansibility_f32_u(d.c, dO.c, p1.c, p2.c, kappa.c, $0, $1) }
    }

    /// Orifice: Permanent pressure loss of an orifice plate; Pa.
    public static func orificePressureLoss(d: Measured, dO: Measured, c: Measured, dp: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_orifice_pressure_loss_u(d.c, dO.c, c.c, dp.c, $0, $1) }
    }

    /// Orifice: Permanent pressure loss of an orifice plate; Pa.
    public static func orificePressureLoss(d: MeasuredF32, dO: MeasuredF32, c: MeasuredF32, dp: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_orifice_pressure_loss_f32_u(d.c, dO.c, c.c, dp.c, $0, $1) }
    }

    /// Orifice: Loss coefficient of an orifice plate; dimensionless K.
    public static func orificeLossCoefficient(d: Measured, dO: Measured, c: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_orifice_loss_coefficient_u(d.c, dO.c, c.c, $0, $1) }
    }

    /// Orifice: Loss coefficient of an orifice plate; dimensionless K.
    public static func orificeLossCoefficient(d: MeasuredF32, dO: MeasuredF32, c: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_orifice_loss_coefficient_f32_u(d.c, dO.c, c.c, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C.
    public static func isa1932NozzleCoefficient(d: Measured, dO: Measured, reD: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_isa_1932_nozzle_coefficient_u(d.c, dO.c, reD.c, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C.
    public static func isa1932NozzleCoefficient(d: MeasuredF32, dO: MeasuredF32, reD: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_isa_1932_nozzle_coefficient_f32_u(d.c, dO.c, reD.c, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of a long radius nozzle; dimensionless C.
    public static func longRadiusNozzleCoefficient(d: Measured, dO: Measured, reD: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_long_radius_nozzle_coefficient_u(d.c, dO.c, reD.c, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of a long radius nozzle; dimensionless C.
    public static func longRadiusNozzleCoefficient(d: MeasuredF32, dO: MeasuredF32, reD: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_long_radius_nozzle_coefficient_f32_u(d.c, dO.c, reD.c, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of a venturi nozzle; dimensionless C.
    public static func venturiNozzleCoefficient(d: Measured, dO: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_venturi_nozzle_coefficient_u(d.c, dO.c, $0, $1) }
    }

    /// Nozzle: Discharge coefficient of a venturi nozzle; dimensionless C.
    public static func venturiNozzleCoefficient(d: MeasuredF32, dO: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_venturi_nozzle_coefficient_f32_u(d.c, dO.c, $0, $1) }
    }

    /// Nozzle: Expansibility of a nozzle; dimensionless epsilon.
    public static func nozzleExpansibility(d: Measured, dO: Measured, p1: Measured, p2: Measured, kappa: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_nozzle_expansibility_u(d.c, dO.c, p1.c, p2.c, kappa.c, $0, $1) }
    }

    /// Nozzle: Expansibility of a nozzle; dimensionless epsilon.
    public static func nozzleExpansibility(d: MeasuredF32, dO: MeasuredF32, p1: MeasuredF32, p2: MeasuredF32, kappa: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_nozzle_expansibility_f32_u(d.c, dO.c, p1.c, p2.c, kappa.c, $0, $1) }
    }

    /// Contraction: K of contraction beveled; dimensionless K.
    public static func contractionBeveled(d1: Measured, d2: Measured, l: Measured, angle: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_contraction_beveled_u(d1.c, d2.c, l.c, angle.c, $0, $1) }
    }

    /// Contraction: K of contraction beveled; dimensionless K.
    public static func contractionBeveled(d1: MeasuredF32, d2: MeasuredF32, l: MeasuredF32, angle: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_contraction_beveled_f32_u(d1.c, d2.c, l.c, angle.c, $0, $1) }
    }

    /// Diffuser: K of diffuser curved; dimensionless K.
    public static func diffuserCurved(d1: Measured, d2: Measured, l: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_diffuser_curved_u(d1.c, d2.c, l.c, $0, $1) }
    }

    /// Diffuser: K of diffuser curved; dimensionless K.
    public static func diffuserCurved(d1: MeasuredF32, d2: MeasuredF32, l: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_diffuser_curved_f32_u(d1.c, d2.c, l.c, $0, $1) }
    }

    /// Diffuser: K of diffuser pipe reducer; dimensionless K.
    public static func diffuserPipeReducer(d1: Measured, d2: Measured, l: Measured, fd1: Measured, fd2: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_diffuser_pipe_reducer_u(d1.c, d2.c, l.c, fd1.c, fd2.c, $0, $1) }
    }

    /// Diffuser: K of diffuser pipe reducer; dimensionless K.
    public static func diffuserPipeReducer(d1: MeasuredF32, d2: MeasuredF32, l: MeasuredF32, fd1: MeasuredF32, fd2: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_diffuser_pipe_reducer_f32_u(d1.c, d2.c, l.c, fd1.c, fd2.c, $0, $1) }
    }

    /// Entrance: K of entrance beveled orifice; dimensionless K.
    public static func entranceBeveledOrifice(d: Measured, dO: Measured, l: Measured, angle: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_entrance_beveled_orifice_u(d.c, dO.c, l.c, angle.c, $0, $1) }
    }

    /// Entrance: K of entrance beveled orifice; dimensionless K.
    public static func entranceBeveledOrifice(d: MeasuredF32, dO: MeasuredF32, l: MeasuredF32, angle: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_entrance_beveled_orifice_f32_u(d.c, dO.c, l.c, angle.c, $0, $1) }
    }

    /// Orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C.
    public static func orificeQuarterCircleCoefficient(d: Measured, dO: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_orifice_quarter_circle_coefficient_u(d.c, dO.c, $0, $1) }
    }

    /// Orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C.
    public static func orificeQuarterCircleCoefficient(d: MeasuredF32, dO: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_orifice_quarter_circle_coefficient_f32_u(d.c, dO.c, $0, $1) }
    }

    /// Orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C.
    public static func orificeCoefficientFromLoss(d: Measured, dO: Measured, k: Measured) throws -> MeasuredResult {
        try callMeasured { rm_fluid_fittings_orifice_coefficient_from_loss_u(d.c, dO.c, k.c, $0, $1) }
    }

    /// Orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C.
    public static func orificeCoefficientFromLoss(d: MeasuredF32, dO: MeasuredF32, k: MeasuredF32) throws -> MeasuredResultF32 {
        try callMeasuredF32 { rm_fluid_fittings_orifice_coefficient_from_loss_f32_u(d.c, dO.c, k.c, $0, $1) }
    }
}
