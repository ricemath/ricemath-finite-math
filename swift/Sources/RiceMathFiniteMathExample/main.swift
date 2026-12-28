import Foundation
import RiceMathFiniteMath

func money(_ x: Double) -> String {
    String(format: "%.2f", x)
}

do {
    // A loan of 200000 at 6 % a year, paid every month for 30 years.
    let rate = 0.06 / 12
    let payment = try FiniteMath.pmt(rate: rate, nper: 360, pv: 200000, fv: 0)
    print("Monthly payment: " + money(payment))

    let table = try FiniteMath.schedule(rate: rate, nper: 360, principal: 200000)
    let first = table[0]
    print(
        "Payment 1: interest " + money(first.interest) + ", principal " + money(first.principal)
            + ", balance " + money(first.balance))

    let measured = try FiniteMath.pmt(
        rate: Measured(value: rate, stdDev: 0.0002), nper: .exact(360),
        pv: Measured(value: 200000, stdDev: 1000), fv: .exact(0))
    print("Measured payment: " + money(measured.value) + " +/- " + money(measured.stdDev))
    print("Note: \(measured.note)")
} catch {
    print("Unexpected error: \(error)")
}

do {
    _ = try FiniteMath.pmt(rate: -1, nper: 360, pv: 200000, fv: 0)
} catch let error as FiniteMathError {
    print("Error kind: \(error.kind)")
    print("Input: \(error.field)")
    print("Reason: \(error.reason)")
} catch {
    print("Unexpected error: \(error)")
}
