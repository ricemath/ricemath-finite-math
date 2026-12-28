import CRiceMathFiniteMath

/// The kind of an error. The numbers are the kinds of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case lengthMismatch = 2
    case singular = 3
    case noValue = 4
    case noSolution = 5
    case nullPointer = 6
    case panic = 7
    case unknownError = 8
    case invalidStdDev = 16
}

/// The error that a function throws when the library rejects an input.
public struct FiniteMathError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The name of the input that the library names, or an empty text.
    public let field: String
    /// A short text.
    public let reason: String
    /// The place of the argument in the call of the C function, or -1.
    public let position: Int
    /// The name of the Swift function that failed.
    public let function: String

    /// The error text.
    public var description: String {
        "\(function): \(kind) \(field): \(reason)"
    }

    init(status: Int32, detail: rm_finite_error_detail, function: String) {
        // The C library gives the kind and the status name; the Swift code keeps no table.
        let number = rm_finite_error_kind(status)
        self.kind = ErrorKind(rawValue: number) ?? .unknownError
        self.field = FiniteMathError.text(detail.field)
        var reason = FiniteMathError.text(detail.reason)
        if reason.isEmpty {
            reason = String(cString: rm_finite_status_name(status))
        }
        self.reason = reason
        self.position = status >= 256 ? Int(status >> 8) - 1 : -1
        self.function = function
    }

    init(kind: ErrorKind, field: String, reason: String, function: String) {
        self.kind = kind
        self.field = field
        self.reason = reason
        self.position = -1
        self.function = function
    }

    static func length(_ field: String, expected: Int, found: Int, function: String) -> Self {
        Self(
            kind: .lengthMismatch, field: field,
            reason: "expected \(expected) values, found \(found)", function: function)
    }

    static func invalid(_ field: String, function: String) -> Self {
        Self(kind: .invalidInput, field: field, reason: "must not be negative", function: function)
    }

    private static func text<T>(_ tuple: T) -> String {
        withUnsafeBytes(of: tuple) { raw in
            let bytes = raw.prefix { $0 != 0 }
            return String(decoding: bytes, as: UTF8.self)
        }
    }

    /// The name of the kind in the C library.
    public var kindName: String {
        String(cString: rm_finite_error_kind_name(kind.rawValue))
    }
}
