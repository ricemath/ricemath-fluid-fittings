"""Check docs/withdrawn.txt against src/ (standard library only).

Each name in the list must exist as a public function in src/. A plain name needs a rustdoc that
starts with "Withdrawn:" and links to docs/WITHDRAWN.md. A name with a [meters] suffix (a function
that stays for other meters) needs a rustdoc that starts with "Withdrawn" and links to the page.

Usage: check_withdrawn.py [list_file] [src_dir]
"""

import re
import sys
from pathlib import Path

PAGE = "docs/WITHDRAWN.md"


def doc_of(lines: list[str], index: int) -> str:
    """Return the first rustdoc line of the function at the given line."""
    start = index
    while start > 0 and lines[start - 1].lstrip().startswith(("///", "#[", "//")):
        start -= 1
    docs = [ln.lstrip() for ln in lines[start:index] if ln.lstrip().startswith("///")]
    return "\n".join(docs)


def body_of(lines: list[str], index: int) -> str:
    """Return the text of the function body that starts at the given line (to the next line `}`)."""
    end = index
    while end < len(lines) and lines[end] != "}":
        end += 1
    return "\n".join(lines[index:end])


BRANCH = re.compile(r"\b(if|match|for|while|loop)\b|\?")
NUMBER = re.compile(r"(?<![\w.])\d[\d_]*(\.\d+)?([eE][-+]?\d+)?(_?f(32|64))?\b")


def check_body(name: str, lines: list[str], index: int) -> list[str]:
    """Check that a fully withdrawn function has no numeric constant and no branch in its body."""
    text = body_of(lines, index)
    opened = re.search(r"\{\s*$", text, re.MULTILINE)
    if opened is None:
        return []
    rest = text[opened.end() :].split("\n")
    text = "\n".join(ln for ln in rest if not ln.lstrip().startswith("//"))
    problems = []
    if NUMBER.search(text):
        problems.append(f"{name}: the body has a numeric constant")
    if BRANCH.search(text):
        problems.append(f"{name}: the body has a branch")
    return problems


def check_entry(raw: str, texts: dict, src_dir: str) -> list[str]:
    """Return the problems of one list line."""
    fields = raw.split("\t")
    if len(fields) != 2 or not fields[1].strip():
        return [f"bad line (need name, TAB, reason): {raw!r}"]
    name = fields[0].split("[")[0]
    head = "/// Withdrawn" if "[" in fields[0] else "/// Withdrawn: "
    pattern = re.compile(r"\s*pub fn " + re.escape(name) + r"\s*[<(]")
    problems = []
    found = False
    for lines in texts.values():
        for i, line in enumerate(lines):
            if not pattern.match(line):
                continue
            found = True
            if "[" not in fields[0] and not name.endswith("_u"):
                problems += check_body(name, lines, i)
            doc = doc_of(lines, i)
            if not doc.split("\n")[0].startswith(head):
                problems.append(f"{name}: rustdoc does not start with {head.strip()!r}")
            if PAGE not in doc:
                problems.append(f"{name}: rustdoc has no link to {PAGE}")
    if not found:
        problems.append(f"{name}: not found in {src_dir}")
    return problems


def check(list_file: str, src_dir: str) -> list[str]:
    """Return the problems found."""
    texts = {p: p.read_text(encoding="utf-8").split("\n") for p in Path(src_dir).rglob("*.rs")}
    rows = [r for r in Path(list_file).read_text(encoding="utf-8").splitlines() if r.strip()]
    problems = [m for raw in rows for m in check_entry(raw, texts, src_dir)]
    if not rows:
        problems.append("the list is empty")
    return problems


def main() -> int:
    """Run the check and print the problems."""
    list_file = sys.argv[1] if len(sys.argv) > 1 else "docs/withdrawn.txt"
    src_dir = sys.argv[2] if len(sys.argv) > 2 else "src"
    problems = check(list_file, src_dir)
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("withdrawn list ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
