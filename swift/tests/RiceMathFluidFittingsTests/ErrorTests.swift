import RiceMathFluidFittings
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheArgument() {
        XCTAssertThrowsError(try FluidFittings.contractionSudden(d1: -0.1, d2: 0.05)) { error in
            guard let failure = error as? FluidFittingsError else {
                return XCTFail("wrong error type: \(error)")
            }
            XCTAssertEqual(failure.kind, .invalidInput)
            XCTAssertEqual(failure.field, "d1")
            XCTAssertEqual(failure.argumentPosition, 0)
            XCTAssertFalse(failure.reason.isEmpty)
        }
    }

    func testSecondArgumentPosition() {
        XCTAssertThrowsError(try FluidFittings.contractionSudden(d1: 0.1, d2: -1)) { error in
            let failure = error as? FluidFittingsError
            XCTAssertEqual(failure?.field, "d2")
            XCTAssertEqual(failure?.argumentPosition, 1)
        }
    }

    func testFloatCallThrows() {
        XCTAssertThrowsError(try FluidFittings.contractionSudden(d1: Float(-1), d2: Float(1))) {
            XCTAssertEqual(($0 as? FluidFittingsError)?.kind, .invalidInput)
        }
    }

    func testMeasuredCallThrowsOnBadValue() {
        XCTAssertThrowsError(try FluidFittings.contractionSudden(d1: Measured.exact(-1), d2: Measured.exact(1))) {
            XCTAssertEqual(($0 as? FluidFittingsError)?.kind, .invalidInput)
        }
    }

    func testWrongNumberOfInputsInPropagation() {
        XCTAssertThrowsError(try FluidFittings.cvToKvPropagate(value: [1, 2], stdDev: [0.1])) {
            XCTAssertEqual(($0 as? FluidFittingsError)?.kind, .invalidInput)
        }
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(FluidFittings.version.isEmpty)
    }
}
