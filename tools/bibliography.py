"""Check or write the bibliography of the public functions (standard library only).

Usage: bibliography.py --check | --write [root]
The registers are docs/bibliography/works.toml and functions.toml; docs/missing-citations.txt is the
gap list and docs/bibliography/first-gaps.txt holds the gap names at the start (it only gets shorter).
"""

import re
import sys
import tomllib
from pathlib import Path

MODULES = (
    "basis", "batch/kernel", "bend", "contraction", "diffuser", "entrance", "expansion", "flow",
    "nozzle", "orifice", "uncertain", "valve",
)
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READ_WORDS = {"direct": "read directly", "via": "read through another work", "none": "not read"}
READ_RANK = {"none": 0, "via": 1, "direct": 2}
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
        self.withdrawn = {k.split("[")[0] for k in self.table("docs/withdrawn.txt")}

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
            for number, line in enumerate((self.root / rel).read_text().splitlines()):
                if line.startswith("#[cfg(test)]"):
                    break
                owner = (IMPL.match(line) or [None, owner])[1] if line.startswith("impl") else owner
                hit = FN.match(line)
                if hit and not line.lstrip().startswith("//"):
                    found[f"{owner}::{hit.group(2)}" if hit.group(1) else hit.group(2)] = (
                        rel, number)
        return found

    def entry(self, name: str) -> dict | None:
        """Return the entry of a name, or the Type::* entry."""
        return self.funcs.get(name) or self.funcs.get(name.split("::")[0] + "::*" if "::" in name else "")

    def complete(self, name: str, depth: int = 0) -> bool:
        """Say whether a function is complete."""
        entry = self.funcs.get(name)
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
        return [] if ok else [f"{name}: a withdrawn function is kind definition, note withdrawn, no refs"]
    if kind not in KINDS:
        return [f"{name}: kind {kind!r} is not one of {sorted(KINDS)}"]
    if kind == "same-as":
        return [] if entry.get("of") in reg.funcs else [f"{name}: same-as needs `of` = a plain function"]
    path, _, heading = entry.get("method", "").partition("#")
    file = reg.root / path
    if not path or not file.exists() or not re.search(
        rf"^#+ {re.escape(heading)}\s*$", file.read_text(), re.MULTILINE
    ):
        return [f"{name}: method section missing; write `## {heading or name}` in docs/methods/<module>.md"]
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
    for name in reg.first - set(reg.gaps):
        if name in public and not reg.complete(name):
            faults.append(f"{name}: incomplete; keep it in docs/missing-citations.txt")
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
            faults.append(f"{name}: no entry; add [\"{name}\"] to functions.toml, or list it as a gap")
        elif name in reg.funcs and name not in reg.withdrawn:
            if not reg.complete(name) and name not in reg.gaps:
                faults.append(f"{name}: incomplete; add `{name}<TAB>reason` to missing-citations.txt")
    return faults + check_gaps(reg, public) + check_specs(reg)


def check_specs(reg: Register) -> list[str]:
    """A spec citation with `work: key` names a work and does not say more than the register."""
    faults = []
    best = {}
    for entry in reg.funcs.values():
        for ref in entry.get("refs", []):
            best[ref.get("work")] = max(best.get(ref.get("work"), 0), READ_RANK.get(ref.get("read"), 0))
    for spec in sorted((reg.root / "spec").glob("*.yaml")):
        for key, read in re.findall(r"work:\s*(\S+)\s*\n(?:\s+\w+:.*\n)*?\s+read:\s*(\w+)", spec.read_text()):
            if key not in reg.works:
                faults.append(f"{spec.name}: citation names no work: {key}")
            elif READ_RANK.get(read, 0) > best.get(key, 0):
                faults.append(f"{spec.name}: read {read} for {key} is more than the register says")
    return faults


def ref_line(reg: Register, ref: dict) -> str:
    """Describe one ref in plain words."""
    work = reg.works.get(ref.get("work"), {})
    who = ", ".join(work.get("authors", []))
    return (f"{who} ({work.get('year')}), {work.get('title')}: {ref.get('locator')}; "
            f"{ref.get('role')}; {READ_WORDS.get(ref.get('read'), '?')}")


def sources_text(reg: Register, name: str) -> str:
    """One line that says where the method of a function comes from."""
    entry = reg.entry(name) or {}
    if name in reg.withdrawn:
        return "closed; withdrawn (docs/WITHDRAWN.md)."
    parts = [ref_line(reg, r) for r in entry.get("refs", [])]
    if entry.get("kind") in {"derived", "definition"} and not parts:
        parts = [f"{entry['kind']} in this repository"]
    state = "complete" if reg.complete(name) else f"gap: {reg.gaps.get(name, 'no entry')}"
    return f"{'; '.join(parts)}. Method: {entry.get('method', 'none')}. Status: {state}."


def rustdoc_block(reg: Register, name: str, indent: str) -> list[str]:
    """The `# References` lines of one function."""
    lines = ["# References", "", sources_text(reg, name)]
    return [f"{indent}///{(' ' + x) if x else ''}" for x in lines]


def patch_source(reg: Register, rel: str, wanted: dict[str, int]) -> str:
    """Return the text of a source file with the References block of each function."""
    lines = (reg.root / rel).read_text().split("\n")
    for name, index in sorted(wanted.items(), key=lambda kv: -kv[1]):
        top = index
        while lines[top - 1].lstrip().startswith("#[") or (
            lines[top - 1].lstrip().startswith("//") and not lines[top - 1].lstrip().startswith("///")
        ):
            top -= 1
        end = top
        while lines[end - 1].lstrip().startswith("///"):
            end -= 1
        start = next((i for i in range(end, top) if lines[i].strip() == "/// # References"), top)
        indent = lines[index][: len(lines[index]) - len(lines[index].lstrip())]
        lines[start:top] = rustdoc_block(reg, name, indent)
    return "\n".join(lines)
