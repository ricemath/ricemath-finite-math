import Foundation
import XCTest

@testable import RiceMathFiniteMath

final class ReplayTests: XCTestCase {
    private func number(_ text: String) throws -> Double {
        switch text.lowercased() {
        case "nan": return Double.nan
        case "inf", "+inf", "infinity": return Double.infinity
        case "-inf", "-infinity": return -Double.infinity
        default:
            guard let value = Double(text) else { throw TestFileError(description: "bad number \(text)") }
            return value
        }
    }

    private func list(_ text: String) throws -> [Double] {
        text == "-" ? [] : try text.split(separator: ",", omittingEmptySubsequences: false).map { try number(String($0)) }
    }

    private func normal(_ s: String) -> String { s.replacingOccurrences(of: "_", with: "").lowercased() }

    /// Replay one fixture file with the tolerance of the Java replay test.
    private func replay(_ file: String, float: Bool) throws -> Set<String> {
        let eps = float ? 0x1p-23 : 0x1p-52
        var failures: [String] = []
        var seen = Set<String>()
        var rows = 0
        for line in try readText("tests/fixtures/" + file).split(separator: "\n", omittingEmptySubsequences: false) {
            if line.hasPrefix("#") || line.hasPrefix("function") || line.allSatisfy(\.isWhitespace) { continue }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            let key = (float ? "f32:" : "f64:") + f[0]
            let id = "\(file) \(f[0]) case \(f[1])"
            guard let call = replayTable[key] else {
                failures.append("\(id): no replay call for \(key)")
                continue
            }
            seen.insert(f[0])
            rows += 1
            let when: When = f[2] == "begin" ? .begin : .end
            let args = try list(f[3])
            if f[4].hasPrefix("err:") {
                let tag = f[4].split(separator: ":", omittingEmptySubsequences: false).map(String.init)
                do {
                    _ = try call(args, when)
                    failures.append("\(id): expected error \(tag[1]), got a value")
                } catch let e as FiniteMathError {
                    if normal("\(e.kind)") != normal(tag[1]) {
                        failures.append("\(id): expected error \(tag[1]), got \(e.kind)")
                    } else if tag.count > 2, !e.field.isEmpty, normal(e.field) != normal(tag[2]) {
                        failures.append("\(id): expected input \(tag[2]), got \(e.field)")
                    }
                }
                continue
            }
            let expected = try list(f[4])
            let scale = try list(f[5])
            let k = try number(f[6])
            let got: [Double]
            do { got = try call(args, when) } catch {
                failures.append("\(id): unexpected \(error)")
                continue
            }
            if got.count != expected.count {
                failures.append("\(id): length \(got.count) differs from \(expected.count)")
                continue
            }
            for i in expected.indices {
                let s = scale.count == 1 ? scale[0] : scale[i]
                let tolerance = k * eps * s
                if !(abs(got[i] - expected[i]) <= tolerance) {
                    failures.append("\(id) element \(i): got \(got[i]), fixture \(expected[i]), tolerance \(tolerance)")
                }
            }
        }
        print("\(file): \(rows) rows replayed")
        XCTAssertGreaterThan(rows, 0, "\(file) has no rows")
        XCTAssertTrue(failures.isEmpty, "\(failures.count) replay failures:\n" + failures.prefix(30).joined(separator: "\n"))
        return seen
    }

    func testReplayDouble() throws {
        let seen = try replay("finite.tsv", float: false)
        XCTAssertGreaterThanOrEqual(seen.count, 40)
        try reportMissing(seen, label: "double")
    }

    func testReplayFloat() throws {
        let seen = try replay("finite_f32.tsv", float: true)
        XCTAssertGreaterThanOrEqual(seen.count, 40)
        try reportMissing(seen, label: "float")
    }

    /// A function with no replay data is named here with the reason. It is not a failure.
    private func reportMissing(_ seen: Set<String>, label: String) throws {
        let want = try headerFunctionNames().map { $0.replacingOccurrences(of: "rm_finite_", with: "") }
        for name in want where !name.hasSuffix("_f32") && !seen.contains(name) {
            print("no replay data (\(label)): \(name): the fixture files have no rows for it")
        }
    }
}
