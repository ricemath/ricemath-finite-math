import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Each C function has a call in the wrapper or a line in the file of omitted functions.
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctionNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        var wrapper = ""
        let dir = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathFiniteMath")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path)
        for file in files.sorted() where file.hasSuffix(".swift") {
            wrapper += try readText("swift/Sources/RiceMathFiniteMath/" + file)
        }
        XCTAssertFalse(wrapper.isEmpty, "the wrapper has no source file")
        let reasons = try omitted()
        var missing: [String] = []
        for name in names where !wrapper.contains(name + "(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(
            missing.isEmpty,
            "no Swift call and no line in swift/not-in-this-package.tsv for: \(missing)")
        for (name, reason) in reasons {
            XCTAssertTrue(names.contains(name), "\(name) is in the omitted file but not in a header")
            XCTAssertFalse(reason.isEmpty, "\(name) has no reason")
            XCTAssertFalse(wrapper.contains(name + "("), "\(name) has a call and a line of omission")
        }
        print("coverage: \(names.count) header functions checked, \(reasons.count) omitted")
    }

    private func omitted() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try readText("swift/not-in-this-package.tsv").split(separator: "\n") {
            let parts = line.split(separator: "\t", maxSplits: 1, omittingEmptySubsequences: false)
            XCTAssertEqual(parts.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            if parts.count == 2 { out[String(parts[0])] = String(parts[1]) }
        }
        return out
    }
}
