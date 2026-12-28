import Foundation
import XCTest

@testable import RiceMathFiniteMath

private final class Collected: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [Double] = []

    func add(_ value: Double) {
        lock.lock()
        items.append(value)
        lock.unlock()
    }

    var all: [Double] {
        lock.lock()
        defer { lock.unlock() }
        return items
    }
}

final class ThreadTests: XCTestCase {
    private func work(_ seed: Double) -> Double {
        var sum = 0.0
        for i in 0..<2000 {
            let rate = 0.001 + seed * 0.0001 + Double(i % 7) * 0.0001
            sum += (try? FiniteMath.fv(rate: rate, nper: 12, pmt: -100, pv: 0)) ?? .nan
        }
        return sum
    }

    func testFourThreadsGiveTheSerialResult() {
        let serial = (0..<4).map { work(Double($0)) }
        let collected = Collected()
        let group = DispatchGroup()
        for t in 0..<4 {
            group.enter()
            let thread = Thread {
                let value = self.work(Double(t))
                collected.add(value + Double(t) * 1e9)
                group.leave()
            }
            thread.start()
        }
        group.wait()
        let got = collected.all.map { $0 }
        XCTAssertEqual(got.count, 4)
        let expected = serial.enumerated().map { $0.element + Double($0.offset) * 1e9 }
        XCTAssertEqual(got.sorted(), expected.sorted())
    }
}
