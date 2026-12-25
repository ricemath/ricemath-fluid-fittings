#!/usr/bin/env python3
"""Fail when a function that the scope page names as in scope has no _u or _propagate form in the C header.

Usage: check_uncertain_forms.py [scope_page] [include_dir]
Reads only the scope page and the headers in the include directory.
"""
import os
import re
import sys

ROW = re.compile(r"^\| `([a-z0-9_]+)` \| (in scope|out of scope) \|")


# These take a discrete enum argument (meter or taps), so the C header gives them
# only the _propagate form and no measured _u form.
PROPAGATE_ONLY = ("mass_flow", "differential_pressure", "orifice_coefficient")


def scope_rows(path):
    rows = {}
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            match = ROW.match(line)
            if match:
                rows[match.group(1)] = match.group(2) == "in scope"
    return rows


def header_text(include_dir):
    parts = []
    for name in sorted(os.listdir(include_dir)):
        if name.endswith(".h"):
            with open(os.path.join(include_dir, name), encoding="utf-8") as handle:
                parts.append(handle.read())
    return "\n".join(parts)


def has_u(text, base):
    return re.search(r"\brm_fluid_?fittings_" + re.escape(base) + r"_u\(", text) is not None


def has_propagate(text, base):
    pattern = r"\brm_fluid_?fittings_" + re.escape(base) + r"_propagate\(|\bRM_FF_PROPAGATE\(" + re.escape(base) + r"\)"
    return re.search(pattern, text) is not None


def missing(rows, text):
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


def main(argv):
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
