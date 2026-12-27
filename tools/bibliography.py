"""Check or write the bibliography of the public functions (standard library only).

Usage: bibliography.py --check | --write [root]
The registers are docs/bibliography/works.toml and functions.toml; docs/missing-citations.txt is the
gap list and docs/bibliography/first-gaps.txt holds the gap names at the start;
it only gets shorter.
"""

import re
import sys
import tomllib
from pathlib import Path

MODULES = (
    "basis",
    "batch/kernel",
    "bend",
    "contraction",
    "diffuser",
    "entrance",
    "expansion",
    "flow",
    "nozzle",
    "orifice",
    "uncertain",
    "valve",
)
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READ_WORDS = {"direct": "read directly", "via": "read through another work", "none": "not read"}
READ_RANK = {"none": 0, "via": 1, "direct": 2}
WITHDRAWN_LINE = "**Withdrawn:** see [WITHDRAWN.md](../WITHDRAWN.md). This function gives no value."
FN = re.compile(r"^(\s*)pub\s+(?:(?:const|unsafe)\s+)*fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")


class Register:
    """The registers of one repository root."""

    def __init__(self, root: Path) -> None:
        """Load the register files below root."""
        self.root = root
        self.works = self.toml("docs/bibliography/works.toml")
        self.funcs = self.toml("docs/bibliography/functions.toml")
        self.gaps = self.table("docs/missing-citations.txt")
        self.first = set(self.table("docs/bibliography/first-gaps.txt"))
        self.withdrawn = {k for k in self.table("docs/withdrawn.txt") if "[" not in k}

    def toml(self, rel: str) -> dict:
        """Read one TOML file; an absent file is an empty table."""
        path = self.root / rel
        return tomllib.loads(path.read_text()) if path.exists() else {}

    def table(self, rel: str) -> dict[str, str]:
        """Read a name TAB reason file."""
        path = self.root / rel
        rows = {}
        for raw in path.read_text().splitlines() if path.exists() else []:
            name, _, reason = raw.partition("\t")
            if name.strip():
                rows[name.strip()] = reason.strip()
        return rows

    def public(self) -> dict[str, tuple[str, int]]:
        """Map each public function name of the listed modules to (file, line index)."""
        found: dict[str, tuple[str, int]] = {}
        for module in MODULES:
            rel = f"src/{module}.rs"
            owner = ""
            if not (self.root / rel).exists():
                continue
            for number, line in enumerate((self.root / rel).read_text().splitlines()):
                if line.startswith("#[cfg(test)]"):
                    break
                impl = IMPL.match(line)
                if impl:
                    owner = impl.group(1)
                elif line.startswith("}"):
                    owner = ""
                hit = FN.match(line)
                if hit and not line.lstrip().startswith("//"):
                    name = f"{owner}::{hit.group(2)}" if hit.group(1) else hit.group(2)
                    found[name] = (rel, number)
        return found

    def entry(self, name: str) -> dict | None:
        """Return the entry of a name, or the Type::* entry."""
        return self.funcs.get(name) or self.funcs.get(
            name.partition("::")[0] + "::*" if "::" in name else ""
        )

    def complete(self, name: str, depth: int = 0) -> bool:
        """Say whether a function is complete."""
        entry = self.entry(name)
        if entry is None or depth > 3:
            return False
        if entry.get("kind") == "same-as":
            return self.complete(entry.get("of", ""), depth + 1)
        if entry.get("kind") in {"definition", "derived"} and not entry.get("refs"):
            return True
        return any(
            r.get("read") in {"direct", "via"} and r.get("locator", "missing") != "missing"
            for r in entry.get("refs", [])
        ) or entry.get("kind") in {"definition", "derived"}


def heading_faults(reg: Register, name: str, entry: dict) -> list[str]:
    """Check the method heading of one entry."""
    kind = entry.get("kind")
    if name in reg.withdrawn:
        ok = kind == "definition" and entry.get("note") == "withdrawn" and not entry.get("refs")
        return (
            []
            if ok
            else [f"{name}: a withdrawn function is kind definition, note withdrawn, no refs"]
        )
    if kind not in KINDS:
        return [f"{name}: kind {kind!r} is not one of {sorted(KINDS)}"]
    if kind == "same-as":
        return (
            []
            if entry.get("of") in reg.funcs
            else [f"{name}: same-as needs `of` = a plain function"]
        )
    path, _, heading = entry.get("method", "").partition("#")
    file = reg.root / path
    if (
        not path
        or not file.exists()
        or not re.search(rf"^#+ {re.escape(heading)}\s*$", file.read_text(), re.MULTILINE)
    ):
        return [f"{name}: method section missing; write `## {heading or name}` in docs/methods"]
    return []


