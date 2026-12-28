// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import RiceMathFluidFittings

struct Entry: Sendable {
    let arity: Int
    let call: @Sendable ([Double]) throws -> Double

    init(arity: Int, call: @escaping @Sendable ([Double]) throws -> Double) {
        self.arity = arity
        self.call = call
    }
}

struct ReplayError: Error {
    let text: String
}

func replayMeter(_ x: Double) throws -> Meter {
    guard let meter = Meter(rawValue: Int32(x)) else {
        throw ReplayError(text: "no meter \(x)")
    }
    return meter
}

func replayTaps(_ x: Double) throws -> Taps {
    guard let taps = Taps(rawValue: Int32(x)) else {
        throw ReplayError(text: "no taps \(x)")
    }
    return taps
}

let replayDouble: [String: Entry] = [
        "cv_to_kv": Entry(arity: 1) { a in try FluidFittings.cvToKv(cv: a[0]) },
        "kv_to_cv": Entry(arity: 1) { a in try FluidFittings.kvToCv(kv: a[0]) },
        "k_to_kv": Entry(arity: 2) { a in try FluidFittings.kToKv(k: a[0], d: a[1]) },
        "kv_to_k": Entry(arity: 2) { a in try FluidFittings.kvToK(kv: a[0], d: a[1]) },
        "k_to_cv": Entry(arity: 2) { a in try FluidFittings.kToCv(k: a[0], d: a[1]) },
        "cv_to_k": Entry(arity: 2) { a in try FluidFittings.cvToK(cv: a[0], d: a[1]) },
        "change_k_basis": Entry(arity: 3) { a in try FluidFittings.changeKBasis(k1: a[0], d1: a[1], d2: a[2]) },
        "pressure_drop": Entry(arity: 3) { a in try FluidFittings.pressureDrop(k: a[0], rho: a[1], v: a[2]) },
        "k_from_pressure_drop": Entry(arity: 3) { a in try FluidFittings.kFromPressureDrop(dp: a[0], rho: a[1], v: a[2]) },
        "expansion_sudden": Entry(arity: 2) { a in try FluidFittings.expansionSudden(d1: a[0], d2: a[1]) },
        "entrance_sharp": Entry(arity: 0) { a in try FluidFittings.entranceSharp() },
        "exit_normal": Entry(arity: 0) { a in try FluidFittings.exitNormal() },
        "entrance_rounded": Entry(arity: 2) { a in try FluidFittings.entranceRounded(d: a[0], rc: a[1]) },
        "entrance_angled": Entry(arity: 1) { a in try FluidFittings.entranceAngled(angle: a[0]) },
        "entrance_beveled": Entry(arity: 3) { a in try FluidFittings.entranceBeveled(d: a[0], l: a[1], angle: a[2]) },
        "entrance_distance": Entry(arity: 2) { a in try FluidFittings.entranceDistance(d: a[0], t: a[1]) },
        "contraction_sudden": Entry(arity: 2) { a in try FluidFittings.contractionSudden(d1: a[0], d2: a[1]) },
        "contraction_rounded": Entry(arity: 3) { a in try FluidFittings.contractionRounded(d1: a[0], d2: a[1], rc: a[2]) },
        "contraction_conical": Entry(arity: 4) { a in try FluidFittings.contractionConical(d1: a[0], d2: a[1], angle: a[2], fd: a[3]) },
        "diffuser_conical": Entry(arity: 4) { a in try FluidFittings.diffuserConical(d1: a[0], d2: a[1], angle: a[2], fd: a[3]) },
        "bend_rounded": Entry(arity: 4) { a in try FluidFittings.bendRounded(d: a[0], rc: a[1], angle: a[2], fd: a[3]) },
        "bend_miter": Entry(arity: 1) { a in try FluidFittings.bendMiter(angle: a[0]) },
        "orifice_expansibility": Entry(arity: 5) { a in try FluidFittings.orificeExpansibility(d: a[0], dO: a[1], p1: a[2], p2: a[3], kappa: a[4]) },
        "orifice_pressure_loss": Entry(arity: 4) { a in try FluidFittings.orificePressureLoss(d: a[0], dO: a[1], c: a[2], dp: a[3]) },
        "orifice_loss_coefficient": Entry(arity: 3) { a in try FluidFittings.orificeLossCoefficient(d: a[0], dO: a[1], c: a[2]) },
        "isa_1932_nozzle_coefficient": Entry(arity: 3) { a in try FluidFittings.isa1932NozzleCoefficient(d: a[0], dO: a[1], reD: a[2]) },
        "long_radius_nozzle_coefficient": Entry(arity: 3) { a in try FluidFittings.longRadiusNozzleCoefficient(d: a[0], dO: a[1], reD: a[2]) },
        "venturi_nozzle_coefficient": Entry(arity: 2) { a in try FluidFittings.venturiNozzleCoefficient(d: a[0], dO: a[1]) },
        "nozzle_expansibility": Entry(arity: 5) { a in try FluidFittings.nozzleExpansibility(d: a[0], dO: a[1], p1: a[2], p2: a[3], kappa: a[4]) },
        "orifice_coefficient": Entry(arity: 4) { a in try FluidFittings.orificeCoefficient(d: a[0], dO: a[1], reD: a[2], taps: try replayTaps(a[3])) },
        "mass_flow": Entry(arity: 7) { a in try FluidFittings.massFlow(meter: try replayMeter(a[0]), d: a[1], dO: a[2], dp: a[3], rho: a[4], mu: a[5], epsilon: a[6]) },
        "differential_pressure": Entry(arity: 7) { a in try FluidFittings.differentialPressure(meter: try replayMeter(a[0]), d: a[1], dO: a[2], qm: a[3], rho: a[4], mu: a[5], epsilon: a[6]) },
        "contraction_beveled": Entry(arity: 4) { a in try FluidFittings.contractionBeveled(d1: a[0], d2: a[1], l: a[2], angle: a[3]) },
        "diffuser_curved": Entry(arity: 3) { a in try FluidFittings.diffuserCurved(d1: a[0], d2: a[1], l: a[2]) },
        "diffuser_pipe_reducer": Entry(arity: 5) { a in try FluidFittings.diffuserPipeReducer(d1: a[0], d2: a[1], l: a[2], fd1: a[3], fd2: a[4]) },
        "entrance_beveled_orifice": Entry(arity: 4) { a in try FluidFittings.entranceBeveledOrifice(d: a[0], dO: a[1], l: a[2], angle: a[3]) },
        "orifice_quarter_circle_coefficient": Entry(arity: 2) { a in try FluidFittings.orificeQuarterCircleCoefficient(d: a[0], dO: a[1]) },
        "orifice_coefficient_from_loss": Entry(arity: 3) { a in try FluidFittings.orificeCoefficientFromLoss(d: a[0], dO: a[1], k: a[2]) },
]

