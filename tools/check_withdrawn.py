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


def check(list_file: str, src_dir: str) -> list[str]:
    """Return the problems found."""
    texts = {p: p.read_text(encoding="utf-8").split("\n") for p in Path(src_dir).rglob("*.rs")}
    problems = []
    seen = 0
    for raw in Path(list_file).read_text(encoding="utf-8").splitlines():
        if not raw.strip():
            continue
        fields = raw.split("\t")
        if len(fields) != 2 or not fields[1].strip():
            problems.append(f"bad line (need name, TAB, reason): {raw!r}")
            continue
        seen += 1
        name = fields[0].split("[")[0]
        partial = "[" in fields[0]
        pattern = re.compile(r"\s*pub fn " + re.escape(name) + r"\s*[<(]")
        found = False
        for lines in texts.values():
            for i, line in enumerate(lines):
                if not pattern.match(line):
                    continue
                found = True
                doc = doc_of(lines, i)
                first = doc.split("\n")[0]
                head = "/// Withdrawn" if partial else "/// Withdrawn: "
                if not first.startswith(head):
                    problems.append(f"{name}: rustdoc does not start with {head.strip()!r}")
                if PAGE not in doc:
                    problems.append(f"{name}: rustdoc has no link to {PAGE}")
        if not found:
            problems.append(f"{name}: not found in {src_dir}")
    if seen == 0:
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