def ref_faults(reg: Register, name: str, entry: dict) -> list[str]:
    """Check the refs of one entry."""
    faults = []
    for ref in entry.get("refs", []):
        if ref.get("work") not in reg.works:
            faults.append(f"{name}: ref names no work: {ref.get('work')!r}; add it to works.toml")
        read = ref.get("read")
        if read not in READ_RANK:
            faults.append(f"{name}: read must be direct, via or none")
        if read == "via" and ref.get("via") not in reg.works:
            faults.append(f"{name}: read via needs `via` = the key of the work that was read")
        if read in {"direct", "via"} and ref.get("locator", "missing") == "missing":
            faults.append(f"{name}: a {read} ref needs a locator; write the equation or page")
    return faults


def check_gaps(reg: Register, public: dict) -> list[str]:
    """Check the gap list against the entries."""
    faults = []
    for name in reg.gaps:
        if name not in reg.first:
            faults.append(f"{name}: not in first-gaps.txt; the gap list may not get a new name")
        if name not in public:
            faults.append(f"{name}: not a public function in src/")
        if reg.complete(name):
            faults.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
    faults += [
        f"{name}: incomplete; keep it in docs/missing-citations.txt"
        for name in reg.first - set(reg.gaps)
        if name in public and not reg.complete(name)
    ]
    return faults


def check_entries(reg: Register) -> list[str]:
    """Return the faults of the registers and the source."""
    public = reg.public()
    faults = []
    for name, entry in reg.funcs.items():
        if name not in public and not name.endswith("::*"):
            faults.append(f"{name}: does not exist in src/; remove the entry")
        faults += heading_faults(reg, name, entry) + ref_faults(reg, name, entry)
    for name in public:
        if reg.entry(name) is None and name not in reg.gaps:
            faults.append(
                f'{name}: no entry; add ["{name}"] to functions.toml, or list it as a gap'
            )
        elif (
            name in reg.funcs
            and name not in reg.withdrawn.union(reg.gaps)
            and not reg.complete(name)
        ):
            faults.append(f"{name}: incomplete; add `{name}<TAB>reason` to missing-citations.txt")
    return faults + check_gaps(reg, public) + check_specs(reg)


def check_specs(reg: Register) -> list[str]:
    """Check that a spec citation with `work: key` names a work, at no higher read state."""
    faults = []
    best = {}
    for entry in reg.funcs.values():
        for ref in entry.get("refs", []):
            best[ref.get("work")] = max(
                best.get(ref.get("work"), 0), READ_RANK.get(ref.get("read"), 0)
            )
    for spec in sorted((reg.root / "spec").glob("*.yaml")):
        for key, read in re.findall(
            r"work:\s*(\S+)\s*\n(?:\s+\w+:.*\n)*?\s+read:\s*(\w+)", spec.read_text()
        ):
            if key not in reg.works:
                faults.append(f"{spec.name}: citation names no work: {key}")
            elif READ_RANK.get(read, 0) > best.get(key, 0):
                faults.append(f"{spec.name}: read {read} for {key} is more than the register says")
    return faults


def ref_line(reg: Register, ref: dict) -> str:
    """Describe one ref in plain words."""
    work = reg.works.get(str(ref.get("work")), {})
    who = ", ".join(work.get("authors", []))
    return (
        f"{who} ({work.get('year')}), {work.get('title')}: {ref.get('locator')}; "
        f"{ref.get('role')}; {READ_WORDS.get(str(ref.get('read')), '?')}"
    )


def sources_text(reg: Register, name: str) -> str:
    """One line that says where the method of a function comes from."""
    entry = reg.entry(name) or {}
    if name in reg.withdrawn:
        return "closed; withdrawn (docs/WITHDRAWN.md)."
    parts = [ref_line(reg, r) for r in entry.get("refs", [])]
    if entry.get("kind") in {"derived", "definition"} and not parts:
        parts = [f"{entry['kind']} in this repository"]
    state = "complete" if reg.complete(name) else f"gap: {reg.gaps.get(name, 'no entry')}"
    return f"{'; '.join(parts)}. Method: `{entry.get('method', 'none')}`. Status: {state}."


def rustdoc_block(reg: Register, name: str, indent: str) -> list[str]:
    """Return the `# References` lines of one function."""
    lines = ["# References", "", sources_text(reg, name)]
    return [f"{indent}///{(' ' + x) if x else ''}" for x in lines]


def patch_source(reg: Register, rel: str, wanted: dict[str, int]) -> str:
    """Return the text of a source file with the References block of each function."""
    lines = (reg.root / rel).read_text().split("\n")
    for name, index in sorted(wanted.items(), key=lambda kv: -kv[1]):
        top = index
        while lines[top - 1].lstrip().startswith("#[") or (
            lines[top - 1].lstrip().startswith("//")
            and not lines[top - 1].lstrip().startswith("///")
        ):
            top -= 1
        end = top
        while lines[end - 1].lstrip().startswith("///"):
            end -= 1
        start = next((i for i in range(end, top) if lines[i].strip() == "/// # References"), top)
        indent = lines[index][: len(lines[index]) - len(lines[index].lstrip())]
        lines[start:top] = rustdoc_block(reg, name, indent)
    return "\n".join(lines)