let replayFloat: [String: Entry] = [
        "cv_to_kv": Entry(arity: 1) { a in Double(try FluidFittings.cvToKv(cv: Float(a[0]))) },
        "kv_to_cv": Entry(arity: 1) { a in Double(try FluidFittings.kvToCv(kv: Float(a[0]))) },
        "k_to_kv": Entry(arity: 2) { a in Double(try FluidFittings.kToKv(k: Float(a[0]), d: Float(a[1]))) },
        "kv_to_k": Entry(arity: 2) { a in Double(try FluidFittings.kvToK(kv: Float(a[0]), d: Float(a[1]))) },
        "k_to_cv": Entry(arity: 2) { a in Double(try FluidFittings.kToCv(k: Float(a[0]), d: Float(a[1]))) },
        "cv_to_k": Entry(arity: 2) { a in Double(try FluidFittings.cvToK(cv: Float(a[0]), d: Float(a[1]))) },
        "change_k_basis": Entry(arity: 3) { a in Double(try FluidFittings.changeKBasis(k1: Float(a[0]), d1: Float(a[1]), d2: Float(a[2]))) },
        "pressure_drop": Entry(arity: 3) { a in Double(try FluidFittings.pressureDrop(k: Float(a[0]), rho: Float(a[1]), v: Float(a[2]))) },
        "k_from_pressure_drop": Entry(arity: 3) { a in Double(try FluidFittings.kFromPressureDrop(dp: Float(a[0]), rho: Float(a[1]), v: Float(a[2]))) },
        "expansion_sudden": Entry(arity: 2) { a in Double(try FluidFittings.expansionSudden(d1: Float(a[0]), d2: Float(a[1]))) },
        "entrance_sharp": Entry(arity: 0) { a in Double(try FluidFittings.entranceSharpF32()) },
        "exit_normal": Entry(arity: 0) { a in Double(try FluidFittings.exitNormalF32()) },
        "entrance_rounded": Entry(arity: 2) { a in Double(try FluidFittings.entranceRounded(d: Float(a[0]), rc: Float(a[1]))) },
        "entrance_angled": Entry(arity: 1) { a in Double(try FluidFittings.entranceAngled(angle: Float(a[0]))) },
        "entrance_beveled": Entry(arity: 3) { a in Double(try FluidFittings.entranceBeveled(d: Float(a[0]), l: Float(a[1]), angle: Float(a[2]))) },
        "entrance_distance": Entry(arity: 2) { a in Double(try FluidFittings.entranceDistance(d: Float(a[0]), t: Float(a[1]))) },
        "contraction_sudden": Entry(arity: 2) { a in Double(try FluidFittings.contractionSudden(d1: Float(a[0]), d2: Float(a[1]))) },
        "contraction_rounded": Entry(arity: 3) { a in Double(try FluidFittings.contractionRounded(d1: Float(a[0]), d2: Float(a[1]), rc: Float(a[2]))) },
        "contraction_conical": Entry(arity: 4) { a in Double(try FluidFittings.contractionConical(d1: Float(a[0]), d2: Float(a[1]), angle: Float(a[2]), fd: Float(a[3]))) },
        "diffuser_conical": Entry(arity: 4) { a in Double(try FluidFittings.diffuserConical(d1: Float(a[0]), d2: Float(a[1]), angle: Float(a[2]), fd: Float(a[3]))) },
        "bend_rounded": Entry(arity: 4) { a in Double(try FluidFittings.bendRounded(d: Float(a[0]), rc: Float(a[1]), angle: Float(a[2]), fd: Float(a[3]))) },
        "bend_miter": Entry(arity: 1) { a in Double(try FluidFittings.bendMiter(angle: Float(a[0]))) },
        "orifice_expansibility": Entry(arity: 5) { a in Double(try FluidFittings.orificeExpansibility(d: Float(a[0]), dO: Float(a[1]), p1: Float(a[2]), p2: Float(a[3]), kappa: Float(a[4]))) },
        "orifice_pressure_loss": Entry(arity: 4) { a in Double(try FluidFittings.orificePressureLoss(d: Float(a[0]), dO: Float(a[1]), c: Float(a[2]), dp: Float(a[3]))) },
        "orifice_loss_coefficient": Entry(arity: 3) { a in Double(try FluidFittings.orificeLossCoefficient(d: Float(a[0]), dO: Float(a[1]), c: Float(a[2]))) },
        "isa_1932_nozzle_coefficient": Entry(arity: 3) { a in Double(try FluidFittings.isa1932NozzleCoefficient(d: Float(a[0]), dO: Float(a[1]), reD: Float(a[2]))) },
        "long_radius_nozzle_coefficient": Entry(arity: 3) { a in Double(try FluidFittings.longRadiusNozzleCoefficient(d: Float(a[0]), dO: Float(a[1]), reD: Float(a[2]))) },
        "venturi_nozzle_coefficient": Entry(arity: 2) { a in Double(try FluidFittings.venturiNozzleCoefficient(d: Float(a[0]), dO: Float(a[1]))) },
        "nozzle_expansibility": Entry(arity: 5) { a in Double(try FluidFittings.nozzleExpansibility(d: Float(a[0]), dO: Float(a[1]), p1: Float(a[2]), p2: Float(a[3]), kappa: Float(a[4]))) },
        "orifice_coefficient": Entry(arity: 4) { a in Double(try FluidFittings.orificeCoefficient(d: Float(a[0]), dO: Float(a[1]), reD: Float(a[2]), taps: try replayTaps(a[3]))) },
        "mass_flow": Entry(arity: 7) { a in Double(try FluidFittings.massFlow(meter: try replayMeter(a[0]), d: Float(a[1]), dO: Float(a[2]), dp: Float(a[3]), rho: Float(a[4]), mu: Float(a[5]), epsilon: Float(a[6]))) },
        "differential_pressure": Entry(arity: 7) { a in Double(try FluidFittings.differentialPressure(meter: try replayMeter(a[0]), d: Float(a[1]), dO: Float(a[2]), qm: Float(a[3]), rho: Float(a[4]), mu: Float(a[5]), epsilon: Float(a[6]))) },
        "contraction_beveled": Entry(arity: 4) { a in Double(try FluidFittings.contractionBeveled(d1: Float(a[0]), d2: Float(a[1]), l: Float(a[2]), angle: Float(a[3]))) },
        "diffuser_curved": Entry(arity: 3) { a in Double(try FluidFittings.diffuserCurved(d1: Float(a[0]), d2: Float(a[1]), l: Float(a[2]))) },
        "diffuser_pipe_reducer": Entry(arity: 5) { a in Double(try FluidFittings.diffuserPipeReducer(d1: Float(a[0]), d2: Float(a[1]), l: Float(a[2]), fd1: Float(a[3]), fd2: Float(a[4]))) },
        "entrance_beveled_orifice": Entry(arity: 4) { a in Double(try FluidFittings.entranceBeveledOrifice(d: Float(a[0]), dO: Float(a[1]), l: Float(a[2]), angle: Float(a[3]))) },
        "orifice_quarter_circle_coefficient": Entry(arity: 2) { a in Double(try FluidFittings.orificeQuarterCircleCoefficient(d: Float(a[0]), dO: Float(a[1]))) },
        "orifice_coefficient_from_loss": Entry(arity: 3) { a in Double(try FluidFittings.orificeCoefficientFromLoss(d: Float(a[0]), dO: Float(a[1]), k: Float(a[2]))) },
]
