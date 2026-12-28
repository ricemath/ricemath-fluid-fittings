"""Write the Swift wrapper files and the function table of swift/README.md.

The wrappers come from the two C headers of the C library. Run with --check to
compare the files on disk with the output without writing.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INCLUDE = ROOT / "capi/include"
PLAIN_H = INCLUDE / "ricemath_fluidfittings.h"
UNCERTAIN_H = INCLUDE / "ricemath_fluid_fittings_uncertain.h"
OUT = ROOT / "swift/Sources/RiceMathFluidFittings"
TABLE = ROOT / "swift/tests/RiceMathFluidFittingsTests/ReplayTable.swift"
README = ROOT / "swift/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
START = "<!-- functions:start -->"
END = "<!-- functions:end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n\n"
IMPORTS = "import CRiceMathFluidFittings\n\n"
SWIFT_TYPES = {"double": "Double", "float": "Float", "meter": "Meter", "taps": "Taps"}
ENUM_PARAMS = {"meter", "taps"}
DECL = re.compile(r"^int32_t (rm_fluid_?fittings_\w+)\(([^)]*)\);", re.MULTILINE)
MACRO = re.compile(r"^RM_FF_PROPAGATE\((\w+)\);", re.MULTILINE)
DOC = re.compile(r"^/\* ([^*\n]*?) \*/\n(?=int32_t)", re.MULTILINE)

TYPES_SWIFT = """\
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
        "\\(kindName): \\(field) \\(reason)"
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
        throw inputError("value", "expected \\(count) values")
    }
    if stdDev.count != count {
        throw inputError("std_dev", "expected \\(count) standard deviations")
    }
    if let corr, corr.count != count * count {
        throw inputError("corr", "expected \\(count * count) numbers, row by row")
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
"""


@dataclass
class Func:
    """One function of a header: the C name, the arguments before out and the form."""

    c_name: str
    base: str
    params: list[tuple[str, str]]
    form: str
    doc: str = ""


@dataclass
class Group:
    """The forms of one function: plain, single precision, measured, propagation."""

    base: str
    forms: dict[str, Func] = field(default_factory=dict)


def camel(name: str) -> str:
    """Turn a snake case name into a lower camel case name."""
    head, *rest = name.split("_")
    return head + "".join(x[:1].upper() + x[1:] for x in rest)


def split_params(text: str) -> list[tuple[str, str]]:
    """Read the C parameters before out and detail as pairs of type and name."""
    pairs = []
    for part in text.split(","):
        words = part.replace("*", " * ").split()
        if words[-1] == "detail":
            continue
        pairs.append((" ".join(words[:-1]), words[-1]))
    return pairs


def form_of(c_name: str) -> tuple[str, str]:
    """Return the base name and the form of a C function name."""
    if c_name.startswith("rm_fluid_fittings_"):
        base = c_name.removeprefix("rm_fluid_fittings_").removesuffix("_u")
        if base.endswith("_f32"):
            return base.removesuffix("_f32"), "measured32"
        return base, "measured"
    base = c_name.removeprefix("rm_fluidfittings_")
    if base.endswith("_propagate"):
        return base.removesuffix("_propagate"), "propagate"
    if base.endswith("_f32"):
        return base.removesuffix("_f32"), "plain32"
    return base, "plain"


def read_functions() -> dict[str, Group]:
    """Read the status functions of both headers, grouped by base name."""
    groups: dict[str, Group] = {}
    for path in (PLAIN_H, UNCERTAIN_H):
        text = path.read_text()
        docs = {m.end(): m.group(1) for m in DOC.finditer(text)}
        for found in DECL.finditer(text):
            params = split_params(found.group(2))
            propagate = found.group(1).endswith("_propagate")
            if not propagate and not any(n == "out" for _, n in params):
                continue
            base, form = form_of(found.group(1))
            doc = docs.get(found.start(), "")
            group = groups.setdefault(base, Group(base))
            group.forms[form] = Func(found.group(1), base, params, form, doc)
        for found in MACRO.finditer(text):
            name = f"rm_fluidfittings_{found.group(1)}_propagate"
            group = groups.setdefault(found.group(1), Group(found.group(1)))
            group.forms["propagate"] = Func(name, found.group(1), [], "propagate")
    return groups


def swift_params(func: Func, kind: str) -> list[tuple[str, str]]:
    """Return the Swift names and types of the real inputs of a function."""
    out = []
    for ctype, name in func.params:
        if ctype.startswith("rm_measured") or "*" in ctype or name == "out":
            continue
        swift = SWIFT_TYPES[name] if name in ENUM_PARAMS else SWIFT_TYPES[ctype]
        if kind == "float" and swift == "Double":
            swift = "Float"
        out.append((camel(name), swift))
    return out


def real_inputs(group: Group) -> list[tuple[str, str]]:
    """Return the real inputs of a function as pairs of C name and Swift name."""
    func = group.forms.get("plain") or group.forms["plain32"]
    return [
        (name, camel(name))
        for ctype, name in func.params
        if name not in ENUM_PARAMS and "*" not in ctype
    ]


def doc_lines(text: str) -> str:
    """Write a Swift doc comment from the one-line doc of a header."""
    return f"    /// {text[:1].upper() + text[1:]}\n" if text else ""


def render_plain(group: Group) -> str:
    """Write the Double and Float calls of one function."""
    parts = []
    for form, kind in (("plain", "double"), ("plain32", "float")):
        func = group.forms.get(form)
        if func is None:
            continue
        params = swift_params(func, kind)
        name = camel(group.base)
        if not params and kind == "float":
            name += "F32"
        sig = ", ".join(f"{n}: {t}" for n, t in params)
        args = ", ".join(
            f"{n}.rawValue" if t in {"Meter", "Taps"} else n for n, t in params
        )
        args = f"{args}, " if args else ""
        result = "Float" if kind == "float" else "Double"
        doc = group.forms["plain"].doc
        parts.append(
            doc_lines(doc + (" In single precision." if kind == "float" else ""))
            + f"    public static func {name}({sig}) throws -> {result} {{\n"
            + f"        try call {{ {func.c_name}({args}$0, $1) }}\n"
            + "    }\n"
        )
    return "\n".join(parts)


def render_measured(group: Group) -> str:
    """Write the Measured calls of one function."""
    parts = []
    for form, kind, helper in (
        ("measured", "Measured", "callMeasured"),
        ("measured32", "MeasuredF32", "callMeasuredF32"),
    ):
        func = group.forms.get(form)
        if func is None:
            continue
        params = [
            (camel(n), kind if t.startswith("rm_measured") else SWIFT_TYPES[n])
            for t, n in func.params
            if "*" not in t
        ]
        sig = ", ".join(f"{n}: {t}" for n, t in params)
        args = ", ".join(
            f"{n}.rawValue" if t in {"Meter", "Taps"} else f"{n}.c" for n, t in params
        )
        result = kind.replace("Measured", "MeasuredResult")
        doc = group.forms["plain"].doc if "plain" in group.forms else ""
        parts.append(
            doc_lines(doc)
            + f"    public static func {camel(group.base)}({sig}) throws -> {result} {{\n"
            + f"        try {helper} {{ {func.c_name}({args}, $0, $1) }}\n"
            + "    }\n"
        )
    return "\n".join(parts)


def render_propagate(group: Group) -> str:
    """Write the correlated propagation call of one function."""
    func = group.forms["propagate"]
    before = [n for t, n in func.params if n in ENUM_PARAMS and t == "int32_t"]
    inputs = len(real_inputs(group))
    names = {"meter": "Meter", "taps": "Taps"}
    lead = ", ".join(f"{n}: {names[n]}" for n in before)
    lead = f"{lead}, " if lead else ""
    call_args = "$0, $1, $2, $3, $4, $5, $6, $7"
    if "meter" in before:
        call_args = f"meter.rawValue, {call_args}"
    if "taps" in before:
        call_args = "$0, $1, taps.rawValue, $2, $3, $4, $5, $6, $7"
    doc = group.forms["plain"].doc if "plain" in group.forms else ""
    return (
        doc_lines(doc and f"{doc} Correlated propagation.")
        + f"    public static func {camel(group.base)}Propagate({lead}value: [Double], "
        + "stdDev: [Double], corr: [Double]? = nil) throws -> Propagation {\n"
        + f"        try propagate(inputs: {inputs}, value: value, stdDev: stdDev, corr: corr) {{\n"
        + f"            {func.c_name}({call_args})\n"
        + "        }\n    }\n"
    )


def replay_entry(group: Group, kind: str) -> str | None:
    """Write one line of the replay table, or None when the form does not exist."""
    func = group.forms.get("plain32" if kind == "float" else "plain")
    if func is None:
        return None
    params = swift_params(func, kind)
    name = camel(group.base) + ("F32" if kind == "float" and not params else "")
    args = []
    for index, (pname, ptype) in enumerate(params):
        if ptype in {"Meter", "Taps"}:
            args.append(f"{pname}: try replay{ptype}(a[{index}])")
        elif kind == "float":
            args.append(f"{pname}: Float(a[{index}])")
        else:
            args.append(f"{pname}: a[{index}]")
    call = f"FluidFittings.{name}({', '.join(args)})"
    body = f"Double(try {call})" if kind == "float" else f"try {call}"
    return (
        f'        "{group.base}": Entry(arity: {len(params)}) {{ a in {body} }},\n'
    )


def render_table(groups: list[Group]) -> str:
    """Write the replay table of the tests."""
    head = (
        HEADER
        + "import RiceMathFluidFittings\n\n"
        + "struct Entry: Sendable {\n    let arity: Int\n"
        + "    let call: @Sendable ([Double]) throws -> Double\n\n"
        + "    init(arity: Int, call: @escaping @Sendable ([Double]) throws -> Double) {\n"
        + "        self.arity = arity\n        self.call = call\n    }\n}\n\n"
        + "struct ReplayError: Error {\n    let text: String\n}\n\n"
        + "func replayMeter(_ x: Double) throws -> Meter {\n"
        + "    guard let meter = Meter(rawValue: Int32(x)) else {\n"
        + '        throw ReplayError(text: "no meter \\(x)")\n    }\n    return meter\n}\n\n'
        + "func replayTaps(_ x: Double) throws -> Taps {\n"
        + "    guard let taps = Taps(rawValue: Int32(x)) else {\n"
        + '        throw ReplayError(text: "no taps \\(x)")\n    }\n    return taps\n}\n\n'
    )
    tables = []
    for title, kind in (("replayDouble", "double"), ("replayFloat", "float")):
        rows = [replay_entry(g, kind) for g in groups]
        body = "".join(r for r in rows if r)
        tables.append(f"let {title}: [String: Entry] = [\n{body}]\n")
    return head + "\n".join(tables)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def doc_sections() -> dict[str, str]:
    """Map the normalised name of each function to its section of functions.md."""
    out: dict[str, str] = {}
    name = ""
    buf: list[str] = []
    for line in (*FUNCTIONS_MD.read_text().splitlines(), "### end"):
        head = re.match(r"###? (\w+)", line)
        if head and line.startswith("###"):
            if name:
                out.setdefault(name, "\n".join(buf))
            name, buf = norm(head.group(1)), []
        else:
            buf.append(line)
    return out


def field_of(section: str, label: str) -> str:
    """Return the text after a bold label, up to the next blank line or label."""
    found = re.search(rf"\*\*{label}:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", section, re.DOTALL)
    return " ".join(found.group(1).split()) if found else ""


def input_cells(section: str) -> str:
    """Write the inputs with units for a table cell."""
    found = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n?)+)", section + "\n")
    if not found:
        return "none"
    cells = []
    for line in found.group(1).splitlines():
        part = re.match(r"- `(\w+)` \(([^)]*)\)", line)
        if part and part.group(1) not in ENUM_PARAMS:
            cells.append(f"`{part.group(1)}` ({part.group(2)})")
    return ", ".join(cells) or "none"


def page_block(groups: list[Group]) -> str:
    """Write the function tables and the function sections of the page."""
    sections = doc_sections()
    rows = ["| Function | Inputs with units | Result with unit |", "|---|---|---|"]
    corr = ["| Function | Inputs with units | Result |", "|---|---|---|"]
    parts = []
    for group in groups:
        name = camel(group.base)
        sec = sections.get(norm(group.base), "")
        result = field_of(sec, "Result").replace("|", "\\|") or "a number"
        flavours = ["Double"]
        if "plain32" in group.forms:
            flavours.append("Float")
        if "measured" in group.forms:
            flavours.append("Measured")
        cells = input_cells(sec)
        rows.append(f"| `{name}` ({', '.join(flavours)}) | {cells} | {result} |")
        if "propagate" in group.forms:
            corr.append(
                f"| `{name}Propagate` | {cells} | `Propagation`: value, standard deviation,"
                " note and gradient |"
            )
        words = field_of(sec, "In plain words") or "Calls the C function of the same name."
        parts.append(f"### {name}\n\n**In plain words:** {words}\n")
    return "\n".join(rows) + "\n\n" + "\n".join(corr) + "\n\n" + "\n".join(parts)


def outputs() -> dict[Path, str]:
    """Make the text of every generated file."""
    groups = [g for g in read_functions().values() if "plain" in g.forms]
    plain = "\n".join(render_plain(g) for g in groups)
    measured = "\n".join(render_measured(g) for g in groups if "measured" in g.forms)
    props = "\n".join(render_propagate(g) for g in groups if "propagate" in g.forms)
    files = {
        OUT / "Types.swift": HEADER + IMPORTS + TYPES_SWIFT,
        OUT / "FluidFittings.swift": HEADER + IMPORTS + f"extension FluidFittings {{\n{plain}}}\n",
        OUT / "Measured.swift": HEADER + IMPORTS + f"extension FluidFittings {{\n{measured}}}\n",
        OUT / "Propagate.swift": HEADER + IMPORTS + f"extension FluidFittings {{\n{props}}}\n",
        TABLE: render_table(groups),
    }
    page = README.read_text()
    head, _, rest = page.partition(START)
    _, _, tail = rest.partition(END)
    files[README] = head + START + "\n\n" + page_block(groups) + "\n" + END + tail
    return files


def main() -> int:
    """Write the files, or compare them when --check is given."""
    check = "--check" in sys.argv[1:]
    bad = 0
    for path, text in outputs().items():
        old = path.read_text() if path.is_file() else None
        if old == text:
            continue
        if check:
            print(f"gen_swift: {path.relative_to(ROOT)} differs; run tools/gen_swift.py")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main())
