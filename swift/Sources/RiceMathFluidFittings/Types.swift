// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidFittings

/// The namespace of the calls of the library.
public enum FluidFittings {
    /// The version text of the C library.
    public static var version: String {
        String(cString: rm_fluidfittings_version())
    }
}

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    /// An argument is not valid.
    case invalidInput = 1
    /// The result is not a finite value.
    case noValue = 2
    /// An iteration did not converge.
    case noConvergence = 3
    /// A pointer was null.
    case nullPointer = 4
    /// The core call panicked.
    case panic = 5
    /// An error that this version does not know.
    case unknownError = 6
}

/// The error that a call throws when the C library rejects an input.
public struct FluidFittingsError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C library.
    public let code: Int32
    /// The name of the argument that is wrong, or an empty text.
    public let field: String
    /// The place of that argument, from 0, or nil.
    public let argumentPosition: Int?
    /// The reason in words, or an empty text.
    public let reason: String

    /// The name of the kind that the C library gives for the status code.
    public var kindName: String {
        String(cString: rm_fluidfittings_error_kind_name(code))
    }

    /// The error in one line.
    public var description: String {
        "\(kindName): \(field) \(reason)"
    }
}

/// The kind of flow meter.
public enum Meter: Int32, Sendable {
    /// Orifice plate with corner taps.
    case orificeCorner = 0
    /// Orifice plate with flange taps.
    case orificeFlange = 1
    /// Orifice plate with D and D/2 taps.
    case orificeDAndHalfD = 2
    /// ISA 1932 nozzle.
    case isa1932Nozzle = 3
    /// Long radius nozzle.
    case longRadiusNozzle = 4
    /// Venturi nozzle.
    case venturiNozzle = 5
}

/// Where the pressure taps of an orifice plate are.
public enum Taps: Int32, Sendable {
    /// Corner taps.
    case corner = 0
    /// Flange taps.
    case flange = 1
    /// D and D/2 taps.
    case dAndHalfD = 2
}

/// The kind of a note of a successful result.
public enum NoteKind: Int32, Sendable {
    /// An input is near a limit of its range.
    case nearLimit = 1
    /// The library gives no value for the output.
    case unavailable = 2
    /// A note that this version does not know.
    case unknown = 0
}

/// A note of a successful result.
public struct Note: Sendable, Equatable {
    /// The kind of the note.
    public let kind: NoteKind
    /// The place of the input that the note is about, from 0, or nil.
    public let inputPosition: Int?
    /// The text of the note.
    public let text: String
}

/// A value with its standard deviation.
public struct Measured: Sendable, Equatable {
    /// The value.
    public var value: Double
    /// The standard deviation: finite and not negative; 0 for an exact value.
    public var stdDev: Double

    /// Make a value with its standard deviation.
    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    /// Make an exact value, with a standard deviation of 0.
    public static func exact(_ value: Double) -> Measured {
        Measured(value)
    }
}

/// A value with its standard deviation, in single precision.
public struct MeasuredF32: Sendable, Equatable {
    /// The value.
    public var value: Float
    /// The standard deviation: finite and not negative; 0 for an exact value.
    public var stdDev: Float

    /// Make a value with its standard deviation.
    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    /// Make an exact value, with a standard deviation of 0.
    public static func exact(_ value: Float) -> MeasuredF32 {
        MeasuredF32(value)
    }
}

/// The result of a call with measured inputs.
public struct MeasuredResult: Sendable, Equatable {
    /// The value; NaN when the output is not available.
    public let value: Double
    /// The standard deviation; NaN when the output is not available.
    public let stdDev: Double
    /// The note of the result, or nil when there is nothing to report.
    public let note: Note?
    /// False when the library gives no value for the output.
    public var isAvailable: Bool { note?.kind != .unavailable }
}

/// The result of a call with measured inputs, in single precision.
public struct MeasuredResultF32: Sendable, Equatable {
    /// The value; NaN when the output is not available.
    public let value: Float
    /// The standard deviation; NaN when the output is not available.
    public let stdDev: Float
    /// The note of the result, or nil when there is nothing to report.
    public let note: Note?
    /// False when the library gives no value for the output.
    public var isAvailable: Bool { note?.kind != .unavailable }
}

