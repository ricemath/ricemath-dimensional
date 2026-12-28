import CRiceMathDimensional

/// The kind of an error that the library reports.
public enum ErrorKind: Int32, Sendable, Equatable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
    case badStdDev = 6
    case badCorrelation = 7
    case unavailable = 8
    case other = 0
}

/// The error that a call throws when the library rejects the call.
public struct DimensionalError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The name of the input that caused the error, or an empty text.
    public let field: String
    /// The reason in plain words.
    public let reason: String
    /// The zero-based position of the input, or nil.
    public let position: Int?
    /// The code of the C library.
    public let code: Int32

    public var description: String {
        "\(kind) at \(field): \(reason)"
    }
}

/// The kind of a note on a result with a standard deviation.
public enum NoteKind: Sendable, Equatable {
    case none
    case nearLimit
    case unavailable
    case unknown
}

/// A note on a result: no note, or a warning about one input.
public struct Note: Sendable, Equatable, CustomStringConvertible {
    /// The kind of the note.
    public let kind: NoteKind
    /// The zero-based position of the input that the note names, or nil.
    public let input: Int?
    /// The raw note code of the C library.
    public let code: Int32

    init(code: Int32) {
        self.code = code
        switch code % 256 {
        case 0: kind = .none
        case 1: kind = .nearLimit
        case 2: kind = .unavailable
        default: kind = .unknown
        }
        input = code >= 256 ? Int(code / 256) - 1 : nil
    }

    public var description: String {
        switch kind {
        case .none: return "none"
        case .nearLimit: return "near_limit at input \(input ?? -1)"
        case .unavailable: return "unavailable at input \(input ?? -1)"
        case .unknown: return "unknown"
        }
    }
}

/// A `Double` input with a standard deviation. Use 0 for an exact input.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A `Float` input with a standard deviation. Use 0 for an exact input.
public struct MeasuredFloat: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A `Double` result with its standard deviation and its note.
public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Note
    init(_ out: rm_measured_out) {
        value = out.value
        stdDev = out.std_dev
        note = Note(code: out.note)
    }
}

/// A `Float` result with its standard deviation and its note.
public struct MeasuredResultFloat: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Note
    init(_ out: rm_measured_out_f32) {
        value = out.value
        stdDev = out.std_dev
        note = Note(code: out.note)
    }
}

/// The result of a `...Propagate` call: value, standard deviation, note and the slopes.
public struct PropagationResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Note
    /// The partial derivatives with respect to each input, in the order of the inputs.
    public let gradient: [Double]
}

/// The seven base exponents of a dimension: M L T I Theta N J.
public struct DimensionVector: Sendable, Equatable {
    public var exponents: [Int32]
    public init(_ exponents: [Int32]) {
        precondition(exponents.count == 7, "a dimension has 7 exponents")
        self.exponents = exponents
    }
}

/// An exact fraction.
public struct Rational: Sendable, Equatable {
    public var num: Int64
    public var den: Int64
    public init(num: Int64, den: Int64) {
        self.num = num
        self.den = den
    }
}

/// One factor of a named number.
public struct Factor: Sendable, Equatable {
    public let name: String
    public let exponent: Int32
    public let dimension: DimensionVector
}

/// A named number of the catalog.
public struct NamedNumber: Sendable, Equatable {
    public let symbol: String
    public let name: String
    public let function: String
    public let definition: String
    public let denominator: Int32
    public let factors: [Factor]
}

/// The reduced matrix of a list of dimensions.
public struct Echelon: Sendable, Equatable {
    /// The rows, each with one fraction for each variable.
    public let entries: [[Rational]]
    public let pivots: [Int]
    public let rank: Int
    public let variables: Int
}

typealias Detail = rm_dimensional_error_detail

func text<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { bytes in
        String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: Detail) throws {
    if code == 0 { return }
    let kind = ErrorKind(rawValue: code % 256) ?? .other
    let place = Int(code / 256) - 1
    throw DimensionalError(
        kind: kind,
        field: text(detail.field),
        reason: text(detail.reason),
        position: place >= 0 ? place : nil,
        code: code
    )
}

func invalid(_ field: String, _ reason: String) -> DimensionalError {
    DimensionalError(
        kind: .invalidInput, field: field, reason: reason, position: nil,
        code: ErrorKind.invalidInput.rawValue)
}

func propagateCall(
    inputs: Int,
    values: [Double],
    stdDevs: [Double],
    correlation: [Double]?,
    _ body: (
        UnsafePointer<Double>, UnsafePointer<Double>, UnsafePointer<Double>?,
        UnsafeMutablePointer<Double>, UnsafeMutablePointer<Double>, UnsafeMutablePointer<Int32>,
        UnsafeMutablePointer<Double>, UnsafeMutablePointer<Detail>
    ) -> Int32
) throws -> PropagationResult {
    guard values.count == inputs else { throw invalid("value", "needs \(inputs) values") }
    guard stdDevs.count == inputs else { throw invalid("std_dev", "needs \(inputs) values") }
    if let c = correlation, c.count != inputs * inputs {
        throw invalid("corr", "needs \(inputs * inputs) values")
    }
    var value = 0.0
    var stdDev = 0.0
    var note: Int32 = 0
    var gradient = [Double](repeating: 0, count: inputs)
    var detail = Detail()
    let code: Int32
    if let c = correlation {
        code = body(values, stdDevs, c, &value, &stdDev, &note, &gradient, &detail)
    } else {
        code = body(values, stdDevs, nil, &value, &stdDev, &note, &gradient, &detail)
    }
    try check(code, detail)
    return PropagationResult(
        value: value, stdDev: stdDev, note: Note(code: note), gradient: gradient)
}
