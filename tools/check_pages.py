"""Check the user pages of the repository (standard library only).

Run with --self-test to check the checker on small pages.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://github.com/ricemath/ricemath-fluid-fittings/blob/main/"
ENTRIES = (
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
    ("Perl", "docs/perl.md"),
    ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"),
    ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
    ("COBOL", "cobol/README.md"),
)
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in ENTRIES)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARKER = "<!-- user-page -->"
BANNED = (
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
)
PAGES = (
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "java/README.md",
    "csharp/README.md",
    "r/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "docs/guide/numbers-with-an-uncertainty.md",
)
PREP = "<!-- package: in preparation -->"
NOT_FUNCTIONS = {"Error", "Float", "Meter", "Taps", "VERSION"}
TECH = "## Technical notes"
SKIP_PAGES = ("functions.md", "under-construction.md", "numbers-with-an-uncertainty.md")


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def public_functions(lib_text: str) -> list[str]:
    """Return the names of the functions that the crate root re-exports."""
    names: list[str] = []
    for found in re.finditer(r"^pub use \w+::(\{[^}]*\}|\w+);", lib_text, re.MULTILINE):
        names.extend(
            n
            for n in re.findall(r"\w+", found.group(1))
            if n not in NOT_FUNCTIONS and n[0].islower()
        )
    return names


def sections(text: str) -> dict[str, str]:
    """Map the normalised first word of each header to the text below it."""
    out: dict[str, str] = {}
    name: str | None = None
    buf: list[str] = []
    for line in [*text.splitlines(), "## end"]:
        head = re.match(r"#{2,4} (.*)", line)
        if not head:
            buf.append(line)
            continue
        if name is not None:
            out.setdefault(name, "\n".join(buf))
        word = re.search(r"[A-Za-z_][A-Za-z0-9_]*", head.group(1).replace("`", ""))
        name, buf = (norm(word.group(0)) if word else ""), []
    return out


def plain_words(body: str) -> str | None:
    """Return the In plain words paragraph of a section, or None."""
    found = re.search(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    return " ".join(found.group(1).split()) if found else None


def check_functions_page(text: str, funcs: list[str]) -> list[str]:
    """Check that each public function has a header and a plain words paragraph."""
    secs = sections(text)
    faults = []
    for func in funcs:
        body = secs.get(norm(func))
        if body is None:
            faults.append(f"no ### header for {func}")
        elif not plain_words(body):
            faults.append(f"no In plain words paragraph for {func}")
    return faults


def main_text(text: str) -> str:
    """Return the page without its last section when that is Technical notes."""
    last = text.rstrip().split("\n## ")[-1]
    return text.split(TECH, maxsplit=1)[0] if last.startswith("Technical notes") else text


def check_functions(main: str, funcs: list[str], plain: dict[str, str | None]) -> list[str]:
    """Check the plain words and the missing functions of one page."""
    names = {norm(f): f for f in funcs}
    shown = set()
    faults = []
    for raw, body in sections(main).items():
        key = raw[3:] if raw.startswith("new") and raw[3:] in names else raw
        if key in names:
            shown.add(key)
            if plain_words(body) != plain.get(names[key]):
                faults.append(f"changed or missing plain words for {names[key]}")
    left: set[str] = set()
    for line in re.finditer(r"^Not in this language:(.*)$", main, re.MULTILINE):
        left |= {norm(n) for n in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", line.group(1))}
    left |= {n[3:] for n in left if n.startswith("new")}
    faults.extend(
        f"function {f} has no section and is not in a Not in this language line"
        for k, f in names.items()
        if k not in shown and k not in left
    )
    return faults


def check_page(name: str, text: str, funcs: list[str], plain: dict[str, str | None]) -> list[str]:
    """List the faults of one page that has the user-page line."""
    base = name.rsplit("/", maxsplit=1)[-1]
    main = main_text(text)
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing")
    if FOOTER not in text:
        faults.append("the footer is missing")
    if base not in SKIP_PAGES and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    faults.extend(f"banned text: {b}" for b in BANNED if b in main)
    if base not in SKIP_PAGES and PREP not in text:
        faults.extend(check_functions(main, funcs, plain))
    return faults


def run() -> int:
    """Check functions.md and every page that has the user-page line."""
    funcs = public_functions((ROOT / "src/lib.rs").read_text())
    ftext = (ROOT / "docs/pages/functions.md").read_text()
    faults = [f"docs/pages/functions.md: {x}" for x in check_functions_page(ftext, funcs)]
    secs = sections(ftext)
    plain = {f: plain_words(secs.get(norm(f), "")) for f in funcs}
    found = [p for pat in ("docs/*.md", "docs/pages/*.md") for p in ROOT.glob(pat)]
    rels = [*PAGES, *sorted(str(p.relative_to(ROOT)) for p in found)]
    for rel in dict.fromkeys(rels):
        path = ROOT / rel
        if path.is_file() and MARKER in (text := path.read_text()):
            faults.extend(f"{rel}: {x}" for x in check_page(rel, text, funcs, plain))
    for fault in faults:
        print(f"check_pages: {fault}")
    if faults or not funcs:
        return 1
    print(f"check_pages: ok ({len(funcs)} functions)")
    return 0


def self_test() -> int:
    """Check each fault case on a small page."""
    funcs = ["rafter_length", "wall_area"]
    para = "Tells you how long to cut a rafter."
    plain: dict[str, str | None] = {"rafter_length": para, "wall_area": "Tells area."}
    good = (
        f"{LANGUAGES}\n\n## Roof\n\n### RafterLength\n\n**In plain words:** {para}\n\n"
        "**Inputs:** x\n\n### wall_area\n\n**In plain words:** Tells area.\n\n"
        f"## Release notes\n\nNone.\n\n{FOOTER}\n"
    )

    def faults(text: str) -> list[str]:
        return check_page("go/README.md", text, funcs, plain)

    def has(text: str, word: str) -> bool:
        return any(word in x for x in faults(text))

    assert faults(good) == [], faults(good)
    no_wall = good.replace("### wall_area", "### other")
    assert has(no_wall, "no section")
    note = "Not in this language: wall_area\n\n## Release notes"
    assert faults(no_wall.replace("## Release notes", note)) == []
    assert has(good.replace("cut a rafter", "cut a beam"), "changed")
    assert has(good.replace(FOOTER, MARKER), "footer")
    assert has(good.replace(LANGUAGES, ""), "Languages")
    assert has(good.replace("## Release notes", "## Other"), "Release notes")
    assert has(good.replace("None.", "A fixture."), "banned text: fixture")
    tech = good.replace(FOOTER, "## Technical notes\n\nA fixture here.\n\n" + FOOTER)
    assert faults(tech) == [], faults(tech)
    assert faults(good.replace("### RafterLength", "### NewRafterLength")) == []
    assert check_functions_page("### rafter_length\n\nx\n", ["rafter_length"])
    assert check_functions_page("", ["rafter_length"])
    lib = "pub use a::{b_c,\n    D, e};\npub use f::g;\npub use error::Error;"
    assert public_functions(lib) == ["b_c", "e", "g"]
    assert "cobol/README.md" in PAGES
    assert all(f"{d}/README.md" in PAGES for d in ("kotlin", "php", "swift", "vb"))
    prep = good.replace("## Roof", f"{PREP}\n\n## Roof").replace("wall_area", "x")
    stub = prep.split("## Roof")[0] + "## Release notes\n\nNone.\n\n" + FOOTER + "\n"
    assert faults(stub) == [], faults(stub)
    assert has(stub.replace(PREP, ""), "no section")
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv[1:] else run())
