"""Checks that each wheel in a folder carries the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

For each *.whl file, the member *.dist-info/licenses/<name> must exist once for each of LICENSE-MIT,
LICENSE-APACHE and NOTICE, and its text must equal the root file. Line ends are compared as LF,
because Windows can change them. Exits 1 when a wheel is missing a file or has a different copy,
and when the folder has no wheel.
"""

import sys
import zipfile
from pathlib import Path

NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = Path(__file__).resolve().parents[2]


def normal(data: bytes) -> bytes:
    """Return the bytes with CRLF line ends changed to LF."""
    return data.replace(b"\r\n", b"\n")


def check_wheel(path: Path) -> list[str]:
    """Return the problems of one wheel; an empty list means it carries the root files."""
    problems = []
    with zipfile.ZipFile(path) as wheel:
        for name in NAMES:
            found = [m for m in wheel.namelist() if m.endswith(".dist-info/licenses/" + name)]
            if len(found) != 1:
                problems.append(
                    f"{path.name}: expected one {name} in dist-info/licenses, found {found}"
                )
                continue
            if normal(wheel.read(found[0])) != normal((ROOT / name).read_bytes()):
                problems.append(f"{path.name}: {name} differs from the root file")
    return problems


def main(argv: list[str]) -> int:
    """Check every wheel of the folder in argv[1]; return the exit status."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    wheels = sorted(Path(argv[1]).glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no .whl file in {argv[1]}", file=sys.stderr)
        return 1
    problems = [p for wheel in wheels for p in check_wheel(wheel)]
    for problem in problems:
        print(f"check_wheel_licences: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
