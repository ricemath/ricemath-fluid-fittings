"""Check that no code block of a page calls a withdrawn function (standard library only).

A name of docs/withdrawn.txt is matched in every spelling (score_class, scoreClass, ScoreClass,
Score_Class) by comparing identifiers with the underscores removed and the case folded. A code block
that calls such a name is allowed only when the same part of the page (the text from one heading to
the next) says "withdrawn". A name with a [meters] suffix stays for the other meters: a block that uses
it is a problem only when the block names one of the withdrawn meters.

Usage: check_withdrawn_examples.py [list_file] [root]
       check_withdrawn_examples.py --self-test
"""

import re
import sys
import tempfile
from pathlib import Path

WITHDRAWN_METERS = ("isa1932nozzle", "longradiusnozzle", "venturinozzle")
IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
FENCE = re.compile(r"^\s*(```|~~~)")
HEADING = re.compile(r"^#{1,6}\s")
SKIP_DIRS = {"target", "vendor", "node_modules", ".git", "mutants"}


def fold(name: str) -> str:
    """Return the spelling-free form of a name: lower case, no underscores."""
    return name.replace("_", "").lower()


def load_list(list_file: Path) -> tuple[set[str], set[str]]:
    """Return (closed names, names that stay for other meters), both folded."""
    closed: set[str] = set()
    metered: set[str] = set()
    for raw in list_file.read_text(encoding="utf-8").splitlines():
        if not raw.strip():
            continue
        name = raw.split("\t")[0].strip()
        if "[" in name:
            metered.add(fold(name.split("[")[0]))
        else:
            closed.add(fold(name))
    return closed, metered


def parts(lines: list[str]) -> list[tuple[int, int]]:
    """Return the (start, end) line index of each part, cut at headings."""
    starts = [i for i, ln in enumerate(lines) if HEADING.match(ln)]
    bounds = [0] + starts + [len(lines)]
    spans = []
    for a, b in zip(bounds, bounds[1:]):
        if b > a:
            spans.append((a, b))
    return spans


def blocks(lines: list[str]) -> list[tuple[int, int]]:
    """Return the (first, last) line index of the body of each fenced code block."""
    found = []
    opened = None
    for i, ln in enumerate(lines):
        if FENCE.match(ln):
            if opened is None:
                opened = i + 1
            else:
                found.append((opened, i))
                opened = None
    return found


def check_text(path: str, text: str, closed: set[str], metered: set[str]) -> list[str]:
    """Return the problems of one page."""
    lines = text.split("\n")
    problems = []
    span_of = {}
    for a, b in parts(lines):
        for i in range(a, b):
            span_of[i] = (a, b)
    for first, last in blocks(lines):
        body = lines[first:last]
        idents = {fold(t) for ln in body for t in IDENT.findall(ln)}
        hits = sorted(idents & closed)
        if idents & set(WITHDRAWN_METERS):
            hits += sorted(idents & metered)
        if not hits:
            continue
        a, b = span_of.get(first, (0, len(lines)))
        if "withdrawn" in "\n".join(lines[a:b]).lower():
            continue
        problems.append(f"{path}:{first + 1}: code block calls withdrawn name(s) {', '.join(hits)}")
    return problems


def pages(root: Path) -> list[Path]:
    """Return the Markdown pages of the repository."""
    return sorted(
        p for p in root.rglob("*.md") if not (set(p.relative_to(root).parts[:-1]) & SKIP_DIRS)
    )


def check(list_file: Path, root: Path) -> list[str]:
    """Return the problems of all pages under root."""
    closed, metered = load_list(list_file)
    problems: list[str] = []
    for page in pages(root):
        text = page.read_text(encoding="utf-8")
        problems += check_text(str(page.relative_to(root)), text, closed, metered)
    return problems


BAD = """# Demo

## Quick

```csharp
var x = FluidFittings.ScoreClass(1.0);
```
"""

GOOD = """# Demo

## Quick

```csharp
var x = FluidFittings.CvToK(1.0);
```

## Errors

Withdrawn: this function gives an error and no value.

```csharp
var y = FluidFittings.ScoreClass(1.0);
```

## Metered

```ada
Flow_64.Mass_Flow (Gauge, 0.1, 0.05, 1.0, 998.0, 0.001, 1.0);
```
"""

LIST = "score_class\tdemo reason\ncv_to_k_demo\tdemo\nmass_flow[Isa1932Nozzle]\tdemo meter\n"


def self_test() -> int:
    """Check one bad and one good page; return the exit status."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "list.txt").write_text(LIST, encoding="utf-8")
        closed, metered = load_list(root / "list.txt")
        bad = check_text("bad.md", BAD, closed, metered)
        good = check_text("good.md", GOOD, closed, metered)
    if len(bad) != 1 or good:
        print(f"withdrawn example self-test FAILED: bad={bad} good={good}")
        return 1
    print("withdrawn example self-test ok")
    return 0


def main() -> int:
    """Run the self-test or the check and print the problems."""
    if len(sys.argv) > 1 and sys.argv[1] == "--self-test":
        return self_test()
    list_file = Path(sys.argv[1] if len(sys.argv) > 1 else "docs/withdrawn.txt")
    root = Path(sys.argv[2] if len(sys.argv) > 2 else ".")
    if self_test() != 0:
        return 1
    problems = check(list_file, root)
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("withdrawn examples ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
