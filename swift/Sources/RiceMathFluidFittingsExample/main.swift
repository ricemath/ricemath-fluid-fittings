import Foundation
import RiceMathFluidFittings

func line(_ x: Double) -> String {
    String(format: "%.6f", x)
}

// A plain call.
print(line(try FluidFittings.cvToK(cv: 10.0, d: 0.05)))

// A meter call: the meter is an enum.
let flow = try FluidFittings.massFlow(
    meter: .orificeCorner, d: 0.1, dO: 0.05, dp: 100.0, rho: 998.0, mu: 1e-3, epsilon: 1.0)
print(line(flow), "kg/s")

// A call with a standard deviation.
let result = try FluidFittings.cvToK(cv: Measured(10.0, stdDev: 0.5), d: .exact(0.05))
print(line(result.value), line(result.stdDev), result.note == nil ? "no note" : "note")

// A bad input throws an error.
do {
    _ = try FluidFittings.contractionSudden(d1: -0.1, d2: 0.05)
} catch let error as FluidFittingsError {
    print(error.kind, error.field, error.reason)
}
