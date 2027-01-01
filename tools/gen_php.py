"""Generate the PHP declarations, the wrapper class and the function table from the C headers."""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADERS = (
    "capi/include/ricemath_fluidfittings.h",
    "capi/include/ricemath_fluid_fittings_uncertain.h",
)
DECLARATIONS = "php/src/declarations.h"
WRAPPER = "php/src/FluidFittings.php"
README = "php/README.md"
BEGIN = "<!-- BEGIN generated functions: tools/gen_php.py -->"
END = "<!-- END generated functions -->"
WITHDRAWN_URL = "https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md"
PROTO = re.compile(r"^(int32_t|const char \*)\s*(rm_\w+)\((.*)\);$")
ENUM_NAMES = {"meter": "Meter", "taps": "Taps"}


@dataclass(frozen=True)
class Func:
    """One C function: its name, form, base name, return type, parameters and comment."""

    cname: str
    form: str
    base: str
    ret: str
    params: tuple[tuple[str, str], ...]
    doc: str


def camel(name: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *tail = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def fail(message: str) -> None:
    """Stop the generator with a message."""
    text = f"gen_php: {message}"
    raise SystemExit(text)


def parse_params(text: str) -> tuple[tuple[str, str], ...]:
    """Split a C parameter list into (type, name) pairs."""
    if text.strip() in ("", "void"):
        return ()
    out = []
    for part in text.split(","):
        found = re.match(r"^(.*?[\s*])(\w+)$", part.strip())
        if not found:
            fail(f"cannot read the parameter {part!r}")
        else:
            out.append((" ".join(found.group(1).split()).replace("* ", "*"), found.group(2)))
    return tuple(out)


def classify(cname: str, params: tuple[tuple[str, str], ...]) -> tuple[str, str]:
    """Return the form and the base name of a C function."""
    if cname.startswith("rm_fluid_fittings_"):
        rest = cname.removeprefix("rm_fluid_fittings_")
        for suffix, form in (("_f32_u", "measured_f32"), ("_u", "measured")):
            if rest.endswith(suffix):
                return form, rest.removesuffix(suffix)
        return "fixed", rest
    rest = cname.removeprefix("rm_fluidfittings_")
    names = [n for _, n in params]
    if rest.endswith("_propagate"):
        return "propagate", rest.removesuffix("_propagate")
    if "out" in names and "detail" in names:
        if rest.endswith("_f32"):
            return "f32", rest.removesuffix("_f32")
        return "plain", rest
    return "fixed", rest


def read_functions(texts: list[str]) -> list[Func]:
    """Read the function prototypes of the headers, with the macro expanded."""
    lines: list[str] = []
    template = ""
    for text in texts:
        for raw in text.splitlines():
            line = raw.strip()
            if line.startswith("#define RM_FF_PROPAGATE"):
                template = line.split(") ", 1)[1]
            found = re.match(r"^RM_FF_PROPAGATE\((\w+)\);$", line)
            lines.append(template.replace("##name##", found.group(1)) + ";" if found else line)
    funcs: list[Func] = []
    doc = ""
    seen: set[str] = set()
    for line in lines:
        comment = re.match(r"^/\*\s*(.*?)\s*\*/$", line)
        proto = PROTO.match(line)
        if comment:
            doc = comment.group(1)
        elif proto and proto.group(2).endswith(("_ratio", "_i64")):
            continue  # the forms of this language come with its own task
        elif proto and proto.group(2) not in seen:
            params = parse_params(proto.group(3))
            form, base = classify(proto.group(2), params)
            seen.add(proto.group(2))
            funcs.append(Func(proto.group(2), form, base, proto.group(1), params, doc))
    return funcs


def read_types(texts: list[str]) -> list[str]:
    """Return the struct typedefs of the headers, each type one time."""
    out: list[str] = []
    seen: set[str] = set()
    for text in texts:
        bare = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
        for found in re.finditer(r"typedef struct\s*\w*\s*\{(.*?)\}\s*(\w+);", bare, re.DOTALL):
            name = found.group(2)
            if name in seen:
                continue
            seen.add(name)
            members = []
            for member in found.group(1).split(";"):
                if member.strip():
                    ctype, rest = member.split(None, 1)
                    members.extend(f"    {ctype} {d.strip()};" for d in rest.split(","))
            body = "\n".join(members)
            out.append(f"typedef struct {name} {{\n{body}\n}} {name};")
    return out


def declarations(types: list[str], funcs: list[Func]) -> str:
    """Return the text of declarations.h."""
    head = "/* DO NOT EDIT: made by tools/gen_php.py from the C headers. */"
    lines = [head, *types]
    for func in funcs:
        args = ", ".join(f"{t} {n}" if not t.endswith("*") else f"{t}{n}" for t, n in func.params)
        ret = func.ret if func.ret.endswith("*") else func.ret + " "
        lines.append(f"{ret}{func.cname}({args or 'void'});")
    return "\n".join(lines) + "\n"


def php_param(ctype: str, name: str) -> tuple[str, str]:
    """Return the PHP type and the call expression of a scalar parameter."""
    var = "$" + camel(name)
    if ctype in ("double", "float"):
        return "float", var
    if ctype == "int32_t":
        enum = ENUM_NAMES.get(name)
        return (enum, var + "->value") if enum else ("int", var)
    fail(f"no PHP type for the parameter {ctype} {name}")
    return "", ""


def scalar_params(func: Func) -> list[tuple[str, str]]:
    """Return the PHP (signature, call) pairs of the scalar inputs of a plain function."""
    out = []
    for ctype, name in func.params:
        if name in ("out", "detail"):
            continue
        ptype, call = php_param(ctype, name)
        out.append((f"{ptype} ${camel(name)}", call))
    return out


def method_name(func: Func) -> str:
    """Return the PHP method name of a C function."""
    suffix = {
        "plain": "",
        "f32": "F32",
        "measured": "Measured",
        "measured_f32": "F32Measured",
        "propagate": "Propagate",
        "fixed": "",
    }[func.form]
    return camel(func.base) + suffix


def plain_method(func: Func) -> list[str]:
    """Return the PHP lines of a plain or single precision call."""
    ctype = "float" if func.form == "f32" else "double"
    pairs = scalar_params(func)
    sig = ", ".join(s for s, _ in pairs)
    call = ", ".join([*(c for _, c in pairs), "\\FFI::addr($out)", "\\FFI::addr($detail)"])
    return [
        f"    /** {func.doc or func.cname} */",
        f"    public static function {method_name(func)}({sig}): float",
        "    {",
        "        $ffi = Native::ffi();",
        f"        $out = $ffi->new('{ctype}');",
        "        $detail = $ffi->new('rm_fluidfittings_error_detail');",
        f"        $status = $ffi->{func.cname}({call});",
        "        Native::check($status, $detail);",
        "",
        "        return $out->cdata;",
        "    }",
    ]


def measured_method(func: Func) -> list[str]:
    """Return the PHP lines of a call with Measured inputs."""
    single = func.form == "measured_f32"
    suffix = "_f32" if single else ""
    in_type, out_type = f"rm_measured{suffix}", f"rm_measured_out{suffix}"
    sigs, calls, names = [], [], []
    for ctype, name in func.params:
        if name in ("out", "detail"):
            continue
        if ctype == in_type:
            sigs.append(f"Measured ${camel(name)}")
            calls.append(f"Native::measured($ffi, '{in_type}', ${camel(name)})")
            names.append(f"'{name}'")
        else:
            ptype, call = php_param(ctype, name)
            sigs.append(f"{ptype} ${camel(name)}")
            calls.append(call)
    calls += ["\\FFI::addr($out)", "\\FFI::addr($detail)"]
    return [
        f"    /** {func.doc or func.cname} The inputs carry a standard deviation. */",
        f"    public static function {method_name(func)}({', '.join(sigs)}): MeasuredResult",
        "    {",
        "        $ffi = Native::ffi();",
        f"        $out = $ffi->new('{out_type}');",
        "        $detail = $ffi->new('rm_fluidfittings_error_detail');",
        f"        $status = $ffi->{func.cname}({', '.join(calls)});",
        "        Native::check($status, $detail);",
        "",
        f"        return Native::measuredResult($out, [{', '.join(names)}]);",
        "    }",
    ]


def propagate_method(func: Func, count: int, names: list[str]) -> list[str]:
    """Return the PHP lines of a correlated propagation call."""
    sigs, calls = [], []
    for ctype, name in func.params:
        if ctype == "int32_t" and name != "out_note":
            ptype, call = php_param(ctype, name)
            sigs.append(f"{ptype} ${camel(name)}")
            calls.append(call)
    sigs += ["array $values", "array $stdDevs", "?array $corr = null"]
    table = {
        "value": f"Native::vector($ffi, $values, {count})",
        "std_dev": f"Native::vector($ffi, $stdDevs, {count})",
        "corr": f"Native::matrix($ffi, $corr, {count})",
        "out_value": "\\FFI::addr($outValue)",
        "out_std_dev": "\\FFI::addr($outStdDev)",
        "out_note": "\\FFI::addr($note)",
        "out_grad": "$grad",
        "detail": "\\FFI::addr($detail)",
    }
    order = [table[n] if n in table else calls.pop(0) for _, n in func.params]
    listed = ", ".join(f"'{n}'" for n in names)
    return [
        f"    /** {func.doc or func.cname} Gives the gradient too. */",
        f"    public static function {method_name(func)}({', '.join(sigs)}): PropagateResult",
        "    {",
        "        $ffi = Native::ffi();",
        "        $outValue = $ffi->new('double');",
        "        $outStdDev = $ffi->new('double');",
        "        $note = $ffi->new('int32_t');",
        f"        $grad = $ffi->new('double[{count}]');",
        "        $detail = $ffi->new('rm_fluidfittings_error_detail');",
        f"        $status = $ffi->{func.cname}({', '.join(order)});",
        "        Native::check($status, $detail);",
        "",
        "        return Native::propagateResult($outValue, $outStdDev, $note, $grad,",
        f"            [{listed}]);",
        "    }",
    ]


def fixed_method(func: Func) -> list[str]:
    """Return the PHP lines of a call with no output pointer."""
    pairs = list(starmap(php_param, func.params))
    sig = ", ".join(f"{t} ${camel(n)}" for (t, _), (_, n) in zip(pairs, func.params, strict=True))
    call = ", ".join(c for _, c in pairs)
    text = func.ret.endswith("*")
    body = f"$ffi->{func.cname}({call})"
    return [
        f"    /** {func.doc or func.cname} */",
        f"    public static function {method_name(func)}({sig}): {'string' if text else 'int'}",
        "    {",
        "        $ffi = Native::ffi();",
        "",
        f"        return {body};",
        "    }",
    ]


def wrapper(funcs: list[Func]) -> str:
    """Return the text of FluidFittings.php."""
    plain = {f.base: f for f in funcs if f.form == "plain"}
    out = [
        "<?php",
        "// DO NOT EDIT: made by tools/gen_php.py from the C headers.",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\FluidFittings;",
        "",
        "/** The functions of the C library, as static methods. */",
        "final class FluidFittings",
        "{",
    ]
    methods: list[list[str]] = []
    for func in funcs:
        if func.form in ("plain", "f32"):
            methods.append(plain_method(func))
        elif func.form in ("measured", "measured_f32"):
            methods.append(measured_method(func))
        elif func.form == "propagate":
            real = [n for t, n in plain[func.base].params if t == "double" and n != "out"]
            methods.append(propagate_method(func, len(real), real))
        else:
            methods.append(fixed_method(func))
    for index, lines in enumerate(methods):
        out.extend(lines)
        out.append("" if index + 1 < len(methods) else "}")
    return "\n".join(out) + "\n"


def read_sections(text: str) -> dict[str, str]:
    """Map the name of each ### section of functions.md to its body."""
    found: dict[str, str] = {}
    for part in re.split(r"(?m)^### ", text)[1:]:
        title, _, body = part.partition("\n")
        found[title.strip()] = re.split(r"(?m)^## ", body)[0]
    return found


def field(body: str, label: str) -> str:
    """Return the text of a bold label of a functions.md section, joined on one line."""
    found = re.search(rf"\*\*{label}:\*\*[ \t]*(.+?)(?:\n\s*\n\*\*|\n\s*\n###|\Z)", body, re.DOTALL)
    return " ".join(found.group(1).split()) if found else ""


def inputs_text(body: str) -> str:
    """Return the inputs of a section as 'name (unit)' parts."""
    pattern = re.compile(r"^- `(\w+)`(?: \(([^)]*)\))?", re.MULTILINE)
    raw = field_raw(body, "Inputs")
    items = pattern.finditer(raw)
    parts = [f"`{i.group(1)}` ({i.group(2) or 'no unit'})" for i in items]
    return "; ".join(parts) if parts else "none"


def field_raw(body: str, label: str) -> str:
    """Return the raw lines under a bold label."""
    found = re.search(rf"\*\*{label}:\*\*\n(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    return found.group(1) if found else ""


def withdrawn_names(text: str) -> set[str]:
    """Return the function names that docs/withdrawn.txt withdraws as a whole."""
    return {ln.split("\t", 1)[0] for ln in text.splitlines() if ln and "[" not in ln.split("\t")[0]}


def readme_block(funcs: list[Func], functions_md: str, withdrawn: str) -> str:
    """Return the text between the markers of the page: the table and the sections."""
    secs = read_sections(functions_md)
    gone = withdrawn_names(withdrawn)
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        groups.setdefault(func.base, []).append(func)
    rows = [
        "| PHP methods | Inputs | Result |",
        "|---|---|---|",
    ]
    sections: list[str] = []
    for base, items in groups.items():
        body = secs.get(base, "")
        calls = ", ".join(f"`{method_name(f)}`" for f in items)
        first = items[0]
        inputs = inputs_text(body) if body else ", ".join(f"`{n}`" for _, n in first.params)
        result = field(body, "Result") if body else first.doc
        rows.append(f"| {calls} | {inputs} | {result} |")
        plain = field(body, "In plain words")
        if plain:
            note = (
                f"\n\n**Withdrawn:** see [WITHDRAWN.md]({WITHDRAWN_URL}). It gives no value."
                if base in gone
                else ""
            )
            sections.append(
                f"### {camel(base)}\n\n**In plain words:** {plain}{note}\n\n"
                f"**PHP methods:** {calls}.\n"
            )
    return "\n".join(rows) + "\n\n" + "\n".join(sections)


def replace_block(page: str, block: str) -> str:
    """Return the page with the text between the two markers replaced."""
    start = page.find(BEGIN)
    stop = page.find(END)
    if start < 0 or stop < start:
        fail("the page has no pair of markers")
    return page[: start + len(BEGIN)] + "\n\n" + block + "\n" + page[stop:]


def build() -> dict[str, str]:
    """Return the text of each generated file, by path."""
    texts = [(ROOT / h).read_text() for h in HEADERS]
    funcs = read_functions(texts)
    if not funcs:
        fail("no function in the headers")
    page = (ROOT / README).read_text()
    functions_md = (ROOT / "docs/pages/functions.md").read_text()
    withdrawn = (ROOT / "docs/withdrawn.txt").read_text()
    block = readme_block(funcs, functions_md, withdrawn)
    return {
        DECLARATIONS: declarations(read_types(texts), funcs),
        WRAPPER: wrapper(funcs),
        README: replace_block(page, block),
    }


def read_or_empty(path: Path) -> str:
    """Return the text of a file, or an empty text when the file is absent."""
    return path.read_text() if path.is_file() else ""


def main() -> int:
    """Write the generated files, or check them with --check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file is out of date")
    args = parser.parse_args()
    outputs = build()
    stale = [p for p, t in outputs.items() if read_or_empty(ROOT / p) != t]
    if args.check:
        for path in stale:
            print(f"gen_php: {path} is out of date; run python3 -I tools/gen_php.py")
        return 1 if stale else 0
    for path in stale:
        (ROOT / path).write_text(outputs[path])
    return 0


if __name__ == "__main__":
    sys.exit(main())
