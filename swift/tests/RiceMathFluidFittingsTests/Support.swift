import Foundation
import XCTest

/// The root of the repository: this file is in swift/tests/RiceMathFluidFittingsTests/.
func repositoryRoot(file: String = #filePath) -> URL {
    URL(fileURLWithPath: file)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
}

/// Read a text file of the repository; a missing file is a failure.
func readRepositoryFile(_ path: String, file: StaticString = #filePath, line: UInt = #line) -> String {
    let url = repositoryRoot().appendingPathComponent(path)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        XCTFail("cannot read \(url.path)", file: file, line: line)
        return ""
    }
    return text
}
