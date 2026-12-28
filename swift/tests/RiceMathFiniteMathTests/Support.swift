import Foundation

@testable import RiceMathFiniteMath

/// The root of the repository, found from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

struct TestFileError: Error, CustomStringConvertible {
    let description: String
}

/// Read a text file of the repository. A missing file is an error, not a skip.
func readText(_ relative: String) throws -> String {
    let url = repositoryRoot.appendingPathComponent(relative)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        throw TestFileError(description: "cannot read \(url.path)")
    }
    return text
}

/// The C function names of the two headers, read when the test runs.
func headerFunctionNames() throws -> [String] {
    var names: [String] = []
    let pattern = "^(?:int32_t |const char \\*)(rm_finite_\\w+)\\("
    let regex = try NSRegularExpression(pattern: pattern, options: [.anchorsMatchLines])
    for file in ["ricemath_finite_math.h", "ricemath_finite_math_uncertain.h"] {
        let text = try readText("capi/include/" + file)
        let range = NSRange(text.startIndex..., in: text)
        for match in regex.matches(in: text, range: range) {
            if let r = Range(match.range(at: 1), in: text) { names.append(String(text[r])) }
        }
    }
    return names
}

func sl(_ a: [Double], _ from: Int, _ len: Int) -> [Double] {
    let lo = min(max(from, 0), a.count)
    let hi = min(max(from + len, lo), a.count)
    return Array(a[lo..<hi])
}

func fl(_ a: [Double]) -> [Float] { a.map { Float($0) } }

/// A whole number input of the fixtures. Bad values go to the library as they are.
func u32(_ x: Double) -> UInt32 {
    if x.isNaN || x < 0 { return 0 }
    if x > Double(UInt32.max) { return UInt32.max }
    return UInt32(x)
}

func rec(_ p: [Period], _ number: Int) -> [Double] {
    let r = p[number - 1]
    return [r.payment, r.interest, r.principal, r.balance]
}

func rec(_ p: [PeriodF32], _ number: Int) -> [Double] {
    let r = p[number - 1]
    return [Double(r.payment), Double(r.interest), Double(r.principal), Double(r.balance)]
}
