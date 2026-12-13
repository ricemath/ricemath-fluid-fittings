#!/usr/bin/env python3
"""Check the user pages of the repository (standard library only).

Usage: python3 -I tools/check_pages.py [--self-test]
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LANGUAGES = '**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb)'
FOOTER = '---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.\n\n<!-- user-page -->'
MARKER = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NOT_FUNCTIONS = {"Error", "Float", "Meter", "Taps", "VERSION"}
TECH = "## Technical notes"
SKIP_RELEASE = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").lower()


def public_functions(lib_text):
    """Names of the functions that the crate root re-exports."""
    names = []
    for m in re.finditer(r"^pub use \w+::(\{[^}]*\}|\w+);", lib_text, re.M):
        for n in re.findall(r"\w+", m.group(1)):
            if n not in NOT_FUNCTIONS and n[0].islower():
                names.append(n)
    return names


def sections(text):
    """Map the first word of each header to the text below it."""
    out, name, buf = {}, None, []
    for line in text.splitlines():
        m = re.match(r"#{2,4} (.*)", line)
        if m:
            if name is not None:
                out.setdefault(name, "\n".join(buf))
            m2 = re.search(r"[A-Za-z_][A-Za-z0-9_]*", m.group(1).replace("`", ""))
            name, buf = (norm(m2.group(0)) if m2 else ""), []
        elif name is not None:
            buf.append(line)
    if name is not None:
        out.setdefault(name, "\n".join(buf))
    return out


def plain_words(body):
    m = re.search(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", body, re.S)
    return " ".join(m.group(1).split()) if m else None


def check_functions_page(text, funcs):
    secs = sections(text)
    faults = []
    for f in funcs:
        body = secs.get(norm(f))
        if body is None:
            faults.append(f"no ### header for {f}")
        elif not plain_words(body):
            faults.append(f"no In plain words paragraph for {f}")
    return faults


def check_page(name, text, funcs, plain):
    """List the faults of one page that has the user-page line."""
    faults = []
    base = name.rsplit("/", 1)[-1]
    if LANGUAGES not in text:
        faults.append("the Languages line is missing")
    if FOOTER not in text:
        faults.append("the footer is missing")
    if base not in SKIP_RELEASE and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    main = text.split(TECH)[0] if text.rstrip().split("\n## ")[-1].startswith("Technical notes") else text
    for b in BANNED:
        if b in main:
            faults.append(f"banned text: {b}")
    if base in SKIP_RELEASE:
        return faults
    secs = sections(main)
    names = {norm(f): f for f in funcs}
    shown = set()
    for key, body in secs.items():
        key = key[3:] if key.startswith("new") and key[3:] in names else key
        if key in names:
            shown.add(key)
            if plain_words(body) != plain.get(names[key]):
                faults.append(f"changed or missing plain words for {names[key]}")
    left = set()
    for m in re.finditer(r"^Not in this language:(.*)$", main, re.M):
        left |= {norm(n) for n in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", m.group(1))}
        left |= {n[3:] for n in left if n.startswith("new")}
    for k, f in names.items():
        if k not in shown and k not in left:
            faults.append(f"function {f} has no section and is not in a Not in this language line")
    return faults


def run():
    funcs = public_functions((ROOT / "src/lib.rs").read_text())
    fpath = ROOT / "docs/pages/functions.md"
    ftext = fpath.read_text()
    faults = [f"docs/pages/functions.md: {x}" for x in check_functions_page(ftext, funcs)]
    secs = sections(ftext)
    plain = {f: plain_words(secs.get(norm(f), "")) for f in funcs}
    paths = PAGES + sorted(str(p.relative_to(ROOT)) for pat in ("docs/*.md", "docs/pages/*.md")
                           for p in ROOT.glob(pat))
    for rel in dict.fromkeys(paths):
        p = ROOT / rel
        if p.is_file() and MARKER in (text := p.read_text()):
            faults += [f"{rel}: {x}" for x in check_page(rel, text, funcs, plain)]
    for x in faults:
        print(f"check_pages: {x}")
    if not faults and len(funcs) > 0:
        print(f"check_pages: ok ({len(funcs)} functions)")
    return 1 if faults or not funcs else 0


def self_test():
    funcs = ["rafter_length", "wall_area"]
    para = "Tells you how long to cut a rafter."
    good = (f"{LANGUAGES}\n\n## Roof\n\n### RafterLength\n\n**In plain words:** {para}\n\n**Inputs:** x\n\n"
            f"### wall_area\n\n**In plain words:** Tells area.\n\n## Release notes\n\nNone.\n\n{FOOTER}\n")
    plain = {"rafter_length": para, "wall_area": "Tells area."}
    ok = lambda t: check_page("go/README.md", t, funcs, plain)
    assert ok(good) == [], ok(good)
    assert any("no section" in x for x in ok(good.replace("### wall_area", "### other")))
    assert ok(good.replace("### wall_area", "### other").replace("## Release notes", "Not in this language: wall_area\n\n## Release notes")) == []
    assert any("changed" in x for x in ok(good.replace("cut a rafter", "cut a beam")))
    assert any("footer" in x for x in ok(good.replace(FOOTER, MARKER)))
    assert any("Languages" in x for x in ok(good.replace(LANGUAGES, "")))
    assert any("Release notes" in x for x in ok(good.replace("## Release notes", "## Other")))
    assert any("banned text: fixture" in x for x in ok(good.replace("None.", "A fixture.")))
    tech = good.replace(FOOTER, "## Technical notes\n\nA fixture here.\n\n" + FOOTER)
    assert ok(tech) == [], ok(tech)
    assert ok(good.replace("### RafterLength", "### NewRafterLength")) == []
    assert any("plain words paragraph" in x for x in check_functions_page("### rafter_length\n\nx\n", ["rafter_length"]))
    assert any("no ###" in x for x in check_functions_page("", ["rafter_length"]))
    assert public_functions("pub use a::{b_c,\n    D, e};\npub use f::g;\npub use error::Error;") == ["b_c", "e", "g"]
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv[1:] else run())
