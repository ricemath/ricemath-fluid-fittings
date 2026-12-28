import Foundation
import RiceMathFluidFittings
import XCTest

/// The functions that docs/withdrawn.txt closes: a whole function, or only some meters.
struct Withdrawn {
    var whole: Set<String> = []
    var byMeter: Set<String> = []

    init(_ text: String) {
        for line in text.split(separator: "\n") {
            let name = String(line.split(separator: "\t", omittingEmptySubsequences: false)[0])
            if let bracket = name.firstIndex(of: "[") {
                byMeter.insert(String(name[..<bracket]))
            } else if !name.isEmpty {
                whole.insert(name)
            }
        }
    }

    func covers(_ name: String, _ args: [Double]) -> Bool {
        if whole.contains(name) {
            return true
        }
        if byMeter.contains(name), let meter = args.first {
            return meter == 3 || meter == 4 || meter == 5
        }
        return false
    }
}

func replayNumber(_ text: String) -> Double {
    switch text {
    case "nan": return .nan
    case "inf", "+inf": return .infinity
    case "-inf": return -.infinity
    default: return Double(text) ?? .nan
    }
}

struct ReplayResult {
    var rows = 0
    var errorRows = 0
    var failures: [String] = []
    var seen: Set<String> = []
}

/// Replay the rows of one data file at the tolerance of the Java replay test.
func replay(file: String, single: Bool, table: [String: Entry], withdrawn: Withdrawn) -> ReplayResult {
    var result = ReplayResult()
    let eps = single ? Double(Float.ulpOfOne) : Double.ulpOfOne
    var last: [String: (Double, Double)] = [:]
    for line in readRepositoryFile(file).split(separator: "\n", omittingEmptySubsequences: false) {
        if line.hasPrefix("#") || line.hasPrefix("function\t") || line.isEmpty {
            continue
        }
        let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        var args: [Double] = []
        for i in 1..<8 where f[i] != "-" {
            args.append(replayNumber(f[i]))
        }
        if withdrawn.covers(f[0], args) {
            continue
        }
        let at = "\(file) \(f[0])\(args)"
        guard let entry = table[f[0]], entry.arity == args.count else {
            result.failures.append("\(at): no Swift call with \(args.count) arguments")
            continue
        }
        result.rows += 1
        result.seen.insert(f[0])
        let y: Double
        do {
            y = try entry.call(args)
        } catch let error as FluidFittingsError {
            if f[8] == "-" {
                result.failures.append("\(at): unexpected \(error)")
                continue
            }
            result.errorRows += 1
            let ok = f[8] == "NoValue"
                ? error.kind == .noValue
                : error.kind == .invalidInput && f[8] == "InvalidInput:\(error.field)"
            if !ok {
                result.failures.append("\(at): expected \(f[8]), got \(error)")
            }
            continue
        } catch {
            result.failures.append("\(at): unexpected \(error)")
            continue
        }
        if f[8] != "-" {
            result.failures.append("\(at): expected \(f[8]), got \(y)")
            continue
        }
        let oracle = replayNumber(f[9])
        let bound = replayNumber(f[11]) * eps * replayNumber(f[10])
        if !(abs(y - oracle) <= bound) {
            result.failures.append("\(at): got \(y), oracle \(oracle), bound \(bound)")
        }
        if f[12] != "-" {
            let x = replayNumber(f[12])
            if !(abs(y - x) <= bound + abs(x - oracle)) {
                result.failures.append("\(at): got \(y), fluids \(x)")
            }
        }
        if f[13] != "-" {
            if let prev = last[f[14]] {
                let step = f[13] == "up" ? y - prev.0 : prev.0 - y
                if !(-step <= 2 * max(bound, prev.1)) {
                    result.failures.append("\(at): not \(f[13]): \(prev.0) then \(y)")
                }
            }
            last[f[14]] = (y, bound)
        }
    }
    return result
}

final class ReplayTests: XCTestCase {
    private func run(_ file: String, single: Bool, table: [String: Entry]) {
        let withdrawn = Withdrawn(readRepositoryFile("docs/withdrawn.txt"))
        let result = replay(file: file, single: single, table: table, withdrawn: withdrawn)
        for failure in result.failures.prefix(20) {
            XCTFail(failure)
        }
        XCTAssertTrue(result.failures.isEmpty, "\(file): \(result.failures.count) failed rows")
        XCTAssertGreaterThanOrEqual(result.rows, 1000, "\(file): too few rows")
        XCTAssertGreaterThanOrEqual(result.errorRows, 100, "\(file): too few error rows")
        for name in table.keys.sorted() where !result.seen.contains(name) {
            let reason = withdrawn.whole.contains(name)
                ? "the function is withdrawn"
                : "the data file has no row for it"
            print("replay \(file): no replay data for \(name): \(reason)")
        }
        print("replay \(file): \(result.rows) rows, \(result.errorRows) error rows")
    }

    func testReplayDouble() {
        run("tests/fixtures/values.tsv", single: false, table: replayDouble)
    }

    func testReplayFloat() {
        run("tests/fixtures/values_f32.tsv", single: true, table: replayFloat)
    }
}
