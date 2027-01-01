"""Gate check: a decimal literal in the scoped Rust files must be exact or marked.

Rule: an exact number is a fraction of two integers (`1.0 / 3.0`), never rounded decimal text.
A decimal literal passes when its value is an integer or has a power of two as denominator, or
when a `//` comment on its line starts with `cited: <source>` (a measured number), or
`exact-ok: <reason>` (a tolerance or limit), or the line is between `// cited-begin: <source>`
and `// cited-end`, or between `// exact-ok-begin: <reason>` and `// exact-ok-end`.
Usage: python3 -I tools/check_exact_numbers.py [--self-test]
"""

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
IDENT = re.compile(r"[A-Za-z0-9_]")
EXP = re.compile(r"[eE][+-]?[0-9]")
SUFFIX = re.compile(r"(?:[iu](?:8|16|32|64|128|size)|f32|f64)")
LINE_MARKS = ("cited:", "exact-ok:")
BEGIN_MARKS = ("cited-begin:", "exact-ok-begin:")


def skip_block(s: str, i: int) -> int:
    """Return the index after the nested block comment that starts at i."""
    depth = 0
    n = len(s)
    while i < n:
        if s.startswith("/*", i):
            depth += 1
            i += 2
        elif s.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return n


def skip_string(s: str, i: int) -> int:
    """Return the index after the string literal whose opening quote is at i."""
    i += 1
    while i < len(s) and s[i] != '"':
        i += 2 if s[i] == "\\" else 1
    return min(i + 1, len(s))


def raw_start(s: str, i: int) -> tuple[int, int] | None:
    """Return (hash count, index after the opening quote) for a raw string at i."""
    if s[i] != "r" or (i > 0 and IDENT.match(s[i - 1]) and not byte_prefix(s, i)):
        return None
    j = i + 1
    while j < len(s) and s[j] == "#":
        j += 1
    if j < len(s) and s[j] == '"':
        return j - i - 1, j + 1
    return None


def byte_prefix(s: str, i: int) -> bool:
    """Tell whether the `r` at i follows a lone `b` prefix."""
    return s[i - 1] == "b" and not (i > 1 and IDENT.match(s[i - 2]))


def skip_raw(s: str, hashes: int, i: int) -> int:
    """Return the index after a raw string whose body starts at i."""
    end = s.find('"' + "#" * hashes, i)
    return len(s) if end < 0 else end + 1 + hashes


def skip_char(s: str, i: int) -> int | None:
    """Return the index after a character literal at i, or None for a lifetime."""
    if s[i + 1 : i + 2] == "\\":
        end = s.find("'", i + 3)
        return len(s) if end < 0 else end + 1
    if s[i + 2 : i + 3] == "'":
        return i + 3
    return None


def skip_line(s: str, i: int) -> int:
    """Return the index of the end of the line that contains i."""
    end = s.find("\n", i)
    return len(s) if end < 0 else end


def blank(s: str) -> tuple[str, dict[int, str]]:
    """Return the code with comments and literals blanked, and the `//` text of each line."""
    out: list[str] = []
    comments: dict[int, str] = {}
    i = 0
    while i < len(s):
        j = skip_one(s, i, comments)
        seg = s[i:j]
        plain = seg_code(s, i, j) or s[i] not in "/\"'rb"
        out.append(seg if plain else re.sub(r"[^\n]", " ", seg))
        i = j
    return "".join(out), comments


def seg_code(s: str, i: int, j: int) -> bool:
    """Tell whether the segment s[i:j] is plain code of one character."""
    return j == i + 1 and not s.startswith(("/*", "//"), i) and s[i] not in "\"'"


def skip_one(s: str, i: int, comments: dict[int, str]) -> int:
    """Return the end of the token at i; note a `//` comment."""
    c = s[i]
    if s.startswith("//", i):
        j = skip_line(s, i)
        comments[s.count("\n", 0, i) + 1] = s[i + 2 : j]
        return j
    if s.startswith("/*", i):
        return skip_block(s, i)
    raw = raw_start(s, i) if c == "r" else None
    if raw:
        return skip_raw(s, raw[0], raw[1])
    if c == '"':
        return skip_string(s, i)
    if c == "'":
        return skip_char(s, i) or i + 1
    return i + 1


