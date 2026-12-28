import RiceMathFluidFittings
import XCTest

final class UncertainTests: XCTestCase {
    func testExactMeasuredEqualsPlain() throws {
        let plain = try FluidFittings.expansionSudden(d1: 0.05, d2: 0.1)
        let result = try FluidFittings.expansionSudden(d1: Measured.exact(0.05), d2: Measured.exact(0.1))
        XCTAssertEqual(result.value, plain)
        XCTAssertEqual(result.stdDev, 0)
        XCTAssertNil(result.note)
        XCTAssertTrue(result.isAvailable)
    }

    func testStandardDeviationIsPositive() throws {
        let result = try FluidFittings.expansionSudden(d1: Measured(0.05, stdDev: 0.001), d2: .exact(0.1))
        XCTAssertGreaterThan(result.stdDev, 0)
    }

    func testFloatMeasured() throws {
        let result = try FluidFittings.expansionSudden(
            d1: MeasuredF32(0.05, stdDev: 0.001), d2: MeasuredF32.exact(0.1))
        XCTAssertGreaterThan(result.stdDev, 0)
        let plain = try FluidFittings.expansionSudden(d1: Float(0.05), d2: Float(0.1))
        XCTAssertEqual(result.value, plain)
    }

    func testPropagationGradientAndCorrelation() throws {
        let value = [0.05, 0.1]
        let std = [0.001, 0.002]
        let free = try FluidFittings.expansionSuddenPropagate(value: value, stdDev: std)
        XCTAssertEqual(free.gradient.count, 2)
        let identity = try FluidFittings.expansionSuddenPropagate(
            value: value, stdDev: std, corr: [1, 0, 0, 1])
        XCTAssertEqual(free.stdDev, identity.stdDev, accuracy: 1e-12)
        let plain = try FluidFittings.expansionSudden(d1: 0.05, d2: 0.1)
        XCTAssertEqual(free.value, plain)
    }

    func testNearLimitNote() throws {
        // An angle inside two standard deviations of its limit gives a note, not an error.
        let result = try FluidFittings.bendMiter(angle: Measured(1.0, stdDev: 5.0))
        XCTAssertNotNil(result.note)
        XCTAssertFalse(result.note?.text.isEmpty ?? true)
    }

    func testMeterEnumCall() throws {
        let flow = try FluidFittings.massFlow(
            meter: .orificeCorner, d: 0.1, dO: 0.05, dp: 100, rho: 998, mu: 1e-3, epsilon: 1)
        XCTAssertGreaterThan(flow, 0)
    }
}
