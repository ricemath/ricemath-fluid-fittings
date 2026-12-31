"""Require Usage, Examples, See also, and fallible-function Errors rustdoc sections.

Scan explicit public function items in src/**/*.rs, including associated functions.
Restricted visibility and implicit trait methods are outside the pub fn rule.
"""

import re
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe)\s+)*fn\s+(\w+)")
TOKEN = re.compile(
    r'//[^\n]*|/\*|(?:br|r)(\#*)".*?"\1|"(?:\\.|[^"\\])*"'
    r"|'(?:\\.|[^'\\\n])'",
    re.DOTALL,
)


def mask_noncode(text: str) -> str:
    """Blank comments, literals, and attributes while preserving offsets and lines."""
    result = list(text)
    position = 0
    while match := TOKEN.search(text, position):
        position = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and (delimiter := re.search(r"/\*|\*/", text[position:])):
                depth += 1 if delimiter.group() == "/*" else -1
                position += delimiter.end()
            if depth:
                position = len(text)
        result[match.start() : position] = [
            "\n" if char == "\n" else " " for char in text[match.start() : position]
        ]
    code = "".join(result)
    position = 0
    while match := re.search(r"#\s*!?\s*\[", code[position:]):
        start = position + match.start()
        position += match.end()
        depth = 1
        while position < len(code) and depth:
            depth += (code[position] == "[") - (code[position] == "]")
            position += 1
        result[start:position] = ["\n" if char == "\n" else " " for char in code[start:position]]
    return "".join(result)


def headings(docs: list[str]) -> set[str]:
    """Read level-one Markdown headings outside fenced code examples."""
    found = set()
    fence = ""
    for line in reversed(docs):
        content = line.strip()
        marker = re.match(r"(`{3,}|~{3,})", content)
        if marker:
            run = marker.group()
            if not fence:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = ""
        elif not fence and content.startswith("# "):
            found.add(content.rstrip("# "))
    return found


def returns_result(signature: str) -> bool:
    """Recognize a Result return type after generics and balanced parameters."""
    angles = 0
    parentheses = 0
    for token in re.finditer(r"->|[<>()]", signature):
        char = token.group()
        if parentheses:
            parentheses += (char == "(") - (char == ")")
            if not parentheses:
                return bool(
                    re.match(r"\s*->\s*(?:\w+\s*::\s*)*Result\s*<", signature[token.end() :])
                )
        elif char == "<":
            angles += 1
        elif char == ">":
            angles -= 1
        elif char == "(" and not angles:
            parentheses = 1
    return False


def check_source(text: str) -> Iterator[tuple[int, str, list[str]]]:
    """Yield function line, name, and missing sections for a Rust source string."""
    code = mask_noncode(text)
    original_lines = text.splitlines()
    for match in FUNCTION.finditer(code):
        line = code.count("\n", 0, match.start()) + 1
        preceding = code[: match.start()].split("\n")
        docs = []
        for index in range(len(preceding) - 1, -1, -1):
            if preceding[index].strip():
                break
            original = original_lines[index].lstrip()
            if original.startswith("///") and not original.startswith("////"):
                docs.append(original[3:])
        required = ["# Usage", "# Examples", "# See also"]
        signature = re.split(r"[{};]", code[match.end() :], maxsplit=1)[0]
        if returns_result(signature):
            required.append("# Errors")
        present = headings(docs)
        missing = [section for section in required if section not in present]
        if missing:
            yield line, match[1], missing


def main() -> int:
    """Check the crate and print file:line diagnostics; return one on violations."""
    failures = 0
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if "generated" in path.relative_to(ROOT).parts:
            continue  # the tool writes these forms' documentation from the plain function
        for line, name, missing in check_source(path.read_text(encoding="utf-8")):
            print(f"{path.relative_to(ROOT)}:{line}: {name}: missing {', '.join(missing)}")
            failures += 1
    return int(failures != 0)


if __name__ == "__main__":
    raise SystemExit(main())
