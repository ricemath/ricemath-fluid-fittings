"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "wasm": (r"WebAssembly|wasm", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (r"XLL|Excel XLL", ("excel-xll/", "xll/"), ("excel-xll", "excel_xll", "xll")),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python", ("python/",), ("python",)),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!Script)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (test|clippy|doc)|SIMD|MSRV|validation report|no_std|ARM64|Microcontroller|"
    r"(crate|crates\.io) package)\b"
)
# Steps that need the packages of all languages together.
TOGETHER = re.compile(r"\b(every|each|all) (language )?bindings?\b")
NEUTRAL = ("CHANGELOG.d/", "PROVENANCE.d/")
TEXT_FILES = {"AGENTS.md", "CLAUDE.md", "README.md", "CHANGELOG.md"}
LANGUAGE_FILES = {"tools/lint/tsconfig.lint.json": "wasm"}
# These titles name a language, but their commands check files across the repository.
REPOSITORY = {
    "Python lint v1",
    "Python: package name prefix is pyrmath",
    "Ada coverage: every uncertainty form of the C header has an Ada form",
    "SIMD: benchmark document and README checks",
}
C_STEP = re.compile(r"C (library:|lint v1)")
STEP = re.compile(r'^step "([^"]*)"')
SETUP = re.compile(r"\s*(#.*|(export\s+)?[A-Za-z_]\w*=.*|export( \w+)+)?$")
END = re.compile(r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)")


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None for each other file."""
    if name.startswith(NEUTRAL) or name in TEXT_FILES or name in LANGUAGE_FILES:
        return LANGUAGE_FILES.get(name, "")
    if name.startswith("tests/") or name == "docs/validation-report.json":
        return "rust"
    for lang, (_, folders, stems) in LANGUAGES.items():
        if name.startswith(folders):
            return lang
        for stem in stems:
            own = (
                rf"docs/{stem}\.md|docs/{stem}/.+|tools/{stem}/.+|"
                rf"tools/gen_{stem}(?:_\w+)?\.\w+"
            )
            if re.fullmatch(own, name):
                return lang
    if name.startswith(("tools/gate.d/", "tools/language_gaps", "tools/lint/")):
        # Match complete name components, so "r" cannot claim "shared" or "ruff".
        aliases = {stem: lang for lang, (_, _, stems) in LANGUAGES.items() for stem in stems}
        pattern = "|".join(re.escape(stem) for stem in sorted(aliases, key=len, reverse=True))
        found = {
            aliases[match[1]]
            for match in re.finditer(rf"(?:^|[/._-])({pattern})(?=[/._-]|$)", name)
        }
        return found.pop() if len(found) == 1 else None
    return "" if name.startswith("docs/") and name != "docs/c-api.md" else None


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    owners = [owner(name) for name in changed]
    if not changed or None in owners:
        return None
    langs = {str(x) for x in owners if x}
    for _ in NEEDS:
        langs |= {use for lang in langs for use in NEEDS.get(lang, ())}
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    found = [
        k for k, (words, _, _) in LANGUAGES.items() if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Return the step and, as a part with no title, the lines at its end that only set names."""
    lines = body.splitlines(keepends=True)
    at = len(lines)
    while at > 1 and SETUP.match(lines[at - 1]):
        at -= 1
    step, setup = "".join(lines[:at]), "".join(lines[at:])
    if title and setup.strip() and valid(step) and valid(setup):
        return [(title, step), ("", setup)]
    return [(title, body)]


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE)
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    again = re.search(rf"^\s*(?:export\s+)?{name}(?:=|\s*\(\)).*$", later, re.MULTILINE)
    return bool(use and not (again and again.end() < use.start()))


