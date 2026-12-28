import Dispatch
import Foundation
import RiceMathFluidFittings
import XCTest

private final class Collected: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [Double] = []
    private var failures = 0

    func add(_ value: Double) {
        lock.lock()
        values.append(value)
        lock.unlock()
    }

    func fail() {
        lock.lock()
        failures += 1
        lock.unlock()
    }

    var snapshot: ([Double], Int) {
        lock.lock()
        defer { lock.unlock() }
        return (values, failures)
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() throws {
        let expected = try FluidFittings.expansionSudden(d1: 0.05, d2: 0.1)
        let collected = Collected()
        let group = DispatchGroup()
        for _ in 0..<4 {
            group.enter()
            let thread = Thread {
                for _ in 0..<2000 {
                    do {
                        collected.add(try FluidFittings.expansionSudden(d1: 0.05, d2: 0.1))
                        let _: Double = try FluidFittings.contractionSudden(d1: -1, d2: 1)
                        collected.fail()
                    } catch {
                        continue
                    }
                }
                group.leave()
            }
            thread.start()
        }
        group.wait()
        let (values, failures) = collected.snapshot
        XCTAssertEqual(values.count, 8000)
        XCTAssertEqual(failures, 0)
        XCTAssertTrue(values.allSatisfy { $0 == expected })
    }
}
