import Foundation
import XCTest

/// The names of the functions in the C headers, read when the test runs.
func headerFunctionNames(_ headers: [String]) -> [String] {
    var names: [String] = []
    let declaration = try! NSRegularExpression(
        pattern: #"^(?:int32_t|const char \*)\s*(rm_fluid_?fittings_\w+)\("#,
        options: [.anchorsMatchLines])
    let macro = try! NSRegularExpression(
        pattern: #"^RM_FF_PROPAGATE\((\w+)\);"#, options: [.anchorsMatchLines])
    for text in headers {
        let whole = NSRange(text.startIndex..., in: text)
        for found in declaration.matches(in: text, range: whole) {
            names.append(String(text[Range(found.range(at: 1), in: text)!]))
        }
        for found in macro.matches(in: text, range: whole) {
            names.append("rm_fluidfittings_\(text[Range(found.range(at: 1), in: text)!])_propagate")
        }
    }
    return names
}

/// The names with no call in the wrapper sources and no line in the list of reasons.
func uncovered(names: [String], sources: String, reasons: String) -> [String] {
    let listed = Set(
        reasons.split(separator: "\n")
            .filter { !$0.hasPrefix("#") }
            .map { String($0.split(separator: "\t", omittingEmptySubsequences: false)[0]) })
    return names.filter { !sources.contains("\($0)(") && !listed.contains($0) }
}

final class CoverageTests: XCTestCase {
    private func wrapperSources() throws -> String {
        let folder = repositoryRoot().appendingPathComponent("swift/Sources/RiceMathFluidFittings")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no wrapper source in \(folder.path)")
        return try files.map {
            try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8)
        }.joined(separator: "\n")
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = headerFunctionNames([
            readRepositoryFile("capi/include/ricemath_fluidfittings.h"),
            readRepositoryFile("capi/include/ricemath_fluid_fittings_uncertain.h"),
        ])
        XCTAssertFalse(names.isEmpty, "the headers have no function name")
        let reasons = readRepositoryFile("swift/not-in-this-package.tsv")
        let missing = uncovered(names: names, sources: try wrapperSources(), reasons: reasons)
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
        for line in reasons.split(separator: "\n") where !line.hasPrefix("#") {
            let parts = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertTrue(parts.count == 2 && !parts[1].isEmpty, "bad line in the list: \(line)")
            XCTAssertTrue(names.contains(String(parts[0])), "the list names no header function: \(line)")
        }
    }

    func testAMissingFunctionIsNamed() throws {
        let sources = try wrapperSources()
        let missing = uncovered(
            names: ["rm_fluidfittings_made_up_call"], sources: sources, reasons: "")
        XCTAssertEqual(missing, ["rm_fluidfittings_made_up_call"])
        let listed = uncovered(
            names: ["rm_fluidfittings_made_up_call"], sources: sources,
            reasons: "rm_fluidfittings_made_up_call\tno reason\n")
        XCTAssertTrue(listed.isEmpty)
    }

    func testGeneratedFilesSayDoNotEdit() throws {
        let folder = repositoryRoot().appendingPathComponent("swift/Sources/RiceMathFluidFittings")
        for name in try FileManager.default.contentsOfDirectory(atPath: folder.path)
        where name.hasSuffix(".swift") {
            let text = try String(contentsOf: folder.appendingPathComponent(name), encoding: .utf8)
            let head = text.split(separator: "\n", omittingEmptySubsequences: false).prefix(3)
            XCTAssertTrue(head.contains { $0.contains("DO NOT EDIT") }, "\(name): no DO NOT EDIT")
        }
    }
}
