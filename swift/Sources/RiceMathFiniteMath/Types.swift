import CRiceMathFiniteMath

/// When a payment falls in its period.
public enum When: Int32, Sendable {
    /// The payment is at the end of the period.
    case end = 0
    /// The payment is at the start of the period.
    case begin = 1
}

/// The functions of the library are static functions of this type.
public enum FiniteMath {
    /// The version text of the C library.
    public static func version() -> String {
        String(cString: rm_finite_version())
    }
}

/// A number with its standard deviation (double precision).
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }

    /// An exact input: its standard deviation is 0.
    public static func exact(_ value: Double) -> Self {
        Self(value: value, stdDev: 0)
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A number with its standard deviation (single precision).
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float

    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }

    /// An exact input: its standard deviation is 0.
    public static func exact(_ value: Float) -> Self {
        Self(value: value, stdDev: 0)
    }

    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// The text of a note of the C library.
func noteText(_ note: Int32) -> String {
    String(cString: rm_finite_math_note_text(note))
}

/// The result of a call with measured inputs (double precision).
public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    /// 0 when there is nothing to report. Read it after every call.
    public let note: Int32
    /// The text of the note.
    public var noteText: String { RiceMathFiniteMath.noteText(note) }
}

/// The result of a call with measured inputs (single precision).
public struct MeasuredResultF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    /// 0 when there is nothing to report. Read it after every call.
    public let note: Int32
    /// The text of the note.
    public var noteText: String { RiceMathFiniteMath.noteText(note) }
}

/// The result of a propagation call (double precision).
public struct Propagated: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Int32
    /// The partial derivatives, in the order of the inputs.
    public let gradient: [Double]
    /// The text of the note.
    public var noteText: String { RiceMathFiniteMath.noteText(note) }
}

/// The result of a propagation call (single precision).
public struct PropagatedF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Int32
    /// The partial derivatives, in the order of the inputs.
    public let gradient: [Float]
    /// The text of the note.
    public var noteText: String { RiceMathFiniteMath.noteText(note) }
}

/// One line of a loan table (double precision).
public struct Period: Sendable, Equatable {
    public let number: UInt32
    public let payment: Double
    public let interest: Double
    public let principal: Double
    public let balance: Double

    init(_ c: rm_finite_period) {
        number = c.number
        payment = c.payment
        interest = c.interest
        principal = c.principal
        balance = c.balance
    }
}

/// One line of a loan table (single precision).
public struct PeriodF32: Sendable, Equatable {
    public let number: UInt32
    public let payment: Float
    public let interest: Float
    public let principal: Float
    public let balance: Float

    init(_ c: rm_finite_period_f32) {
        number = c.number
        payment = c.payment
        interest = c.interest
        principal = c.principal
        balance = c.balance
    }
}

/// The price of a bond: dirty price, accrued interest and clean price.
public struct BondPrice<Value: Sendable & Equatable>: Sendable, Equatable {
    public let dirty: Value
    public let accrued: Value
    public let clean: Value
}

/// The duration numbers of a bond.
public struct BondDuration<Value: Sendable & Equatable>: Sendable, Equatable {
    public let macaulay: Value
    public let modified: Value
    public let convexity: Value
    /// The price change for 1 basis point.
    public let priceChange: Value
}
