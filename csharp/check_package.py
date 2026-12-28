"""Check the NuGet package that the gate packs: metadata, version of Cargo.toml, native library."""

import re
import sys
import zipfile
from pathlib import Path


def problem(spec: str, names: list[str], version: str) -> str | None:
    """Return the first fault of the package contents, or None when it is correct."""
    needed = (
        "<id>RiceMath.FluidFittings</id>",
        "<version>" + version + "</version>",
        '<license type="expression">MIT OR Apache-2.0</license>',
        "<readme>README.md</readme>",
        "<projectUrl>https://ricemath.com/</projectUrl>",
        "https://github.com/ricemath/ricemath-fluid-fittings",
    )
    for text in needed:
        if text not in spec:
            return "nuspec lacks " + text
    if "<dependency " in spec:
        return "the package must have no dependency"
    if not any(n.startswith("runtimes/") and "/native/" in n for n in names):
        return "the package has no native library under runtimes/<rid>/native/"
    if "lib/net10.0/RiceMath.FluidFittings.xml" not in names:
        return "the package has no XML documentation"
    return None


def main() -> int:
    """Check the packed NuGet package against Cargo.toml and return the exit code."""
    cargo = Path("Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', cargo, re.MULTILINE)
    if match is None:
        return fail("Cargo.toml has no version")
    version = match.group(1)
    package = Path("target/nuget/RiceMath.FluidFittings." + version + ".nupkg")
    if not package.is_file():
        return fail(str(package) + " is missing: the package version differs from Cargo.toml")
    with zipfile.ZipFile(package) as archive:
        names = archive.namelist()
        spec = archive.read("RiceMath.FluidFittings.nuspec").decode("utf-8")
    message = problem(spec, names, version)
    if message is not None:
        return fail(message)
    print("nuget package ok: " + package.name)
    return 0


def fail(message: str) -> int:
    """Print the fault to stderr and return the failure exit code."""
    print("check_package: " + message, file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
