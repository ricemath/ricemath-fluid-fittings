"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

The wrappers come from the public methods of the Java sources. Run with --check
to compare the files on disk with the output without writing.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
JAVA = ROOT / "java/src/main/java/com/ricemath/fluidfittings"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/fluidfittings/kotlin"
README = ROOT / "kotlin/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
START = "<!-- functions:start -->"
END = "<!-- functions:end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PACKAGE = "package com.ricemath.fluidfittings.kotlin\n\n"
KOTLIN_TYPES = {
    "double": "Double",
    "float": "Float",
    "String": "String",
    "double[]": "DoubleArray",
    "Measured": "Measured",
    "MeasuredResult": "MeasuredResult",
    "Meter": "Meter",
    "Taps": "Taps",
}
DEFAULTS = {
    ("Taps", "taps"): "Taps.CORNER",
    ("double", "epsilon"): "1.0",
    ("float", "epsilon"): "1.0f",
    ("Measured", "epsilon"): "Measured.exact(1.0)",
    ("double[]", "corr"): "null",
}
METHOD = re.compile(
    r"/\*\*(?P<doc>(?:(?!\*/).)*)\*/\s*(?:(?://[^\n]*\n|@\w+(?:\([^)]*\))?)\s*)*"
    r"public static (?P<ret>[\w\[\]]+) (?P<name>\w+)\((?P<params>[^)]*)\)",
    re.DOTALL,
)
TYPES_KT = """\
import com.ricemath.fluidfittings.ErrorKind as JavaErrorKind
import com.ricemath.fluidfittings.FluidFittingsException as JavaException
import com.ricemath.fluidfittings.Measured as JavaMeasured
import com.ricemath.fluidfittings.MeasuredResult as JavaMeasuredResult
import com.ricemath.fluidfittings.Meter as JavaMeter
import com.ricemath.fluidfittings.Taps as JavaTaps

/** The kind of an error of the library: INVALID_INPUT, NO_VALUE and others. */
typealias ErrorKind = JavaErrorKind

/** The error that a call throws when the C library rejects an input. It is unchecked. */
typealias FluidFittingsException = JavaException

/** The kind of flow meter. */
typealias Meter = JavaMeter

/** Where the pressure taps of an orifice plate are. */
typealias Taps = JavaTaps

/**
 * A value with its standard deviation.
 *
 * @property value the value
 * @property stdDev the standard deviation: finite and not negative; zero for an exact value
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    /** Makes the Java form of this value. It throws when the standard deviation is not valid. */
    internal fun toJava(): JavaMeasured = JavaMeasured(value, stdDev)

    companion object {
        /**
         * Makes an exact value, with a standard deviation of zero.
         *
         * @param value the value
         * @return the exact value
         */
        fun exact(value: Double): Measured = Measured(value, 0.0)
    }
}

/**
 * The result of a propagation.
 *
 * @property available false when the C library gives no value for the output
 * @property value the value, or null when the output is not available
 * @property stdDev the standard deviation, or null when the output is not available
 * @property gradients the gradient of the output for each input, in order
 * @property inputNames the names of the inputs, in order
 * @property warnings the notes of a successful result, for example `near_limit: angle`
 */
data class MeasuredResult(
    val available: Boolean,
    val value: Double?,
    val stdDev: Double?,
    val gradients: List<Double>,
    val inputNames: List<String>,
    val warnings: List<String>,
)

/** Reads the Java result into the Kotlin result. */
internal fun JavaMeasuredResult.toKotlin(): MeasuredResult {
    val ok = isAvailable()
    return MeasuredResult(
        available = ok,
        value = if (ok) value() else null,
        stdDev = if (ok) stdDev() else null,
        gradients = if (ok) gradients().toList() else emptyList(),
        inputNames = inputNames(),
        warnings = warnings(),
    )
}
"""


@dataclass
class Method:
    """A public static method of a Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    summary: str
    tags: list[tuple[str, str]] = field(default_factory=list)


def clean(text: str) -> str:
    """Turn Javadoc markup into plain text with backticks."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    return " ".join(text.split())


def parse_doc(doc: str) -> tuple[str, list[tuple[str, str]]]:
    """Split a Javadoc body into the summary and the tags."""
    lines = [re.sub(r"^\s*\* ?", "", x) for x in doc.strip().splitlines()]
    summary: list[str] = []
    tags: list[list[str]] = []
    for line in lines:
        if line.startswith("@"):
            tags.append([line])
        elif tags:
            tags[-1].append(line)
        else:
            summary.append(line)
    out = []
    for tag in tags:
        word, _, rest = " ".join(tag).partition(" ")
        out.append((word, clean(rest)))
    return clean(" ".join(summary)), out


