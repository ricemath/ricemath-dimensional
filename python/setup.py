"""Build the C library with cargo and put it in the wheel as `pyrmdimensional/_lib/`."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent
BUILD = ROOT / "target" / "python-build"
SUFFIX = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
LIBRARY = f"{'' if sys.platform == 'win32' else 'lib'}ricemath_dimensional_capi{SUFFIX}"


class BuildWithLibrary(build_py):
    """Run cargo in the repository root and copy the library into the build copy."""

    def run(self) -> None:
        """Build the Python files, then the C library, then copy the library."""
        super().run()
        manifest = ["--manifest-path", str(ROOT / "Cargo.toml")]
        cargo = [os.environ.get("CARGO", "cargo"), "build", "--release", "--locked", *manifest]
        self.spawn([*cargo, "-p", "ricemath-dimensional-capi"])
        release = ROOT / "target" / os.environ.get("CARGO_BUILD_TARGET", "") / "release"
        destination = Path(self.build_lib) / "pyrmdimensional" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / LIBRARY, destination / LIBRARY)


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: any Python 3, no ABI, one platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and replace the interpreter and ABI tags."""
        return ("py3", "none", super().get_tag()[2])


# The wheel holds a native library, so the distribution reports extension modules: never `-any`.
PlatformDistribution = type("PlatformDistribution", (Distribution,), {"has_ext_modules": lambda _self: True})
BUILD.mkdir(parents=True, exist_ok=True)
setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
)