/// The result of a propagation with a correlation matrix.
public struct Propagation: Sendable, Equatable {
    /// The value; NaN when the output is not available.
    public let value: Double
    /// The standard deviation; NaN when the output is not available.
    public let stdDev: Double
    /// The note of the result, or nil when there is nothing to report.
    public let note: Note?
    /// The gradient of the output for each input, in order.
    public let gradient: [Double]
    /// False when the library gives no value for the output.
    public var isAvailable: Bool { note?.kind != .unavailable }
}

typealias Detail = rm_fluidfittings_error_detail

func text<T>(_ field: inout T) -> String {
    withUnsafeBytes(of: &field) { raw in
        let bytes = raw.prefix { $0 != 0 }
        return String(decoding: bytes, as: UTF8.self)
    }
}

func makeError(_ status: Int32, _ detail: inout Detail) -> FluidFittingsError {
    let kind = ErrorKind(rawValue: rm_fluidfittings_error_kind(status)) ?? .unknownError
    let place = Int(status) >> 8
    return FluidFittingsError(
        kind: kind,
        code: status,
        field: text(&detail.field),
        argumentPosition: place > 0 ? place - 1 : nil,
        reason: text(&detail.reason)
    )
}

func inputError(_ field: String, _ reason: String) -> FluidFittingsError {
    FluidFittingsError(
        kind: .invalidInput, code: 1, field: field, argumentPosition: nil, reason: reason
    )
}

func makeNote(_ code: Int32) -> Note? {
    if code == 0 {
        return nil
    }
    let place = Int(code) >> 8
    return Note(
        kind: NoteKind(rawValue: code & 255) ?? .unknown,
        inputPosition: place > 0 ? place - 1 : nil,
        text: String(cString: rm_fluid_fittings_note_text(code))
    )
}

func call<T: FloatingPoint>(
    _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<Detail>) -> Int32
) throws -> T {
    var out = T.zero
    var detail = Detail()
    let status = body(&out, &detail)
    if status != 0 {
        throw makeError(status, &detail)
    }
    return out
}

func callMeasured(
    _ body: (UnsafeMutablePointer<rm_measured_out>, UnsafeMutablePointer<Detail>) -> Int32
) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = Detail()
    let status = body(&out, &detail)
    if status != 0 {
        throw makeError(status, &detail)
    }
    return MeasuredResult(value: out.value, stdDev: out.std_dev, note: makeNote(out.note))
}

func callMeasuredF32(
    _ body: (UnsafeMutablePointer<rm_measured_out_f32>, UnsafeMutablePointer<Detail>) -> Int32
) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = Detail()
    let status = body(&out, &detail)
    if status != 0 {
        throw makeError(status, &detail)
    }
    return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: makeNote(out.note))
}

extension Measured {
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

extension MeasuredF32 {
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

typealias PropagateBody = (
    UnsafePointer<Double>, UnsafePointer<Double>, UnsafePointer<Double>?,
    UnsafeMutablePointer<Double>, UnsafeMutablePointer<Double>, UnsafeMutablePointer<Int32>,
    UnsafeMutablePointer<Double>, UnsafeMutablePointer<Detail>
) -> Int32

func withOptional<R>(
    _ array: [Double]?, _ body: (UnsafePointer<Double>?) -> R
) -> R {
    guard let array else {
        return body(nil)
    }
    return array.withUnsafeBufferPointer { body($0.baseAddress) }
}

func propagate(
    inputs count: Int, value: [Double], stdDev: [Double], corr: [Double]?,
    _ body: PropagateBody
) throws -> Propagation {
    if value.count != count {
        throw inputError("value", "expected \(count) values")
    }
    if stdDev.count != count {
        throw inputError("std_dev", "expected \(count) standard deviations")
    }
    if let corr, corr.count != count * count {
        throw inputError("corr", "expected \(count * count) numbers, row by row")
    }
    var outValue = 0.0
    var outStd = 0.0
    var outNote: Int32 = 0
    var gradient = [Double](repeating: 0, count: count)
    var detail = Detail()
    let status = value.withUnsafeBufferPointer { v in
        stdDev.withUnsafeBufferPointer { s in
            withOptional(corr) { c in
                gradient.withUnsafeMutableBufferPointer { g in
                    body(
                        v.baseAddress!, s.baseAddress!, c, &outValue, &outStd, &outNote,
                        g.baseAddress!, &detail
                    )
                }
            }
        }
    }
    if status != 0 {
        throw makeError(status, &detail)
    }
    return Propagation(
        value: outValue, stdDev: outStd, note: makeNote(outNote), gradient: gradient
    )
}