def parse_methods(text: str) -> list[Method]:
    """Read the documented public static methods of a Java source."""
    methods = []
    for found in METHOD.finditer(text):
        params = []
        for part in found.group("params").split(","):
            if part.strip():
                kind, name = part.split()
                params.append((kind, name))
        summary, tags = parse_doc(found.group("doc"))
        methods.append(Method(found.group("name"), found.group("ret"), params, summary, tags))
    return methods


def kdoc(method: Method, indent: str) -> str:
    """Write the KDoc comment of a method."""
    lines = [method.summary, ""]
    lines.extend(f"@{word} {rest}" for word, rest in method.tags)
    body = "\n".join(f"{indent} * {x}".rstrip() for x in lines)
    return f"{indent}/**\n{body}\n{indent} */\n"


def render(method: Method, target: str) -> str:
    """Write one Kotlin function that calls the Java method."""
    params = []
    args = []
    for kind, name in method.params:
        default = DEFAULTS.get((kind, name))
        nullable = "?" if kind == "double[]" and name == "corr" else ""
        text = f"{name}: {KOTLIN_TYPES[kind]}{nullable}"
        params.append(text + (f" = {default}" if default else ""))
        args.append(f"{name}.toJava()" if kind == "Measured" else name)
    call = f"{target}.{method.name}({', '.join(args)})"
    if method.ret == "MeasuredResult":
        call += ".toKotlin()"
    sig = f"    fun {method.name}({', '.join(params)}): {KOTLIN_TYPES[method.ret]} =\n"
    return kdoc(method, "    ") + sig + f"        {call}\n"


def render_object(name: str, methods: list[Method], summary: str) -> str:
    """Write a Kotlin file with one object that wraps the methods."""
    imports = (
        f"import com.ricemath.fluidfittings.{name} as Java{name}\n\n"
    )
    body = "\n".join(render(m, f"Java{name}") for m in methods)
    return (
        HEADER + PACKAGE + imports + f"/** {summary} */\nobject {name} {{\n" + body + "}\n"
    )


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def doc_sections() -> dict[str, str]:
    """Map the normalised name of each function to its section of functions.md."""
    out: dict[str, str] = {}
    name = ""
    buf: list[str] = []
    for line in [*FUNCTIONS_MD.read_text().splitlines(), "### end"]:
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
        if part:
            cells.append(f"`{part.group(1)}` ({part.group(2)})")
    return ", ".join(cells) or "none"


def forms(name: str, has_float: bool) -> str:
    """Write the sentence about the forms of a function."""
    single = "entranceSharpF32" if name in ("entranceSharp", "exitNormal") else name
    text = f"`{name}` takes `Double` and returns `Double`."
    if has_float:
        text += f" `{single}` takes `Float` and returns `Float`."
    return text


def page_block(methods: list[Method]) -> str:
    """Write the function table and the function sections of the page."""
    sections = doc_sections()
    plain = [m for m in methods if m.ret == "double"]
    singles = {m.name for m in methods if m.ret == "float"}
    measured = {m.name for m in methods if m.ret == "MeasuredResult"}
    rows = ["| Function | Inputs with units | Result with unit |", "|---|---|---|"]
    parts = []
    for method in plain:
        name = method.name
        sec = sections.get(norm(name), "")
        result = field_of(sec, "Result").replace("|", "\\|")
        flavours = ["Double"]
        if name in singles or name + "F32" in singles:
            flavours.append("Float")
        if name in measured:
            flavours.append("Measured")
        rows.append(
            f"| `{name}` ({', '.join(flavours)}) | {input_cells(sec)} | {result or 'a number'} |"
        )
        words = field_of(sec, "In plain words") or "Calls the C function of the same name."
        parts.append(f"### {name}\n\n**In plain words:** {words}\n")
    return "\n".join(rows) + "\n\n" + "\n".join(parts)


def outputs() -> dict[Path, str]:
    """Make the text of every generated file."""
    main = parse_methods((JAVA / "FluidFittings.java").read_text())
    low = parse_methods((JAVA / "Uncertain.java").read_text())
    files = {
        OUT / "Types.kt": HEADER + PACKAGE + TYPES_KT,
        OUT / "FluidFittings.kt": render_object(
            "FluidFittings", main, "Loss coefficients, flow meters and valve ratings for pipe fittings."
        ),
        OUT / "Uncertain.kt": render_object(
            "Uncertain", low, "Lower-level propagation calls over arrays of inputs."
        ),
    }
    page = README.read_text()
    head, _, rest = page.partition(START)
    _, _, tail = rest.partition(END)
    files[README] = head + START + "\n\n" + page_block(main) + "\n" + END + tail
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
            print(f"gen_kotlin: {path.relative_to(ROOT)} differs; run tools/gen_kotlin.py")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main())
