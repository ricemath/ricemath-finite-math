import XCTest

@testable import RiceMathFiniteMath

final class ErrorsTests: XCTestCase {
    private func kind(_ body: () throws -> Void) -> FiniteMathError? {
        do { try body() } catch let e as FiniteMathError { return e } catch { return nil }
        return nil
    }

    func testInvalidInputNamesTheField() throws {
        let e = kind { _ = try FiniteMath.pmt(rate: -1, nper: 360, pv: 200000, fv: 0) }
        XCTAssertEqual(e?.kind, .invalidInput)
        XCTAssertEqual(e?.field, "rate")
        XCTAssertFalse(e?.reason.isEmpty ?? true)
        XCTAssertEqual(e?.function, "pmt")
    }

    func testLengthMismatchBeforeTheCall() {
        let e = kind { _ = try FiniteMath.determinant(n: 2, a: [1, 2, 3]) }
        XCTAssertEqual(e?.kind, .lengthMismatch)
        XCTAssertEqual(e?.field, "a")
    }

    func testNegativeDimensionIsInvalid() {
        let e = kind { _ = try FiniteMath.determinant(n: -1, a: []) }
        XCTAssertEqual(e?.kind, .invalidInput)
    }

    func testSingularMatrix() {
        let e = kind { _ = try FiniteMath.inverse(n: 2, a: [1, 2, 2, 4]) }
        XCTAssertEqual(e?.kind, .singular)
        XCTAssertFalse(e?.kindName.isEmpty ?? true)
    }

    func testErrorStopsOnlyTheCall() throws {
        _ = kind { _ = try FiniteMath.fv(rate: -1, nper: 1, pmt: 0, pv: 0) }
        let value = try FiniteMath.fv(rate: 0, nper: 12, pmt: -100, pv: 0)
        XCTAssertEqual(value, 1200)
    }

    func testBadStdDevIsRejected() {
        let bad = Measured(value: 0.05, stdDev: -1)
        let e = kind {
            _ = try FiniteMath.fv(
                rate: bad, nper: .exact(10), pmt: .exact(-100), pv: .exact(0))
        }
        XCTAssertEqual(e?.kind, .invalidStdDev)
    }

    func testMeasuredValueHasTheBitsOfThePlainCall() throws {
        let plain = try FiniteMath.pmt(rate: 0.005, nper: 360, pv: 200000, fv: 0)
        let measured = try FiniteMath.pmt(
            rate: Measured(value: 0.005, stdDev: 0.0002), nper: .exact(360),
            pv: Measured(value: 200000, stdDev: 1000), fv: .exact(0))
        XCTAssertEqual(measured.value.bitPattern, plain.bitPattern)
        XCTAssertGreaterThan(measured.stdDev, 0)
        XCTAssertEqual(measured.note, 0)
        XCTAssertEqual(measured.noteText.isEmpty, false)
    }

    func testPropagateKeepsThePlainValue() throws {
        let plain = try FiniteMath.fv(rate: 0.01, nper: 12, pmt: -100, pv: 0)
        let r = try FiniteMath.fvPropagate(
            values: [0.01, 12, -100, 0], stdDevs: [0.001, 0, 1, 0], when: .end)
        XCTAssertEqual(r.value.bitPattern, plain.bitPattern)
        XCTAssertEqual(r.gradient.count, 4)
        let bad = kind {
            _ = try FiniteMath.fvPropagate(values: [0.01, 12, -100, 0], stdDevs: [0, 0], when: .end)
        }
        XCTAssertEqual(bad?.kind, .lengthMismatch)
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(FiniteMath.version().isEmpty)
    }
}
