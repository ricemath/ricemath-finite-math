# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it into the platform wheel."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent
CRATE = "ricemath-finite-math-capi"


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_finite_math_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_finite_math_capi.dylib"
    return "libricemath_finite_math_capi.so"


class BuildPyWithLibrary(build_py):
    """Run cargo, then copy the C library into the build copy of the package."""

    def run(self) -> None:
        """Build the Python files and add the C library to pyrmfinitemath/_lib/."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmfinitemath wheel"
            raise RuntimeError(message)
        command = [cargo, "build", "--release", "--locked", "-p", CRATE]
        subprocess.run(command, cwd=ROOT, check=True)  # noqa: S603 - fixed cargo argument list
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmfinitemath" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / source.name)


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel carries a native library."""
        return True


setup(
    cmdclass={"build_py": BuildPyWithLibrary},
    distclass=BinaryDistribution,
    options={"build": {"build_base": str(ROOT / "target" / "python-build")}},
)
