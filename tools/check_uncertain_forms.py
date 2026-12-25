"""Fail when an in-scope function has no _u or _propagate form in the C header.

Usage: check_uncertain_forms.py [scope_page] [include_dir]
Reads only the scope page and the headers in the include directory.
"""

import re
import sys
from pathlib import Path

ROW = re.compile(r"^\| `([a-z0-9_]+)` \| (in scope|out of scope) \|")

# These take a discrete enum argument (meter or taps), so the C header gives them
# only the _propagate form and no measured _u form.
PROPAGATE_ONLY = ("mass_flow", "differential_pressure", "orifice_coefficient")


def scope_rows(path: str) -> dict[str, bool]:
    """Return a map from function name to the in-scope flag."""
    rows = {}
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        match = ROW.match(line)
        if match:
            rows[match.group(1)] = match.group(2) == "in scope"
    return rows


def header_text(include_dir: str) -> str:
    """Join the text of every header in the directory."""
    parts = [
        item.read_text(encoding="utf-8")
        for item in sorted(Path(include_dir).iterdir())
        if item.name.endswith(".h")
    ]
    return "\n".join(parts)


def has_u(text: str, base: str) -> bool:
    """Tell whether the header declares the _u form of the base name."""
    return re.search(r"\brm_fluid_?fittings_" + re.escape(base) + r"_u\(", text) is not None


def has_propagate(text: str, base: str) -> bool:
    """Tell whether the header declares the _propagate form of the base name."""
    pattern = (
        r"\brm_fluid_?fittings_"
        + re.escape(base)
        + r"_propagate\(|\bRM_FF_PROPAGATE\("
        + re.escape(base)
        + r"\)"
    )
    return re.search(pattern, text) is not None


def missing(rows: dict[str, bool], text: str) -> list[str]:
    """List the in-scope names that have no form in the header text."""
    found = []
    for name, in_scope in rows.items():
        if not in_scope:
            continue
        if name.endswith("_u"):
            base = name[:-2]
            ok = has_propagate(text, base) if base in PROPAGATE_ONLY else has_u(text, base)
            if not ok:
                found.append(name)
        elif name.endswith("_propagate"):
            if not has_propagate(text, name[: -len("_propagate")]):
                found.append(name)
        elif not (has_u(text, name) or has_propagate(text, name)):
            found.append(name)
    return found


def main(argv: list[str]) -> int:
    """Run the check and return the exit status."""
    page = argv[1] if len(argv) > 1 else "docs/uncertainty-scope.md"
    include = argv[2] if len(argv) > 2 else "capi/include"
    rows = scope_rows(page)
    if not rows:
        print("check_uncertain_forms: no rows in " + page)
        return 1
    gone = missing(rows, header_text(include))
    for name in gone:
        print("check_uncertain_forms: in scope but no C form in the header: " + name)
    return 1 if gone else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
