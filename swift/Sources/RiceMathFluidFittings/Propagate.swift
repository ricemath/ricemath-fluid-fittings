// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidFittings

extension FluidFittings {
    /// Valve: Kv from Cv; m^3/h. Correlated propagation.
    public static func cvToKvPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 1, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_cv_to_kv_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Valve: Cv from Kv; US gal/min. Correlated propagation.
    public static func kvToCvPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 1, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_kv_to_cv_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Valve: Kv from K and the pipe diameter; m^3/h. Correlated propagation.
    public static func kToKvPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_k_to_kv_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Valve: K from Kv and the pipe diameter; dimensionless K. Correlated propagation.
    public static func kvToKPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_kv_to_k_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Valve: Cv from K and the pipe diameter; US gal/min. Correlated propagation.
    public static func kToCvPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_k_to_cv_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Valve: K from Cv and the pipe diameter; dimensionless K. Correlated propagation.
    public static func cvToKPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_cv_to_k_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Basis: K on a new diameter basis; dimensionless K. Correlated propagation.
    public static func changeKBasisPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_change_k_basis_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Basis: Pressure drop from K, density and velocity; Pa. Correlated propagation.
    public static func pressureDropPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_pressure_drop_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Basis: K from pressure drop, density and velocity; dimensionless K. Correlated propagation.
    public static func kFromPressureDropPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_k_from_pressure_drop_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Expansion: K of a sudden expansion from inlet and outlet diameters; dimensionless K. Correlated propagation.
    public static func expansionSuddenPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_expansion_sudden_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Entrance: K of a rounded entrance; dimensionless K. Correlated propagation.
    public static func entranceRoundedPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_entrance_rounded_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Entrance: K of an angled entrance; dimensionless K. The angle is in degrees. Correlated propagation.
    public static func entranceAngledPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 1, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_entrance_angled_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Entrance: K of a beveled entrance; dimensionless K. The angle is in degrees. Correlated propagation.
    public static func entranceBeveledPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_entrance_beveled_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Entrance: K of an entrance with a protruding pipe; dimensionless K. Correlated propagation.
    public static func entranceDistancePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_entrance_distance_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Contraction: K of a sudden contraction; dimensionless K. Correlated propagation.
    public static func contractionSuddenPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_contraction_sudden_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Contraction: K of a rounded contraction; dimensionless K. Correlated propagation.
    public static func contractionRoundedPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_contraction_rounded_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Contraction: K of a conical contraction; dimensionless K. The angle is in degrees. Correlated propagation.
    public static func contractionConicalPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 4, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_contraction_conical_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Diffuser: K of a conical diffuser; dimensionless K. The angle is in degrees. Correlated propagation.
    public static func diffuserConicalPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 4, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_diffuser_conical_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Bend: K of a rounded bend; dimensionless K. The angle is in degrees. Correlated propagation.
    public static func bendRoundedPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 4, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_bend_rounded_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Bend: K of a miter bend; dimensionless K. The angle is in degrees. Correlated propagation.
    public static func bendMiterPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 1, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_bend_miter_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Orifice: Expansibility of an orifice plate; dimensionless epsilon. Correlated propagation.
    public static func orificeExpansibilityPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 5, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_orifice_expansibility_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Orifice: Permanent pressure loss of an orifice plate; Pa. Correlated propagation.
    public static func orificePressureLossPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 4, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_orifice_pressure_loss_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Orifice: Loss coefficient of an orifice plate; dimensionless K. Correlated propagation.
    public static func orificeLossCoefficientPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_orifice_loss_coefficient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Nozzle: Discharge coefficient of an ISA 1932 nozzle; dimensionless C. Correlated propagation.
    public static func isa1932NozzleCoefficientPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_isa_1932_nozzle_coefficient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Nozzle: Discharge coefficient of a long radius nozzle; dimensionless C. Correlated propagation.
    public static func longRadiusNozzleCoefficientPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_long_radius_nozzle_coefficient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Nozzle: Discharge coefficient of a venturi nozzle; dimensionless C. Correlated propagation.
    public static func venturiNozzleCoefficientPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_venturi_nozzle_coefficient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Nozzle: Expansibility of a nozzle; dimensionless epsilon. Correlated propagation.
    public static func nozzleExpansibilityPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 5, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_nozzle_expansibility_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Orifice: Discharge coefficient of an orifice plate; dimensionless C. `taps` is 0 (corner), 1 (flange) or 2 (D and D/2). Correlated propagation.
    public static func orificeCoefficientPropagate(taps: Taps, value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_orifice_coefficient_propagate($0, $1, taps.rawValue, $2, $3, $4, $5, $6, $7)
        }
    }

    public static func massFlowPropagate(meter: Meter, value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 6, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_mass_flow_propagate(meter.rawValue, $0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    public static func differentialPressurePropagate(meter: Meter, value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 6, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_differential_pressure_propagate(meter.rawValue, $0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Contraction: K of contraction beveled; dimensionless K. Correlated propagation.
    public static func contractionBeveledPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 4, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_contraction_beveled_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Diffuser: K of diffuser curved; dimensionless K. Correlated propagation.
    public static func diffuserCurvedPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_diffuser_curved_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Diffuser: K of diffuser pipe reducer; dimensionless K. Correlated propagation.
    public static func diffuserPipeReducerPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 5, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_diffuser_pipe_reducer_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Entrance: K of entrance beveled orifice; dimensionless K. Correlated propagation.
    public static func entranceBeveledOrificePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 4, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_entrance_beveled_orifice_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Orifice: Discharge coefficient of a quarter-circle orifice; dimensionless C. Correlated propagation.
    public static func orificeQuarterCircleCoefficientPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 2, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_orifice_quarter_circle_coefficient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }

    /// Orifice: Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C. Correlated propagation.
    public static func orificeCoefficientFromLossPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {
        try propagate(inputs: 3, value: value, stdDev: stdDev, corr: corr) {
            rm_fluidfittings_orifice_coefficient_from_loss_propagate($0, $1, $2, $3, $4, $5, $6, $7)
        }
    }
}