def folders(body: str) -> set[str]:
    """Return the build folders that the lines name, for example target/wasm."""
    named = set(re.findall(r"\btarget/([\w.-]+)", body)) - {"release", "debug"}
    return named | set(re.findall(r"--target[ =]([\w.-]+)", body))


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    parts = sections(text)
    out = {
        i
        for i, (title, _) in enumerate(parts[:-1])
        if title
        and title not in REPOSITORY
        and not (title == "C library: release build" and "python" in langs)
        and (
            language(title) not in {None, *langs}
            or ("rust" not in langs and CORE.match(title))
            or C_STEP.match(title)
            or TOGETHER.search(title)
        )
    }
    # The setup lines before a step belong to it.
    out |= {i for i, (title, _) in enumerate(parts) if i and not title and i + 1 in out}
    # A step that sets a name or fills a build folder for a later step stays in the gate.
    for i in reversed(range(len(parts))):
        later = "".join(body for k, (_, body) in enumerate(parts) if k > i and k not in out)
        body = parts[i][1]
        shared = folders(body) & folders(later)
        if i in out and (shared or any(uses(later, name) for name in names(body))):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program, *args, cwd=ROOT, stdin=pipe, stdout=pipe, stderr=asyncio.subprocess.DEVNULL
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def check_shortening() -> list[str]:
    """Check observable step selection and prerequisites without running the gate."""
    script = """#!/usr/bin/env bash
set -eu
step() { :; }
step "repository check"
:
step "cargo test"
:
step "C library: release build"
:
step "C library: C99 smoke test"
:
step "Python lint v1"
:
step "PHP package tests"
:
step "WebAssembly: build"
:
step "Excel: tests"
:
step "Go: tests"
:
printf '\\nGATE GREEN\\n'
"""
    errors = []
    for files, expected in (
        (["php/a.php"], {"PHP package tests"}),
        (["python/example.py"], {"C library: release build"}),
        (["tests/example.rs"], {"cargo test"}),
        (["README.md"], set()),
        (
            ["excel/functions.ts"],
            {"Excel: tests", "WebAssembly: build"},
        ),
        (["go/example.go"], {"Go: tests"}),
    ):
        short, _ = shorten(script, kept(files) or set())
        titles = {title for title, _ in sections(short) if title}
        if titles != expected | {"repository check", "Python lint v1"}:
            errors.append(f"{files}: wrong generated steps: {sorted(titles)}")
    # A removed step that defines a value or fills a folder needed later must stay.
    prerequisite = """step "Go: build"
RESULT=ok
mkdir -p target/shared
step "PHP: tests"
echo "$RESULT" target/shared/example
"""
    _, removed = shorten(prerequisite, {"php"})
    if removed:
        errors.append("a shared setup prerequisite was removed")
    return errors


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    text = GATE.read_text()
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], set()),
            ([], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
            (["tests/gate_scope.rs"], {"rust"}),
            (["tests/fixtures/example.csv"], {"rust"}),
            (["src/lib.rs"], None),
            (["capi/src/lib.rs"], None),
            (["unknown.file"], None),
            (["tools/gate.d/20-php.sh"], {"php"}),
            (["tools/gate.d/20-shared.sh"], None),
            (["tools/language_gaps/php.txt"], {"php"}),
            (["tools/lint/php.toml"], {"php"}),
            (["tools/lint/tsconfig.lint.json"], {"wasm"}),
            (["tools/language_gaps.php.txt"], {"php"}),
            (["tools/language_gaps.txt"], None),
            (["tools/gen_python_forms.py"], {"python"}),
            (["tools/gen_wasm_number_forms.py"], {"wasm"}),
            (["tools/lint/php/rules.toml"], {"php"}),
            (["tools/gate.d/20-excel-xll.sh"], {"xll", "excel", "wasm"}),
            (["tools/gate.d/20-r.sh"], {"r"}),
            (["tools/gate.d/20-php-swift.sh"], None),
            (["tools/lint/shared.toml"], None),
            (["docs/c-api.md"], None),
            (["docs/wasm.md"], {"wasm"}),
            (["docs/validation-report.json"], {"rust"}),
            (["tests/example.rs", "php/a.php"], {"rust", "php"}),
            (["tools/lint/ruff.toml"], None),
            (["AGENTS.md", "README.md", "docs/guide/example.md"], set()),
            (["php/a.php", "AGENTS.md", "README.md", "docs/new-page.md"], {"php"}),
            (["excel/functions.ts"], {"excel", "wasm"}),
            (["vb/a.vb"], {"vb", "csharp"}),
            (["kotlin/a.kt"], {"kotlin", "java"}),
        )
        if kept(files) != want
    ]
    errors.extend(check_shortening())
    for lang in (*LANGUAGES, "rust", ""):
        langs = (
            (kept([LANGUAGES[lang][1][0] + "example"]) or set())
            if lang in LANGUAGES
            else {lang} - {""}
        )
        short, left_out = shorten(text, langs)
        if not valid(short):
            errors.append(f"{lang}: the shell cannot read the shorter gate")
        if any(language(title) in langs for title in left_out):
            errors.append(f"{lang}: its own step is left out")
        if "GATE GREEN (SCOPED)" not in short:
            errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
        if REPOSITORY & set(left_out):
            errors.append(f"{lang}: a repository check is left out")
        if lang in {"rust", ""} and any(
            language(title) and title not in REPOSITORY for title, _ in sections(short)
        ):
            errors.append(f"{lang}: an unrelated binding step remains")
        if lang == "rust" and "cargo test" in left_out:
            errors.append("tests-only: cargo test is left out")
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def main() -> int:
    """Write the shorter gate."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    langs = kept(changed_files(os.environ.get("SKYBUILD_REVIEW_BASE", "")))
    if langs is None or len(sys.argv) != 2:
        return WHOLE
    short, left_out = shorten(GATE.read_text(), langs)
    if not left_out or not valid(short):
        return WHOLE
    Path(sys.argv[1]).write_text(short)
    print("\n".join(f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', t)[:70]} skipped 0" for t in left_out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