def bib_text(reg: Register) -> str:
    """Return the BibTeX file."""
    out = []
    for key, work in reg.works.items():
        kind = {"book": "book", "paper": "inproceedings"}.get(work.get("kind"), "misc")
        fields = {
            "author": " and ".join(work.get("authors", [])),
            "title": work.get("title"),
            "year": work.get("year"),
            "booktitle": work.get("container"),
            "publisher": work.get("publisher"),
            "doi": work.get("doi"),
            "url": work.get("url"),
        }
        body = "".join(f"  {k} = {{{v}}},\n" for k, v in fields.items() if v)
        out.append(f"@{kind}{{{key},\n{body}}}\n")
    return "\n".join(out)


def page_text(reg: Register) -> str:
    """Return the page of works, the functions that use them and the read state."""
    out = [
        "# Bibliography",
        "",
        "Each work, the functions that use it and whether the work was read.",
        "",
    ]
    for key, work in reg.works.items():
        out += [
            f"## {key}",
            "",
            (
                f"{', '.join(work.get('authors', []))} ({work.get('year')}), {work.get('title')}. "
                f"Publication data checked: {work.get('checked')}."
            ),
            "",
        ]
        for name, entry in reg.funcs.items():
            for ref in entry.get("refs", []):
                if ref.get("work") == key:
                    out.append(
                        f"- `{name}`: {ref.get('locator')}; {READ_WORDS.get(ref.get('read'))}"
                    )
        out.append("")
    return "\n".join(out)


def page_functions(reg: Register, text: str) -> str:
    """Put one Sources line at the end of each function section of the functions page.

    The first line of the section of a withdrawn function says so.
    """
    lines = text.split("\n")
    out: list[str] = []
    current = ""
    drop_blank = False
    for line in (*lines, "## end"):
        if drop_blank and not line.strip():
            drop_blank = False
            continue
        drop_blank = False
        if line.startswith("**Withdrawn:**"):
            drop_blank = True
            continue
        if re.match(r"#{1,4} ", line):
            if current in reg.funcs:
                while out and not out[-1].strip():
                    out.pop()
                out += ["", f"**Sources:** {sources_text(reg, current)}", ""]
            current = line.lstrip("# ").strip("` ").split()[0] if line.startswith("### ") else ""
        if not line.startswith("**Sources:**"):
            out.append(line)
            if current in reg.withdrawn and line.startswith("### "):
                out += ["", WITHDRAWN_LINE]
    return "\n".join(out[:-1])


def counts(reg: Register) -> str:
    """Return the README line with the true counts."""
    names = list(reg.public())
    closed = sum(n in reg.withdrawn for n in names)
    done = sum(reg.complete(n) for n in names if n not in reg.withdrawn)
    gaps = len(names) - closed - done
    return (
        f"Bibliography: of {len(names)} public functions of the listed modules, "
        f"{done} show a complete "
        f"source and method, {gaps} are gaps and {closed} are closed; see "
        "[docs/pages/bibliography.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/bibliography.md)."
    )


def readme_text(reg: Register) -> str:
    """Return the README with its one Bibliography line after the list of features."""
    lines: list[str] = []
    for x in (reg.root / "README.md").read_text().split("\n"):
        if not x.startswith("Bibliography: ") and not (x == "" and lines[-1:] == ["\0"]):
            lines.append(x)
        elif x.startswith("Bibliography: "):
            lines.append("\0")
    lines = [x for x in lines if x != "\0"]
    at = next(i for i, x in enumerate(lines) if x.startswith("- One dependency only")) + 1
    return "\n".join([*lines[:at], "", counts(reg), *lines[at:]])


def outputs(reg: Register) -> dict[str, str]:
    """Return the text of each written file."""
    files = {
        "docs/bibliography/works.bib": bib_text(reg),
        "docs/pages/bibliography.md": page_text(reg),
    }
    page = reg.root / "docs/pages/functions.md"
    if page.exists():
        files["docs/pages/functions.md"] = page_functions(reg, page.read_text())
    if (reg.root / "README.md").exists():
        files["README.md"] = readme_text(reg)
    by_file: dict[str, dict[str, int]] = {}
    for name, (rel, index) in reg.public().items():
        if reg.entry(name) is not None:
            by_file.setdefault(rel, {})[name] = index
    for rel, wanted in by_file.items():
        files[rel] = patch_source(reg, rel, wanted)
    return files


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    mode = argv[1] if len(argv) > 1 else ""
    root = Path(argv[2]) if len(argv) > 2 else Path(__file__).resolve().parents[1]
    reg = Register(root)
    faults = check_entries(reg)
    if mode == "--write":
        for rel, text in outputs(reg).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text)
    elif mode == "--check":
        faults += [
            f"{rel}: differs from `--write`; run tools/bibliography.py --write"
            for rel, text in outputs(reg).items()
            if not (root / rel).exists() or (root / rel).read_text() != text
        ]
    else:
        faults.append("usage: bibliography.py --check | --write [root]")
    for fault in faults:
        sys.stderr.write(f"bibliography: {fault}\n")
    return 1 if (faults and mode == "--check") or mode not in {"--check", "--write"} else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
