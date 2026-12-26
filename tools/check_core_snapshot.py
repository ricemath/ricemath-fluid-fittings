"""Check the vendored copy of ricemath-core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder] | --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails and is named.
"""

import hashlib
import os
import shutil
import sys
from pathlib import Path

DEFAULT = Path("vendor/generated/num-core")


def check(folder: Path) -> list[str]:
    """Return a list of faults for the folder."""
    snap = folder / "SNAPSHOT"
    try:
        lines = snap.read_text(encoding="utf-8").splitlines()
    except OSError:
        return [f"{snap}: missing"]
    want: dict[str, str] = {}
    for line in lines:
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            want[parts[2]] = parts[1]
    return _listed(folder, want) + _extra(folder, want)


def _listed(folder: Path, want: dict[str, str]) -> list[str]:
    """Faults of the files that SNAPSHOT lists."""
    faults = []
    for rel, digest in sorted(want.items()):
        path = folder / rel
        if path.is_symlink():
            faults.append(f"{rel}: is a link")
        elif not path.is_file():
            faults.append(f"{rel}: missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            faults.append(f"{rel}: changed")
    return faults


def _extra(folder: Path, want: dict[str, str]) -> list[str]:
    """Faults of the files and links that SNAPSHOT does not list."""
    faults = []
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if rel in want or rel == "SNAPSHOT":
            continue
        if full.is_symlink():
            faults.append(f"{rel}: is a link")
        elif full.is_file():
            faults.append(f"{rel}: extra file")
    return faults


def self_test() -> int:
    """Change, remove, add and link a file in copies below target/."""
    base = Path("target") / "core-snapshot-selftest"
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    for case in ("changed", "missing", "extra", "link"):
        copy = base / case
        shutil.copytree(DEFAULT, copy)
        target = copy / "src" / "lib.rs"
        if case == "changed":
            with target.open("ab") as handle:
                handle.write(b" ")
        elif case == "missing":
            target.unlink()
        elif case == "extra":
            (copy / "src" / "extra.rs").write_text("", encoding="utf-8")
        else:
            target.unlink()
            target.symlink_to((DEFAULT / "src" / "lib.rs").resolve())
        faults = check(copy)
        if not any("lib.rs" in f or "extra.rs" in f for f in faults):
            sys.stderr.write(f"self-test: case {case} was not found: {faults}\n")
            return 1
    shutil.rmtree(base, ignore_errors=True)
    sys.stdout.write("self-test: ok\n")
    return 0


def main(argv: list[str]) -> int:
    """Run the check."""
    given = Path(argv[1]).resolve() if len(argv) > 1 and argv[1] != "--self-test" else None
    root = Path(__file__).resolve().parent.parent
    # Paths below are relative to the repository root.
    os.chdir(root)
    if argv[1:] == ["--self-test"]:
        return self_test()
    faults = check(given or DEFAULT)
    for fault in faults:
        sys.stderr.write(f"core snapshot: {fault}\n")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
