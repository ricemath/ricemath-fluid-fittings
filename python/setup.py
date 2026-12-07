"""Build the Rust C library and put it inside the platform wheel of pyrmfluidfittings."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-fluid-fittings-capi"


def library_name() -> str:
    """Return the shared library file name of this platform."""
    if sys.platform == "win32":
        return "ricemath_fluid_fittings_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_fluid_fittings_capi.dylib"
    return "libricemath_fluid_fittings_capi.so"


class BuildWithLibrary(build_py):
    """Run cargo, then copy the C library into the build copy of the package."""

    def run(self) -> None:
        """Build the Python files and the C library."""
        super().run()
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            ["cargo", "build", "--release", "--locked", "--manifest-path", manifest, "-p", CRATE]
        )
        triple = os.environ.get("CARGO_BUILD_TARGET", "")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target/release"
        source = release / library_name()
        if not source.is_file():
            msg = f"cargo build did not make {source}"
            raise FileNotFoundError(msg)
        destination = Path(self.build_lib) / "pyrmfluidfittings" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: the library is native, the Python code is not."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag, drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with native content, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report native content."""
        return True


setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
)
