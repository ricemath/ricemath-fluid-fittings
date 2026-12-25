"""Check the file list of the Python source package: Rust sources in, built libraries out."""

import sys
import tarfile
from pathlib import Path

REQUIRED = (
    "Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs", "capi/Cargo.toml",
    "capi/src/lib.rs", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
    "python/pyo3/src/keep.rs", "pyproject.toml",
)
BANNED = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")


def problems(names: list[str]) -> list[str]:
    """The faults of a list of archive member names, with the top folder removed."""
    inside = {name.split("/", 1)[1] for name in names if "/" in name}
    found = [f"missing: {need}" for need in REQUIRED if need not in inside]
    found += [f"built file: {name}" for name in sorted(inside) if name.endswith(BANNED)]
    found += ["a _lib/ folder is in the archive"] if any("/_lib/" in f"/{n}" for n in inside) else []
    return found


def main() -> int:
    """Check the one .tar.gz in the folder given as the argument."""
    archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
    if len(archives) != 1:
        sys.stderr.write(f"expected one .tar.gz in {sys.argv[1]}\n")
        return 1
    with tarfile.open(archives[0]) as archive:
        faults = problems(archive.getnames())
    for fault in faults:
        sys.stderr.write(f"{archives[0].name}: {fault}\n")
    return 1 if faults else 0


if __name__ == "__main__":
    raise SystemExit(main())