def lex_number(code: str, i: int) -> tuple[int, bool]:
    """Return (end index, is decimal) of the number token that starts at i."""
    n = len(code)
    if code[i] == "0" and code[i + 1 : i + 2] in ("x", "o", "b"):
        j = i + 2
        while j < n and IDENT.match(code[j]):
            j += 1
        return j, False
    j = i
    while j < n and (code[j].isdigit() or code[j] == "_"):
        j += 1
    dec = False
    if code[j : j + 1] == "." and not re.match(r"[.A-Za-z_]", code[j + 1 : j + 2]):
        dec = True
        j += 1
        while j < n and (code[j].isdigit() or code[j] == "_"):
            j += 1
    if EXP.match(code, j):
        dec = True
        j += 2
        while j < n and (code[j].isdigit() or code[j] == "_"):
            j += 1
    m = SUFFIX.match(code, j)
    if m:
        dec = dec or m.group().startswith("f")
        j = m.end()
    return j, dec


def is_exact(lit: str) -> bool:
    """Tell whether the decimal literal has an integer or dyadic value."""
    t = re.sub(r"_|f32$|f64$", "", lit)
    t = re.sub(r"\.(?=[eE]|$)", ".0", t)
    d = Fraction(t).denominator
    return d & (d - 1) == 0


def literals(line: str) -> list[str]:
    """Return the decimal literals of one blanked code line."""
    found: list[str] = []
    i = 0
    while i < len(line):
        if not line[i].isdigit() or (i > 0 and IDENT.match(line[i - 1])):
            i += 1
            continue
        if line[i - 1 : i] == "." and line[i - 2 : i - 1] != "." and i > 0:
            while i < len(line) and line[i].isdigit():
                i += 1
            continue
        j, dec = lex_number(line, i)
        if dec:
            found.append(line[i:j])
        i = j
    return found


def mark_of(comment: str) -> tuple[str, str] | None:
    """Return (mark name, text) when the comment starts with a mark."""
    text = comment.lstrip("/!").strip()
    for name in (*LINE_MARKS, *BEGIN_MARKS):
        if text.startswith(name):
            return name[:-1], text[len(name) :].strip()
    for name in ("cited-end", "exact-ok-end"):
        if text == name:
            return name, "end"
    return None


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the Rust text of file name."""
    code, comments = blank(text)
    errors: list[str] = []
    region = False
    for no, line in enumerate(code.split("\n"), 1):
        if line.strip() == "#[cfg(test)]":
            break
        mark = mark_of(comments[no]) if no in comments else None
        if mark and not mark[1]:
            errors.append(f"{name}:{no}: mark {mark[0]} has no text")
            mark = None
        if mark and mark[0].endswith("-end"):
            region = False
        elif mark and mark[0].endswith("-begin"):
            region = True
        if region or mark:
            continue
        errors.extend(
            f"{name}:{no}: literal {lit} is not exact; use a fraction or mark"
            for lit in literals(line)
            if not is_exact(lit)
        )
    return errors


PASS_CASES = [
    "let a = 1.0 / 3.0;",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 + 0xFF + 0b1 + 0o7 + 1_000",
    "pair.0 + pair.1.0 + 1..2 + 1.max(2) + 3u8",
    'let s = "0.1";',
    "let x = 1; // 0.1",
    "/* a /* 0.1 */ 0.2 */ let x = 1;",
    'let s = r#"0.3"#;',
    "3f64 + 2_f32 + 1_000.5",
    "fn f() {}\n#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
    "let c = '0'; let d = '\\'';",
]
FAIL_CASES = [
    "let a = 0.3333333333333333;",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\nlet x = 1;",
    "// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    bad = [f"pass case fails: {c!r}" for c in PASS_CASES if check_text("t.rs", c)]
    bad += [f"fail case passes: {c!r}" for c in FAIL_CASES if not check_text("t.rs", c)]
    first = check_text("t.rs", "a\nlet a = 0.3333333333333333;")
    want = "t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if first != [want]:
        bad.append(f"message form: {first!r}")
    for b in bad:
        print(b)
    if not bad:
        print("check_exact_numbers self-test: ok")
    return 1 if bad else 0


def run() -> int:
    """Check the files of the scope; return the exit code."""
    errors: list[str] = []
    for raw in Path(SCOPE).read_text(encoding="utf-8").splitlines():
        path = raw.strip()
        if not path:
            continue
        if not Path(path).is_file():
            print(f"{SCOPE}: {path} is not a file")
            return 1
        errors += check_text(path, Path(path).read_text(encoding="utf-8"))
    for e in errors:
        print(e)
    if not errors:
        print("check_exact_numbers: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv[1:] else run())
