"""Build the C library with cargo and put it in the wheel as `pyrmdimensional/_lib/`."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
BUILD = ROOT / "target" / "python-build"


def library_name() -> str:
    """Give the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_dimensional_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_dimensional_capi.dylib"
    return "libricemath_dimensional_capi.so"


class BuildWithLibrary(build_py):
    """Run cargo in the repository root and copy the library into the build copy."""

    def run(self) -> None:
        """Build the Python files, then the C library, then copy the library."""
        super().run()
        cargo = os.environ.get("CARGO", "cargo")
        manifest = ["--manifest-path", str(ROOT / "Cargo.toml")]
        self.spawn(
            [cargo, "build", "--release", "--locked", *manifest, "-p", "ricemath-dimensional-capi"]
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        destination = Path(self.build_lib) / "pyrmdimensional" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / library_name(), destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: any Python 3, no ABI, one platform."""

    def finalize_options(self) -> None:
        """Mark the wheel as not pure: it holds the C library, so it is never `-any`."""
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and replace the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


BUILD.mkdir(parents=True, exist_ok=True)
setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
)
