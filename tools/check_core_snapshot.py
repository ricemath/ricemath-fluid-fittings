"""Check the vendored copy of ricemath-core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder] | --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails and is named.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    """Return a list of faults for the folder."""
    faults = []
    snap = os.path.join(folder, "SNAPSHOT")
    try:
        with open(snap, encoding="utf-8") as handle:
            lines = handle.read().splitlines()
    except OSError:
        return [f"{snap}: missing"]
    want = {}
    for line in lines:
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            want[parts[2]] = parts[1]
    for rel, digest in sorted(want.items()):
        path = os.path.join(folder, rel)
        if os.path.islink(path):
            faults.append(f"{rel}: is a link")
        elif not os.path.isfile(path):
            faults.append(f"{rel}: missing")
        else:
            with open(path, "rb") as handle:
                if hashlib.sha256(handle.read()).hexdigest() != digest:
                    faults.append(f"{rel}: changed")
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                if rel not in want:
                    faults.append(f"{rel}: is a link")
            elif os.path.isfile(full) and rel != "SNAPSHOT" and rel not in want:
                faults.append(f"{rel}: extra file")
    return faults


def self_test():
    """Change, remove, add and link a file in copies below target/."""
    base = os.path.join("target", "core-snapshot-selftest")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(base)
    cases = ["changed", "missing", "extra", "link"]
    for case in cases:
        copy = os.path.join(base, case)
        shutil.copytree(DEFAULT, copy)
        target = os.path.join(copy, "src", "lib.rs")
        if case == "changed":
            with open(target, "ab") as handle:
                handle.write(b" ")
        elif case == "missing":
            os.remove(target)
        elif case == "extra":
            with open(os.path.join(copy, "src", "extra.rs"), "w", encoding="utf-8") as handle:
                handle.write("")
        else:
            os.remove(target)
            os.symlink(os.path.abspath(os.path.join(DEFAULT, "src", "lib.rs")), target)
        faults = check(copy)
        if not any("lib.rs" in f or "extra.rs" in f for f in faults):
            print(f"self-test: case {case} was not found: {faults}", file=sys.stderr)
            return 1
    shutil.rmtree(base, ignore_errors=True)
    print("self-test: ok")
    return 0


def main(argv):
    """Run the check."""
    given = os.path.abspath(argv[1]) if len(argv) > 1 and argv[1] != "--self-test" else None
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = given or DEFAULT
    faults = check(folder)
    for fault in faults:
        print(f"core snapshot: {fault}", file=sys.stderr)
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
