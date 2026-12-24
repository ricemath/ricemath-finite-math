# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it into the platform wheel."""

import importlib
import os
import shutil
import sys
from pathlib import Path
from typing import Any

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py


def _bdist_wheel_class() -> type:
    """Return the bdist_wheel command class of setuptools, or of wheel before setuptools 70.1."""
    try:
        module = importlib.import_module("setuptools.command.bdist_wheel")
    except ImportError:
        module = importlib.import_module("wheel.bdist_wheel")
    return module.bdist_wheel


bdist_wheel: Any = _bdist_wheel_class()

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
        """Build the Python files and add the C library to pyrmathfinitemath/_lib/."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmathfinitemath wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [
                cargo,
                "build",
                "--release",
                "--locked",
                "--manifest-path",
                manifest,
                "-p",
                CRATE,
            ]
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = (
            ROOT / "target" / triple / "release"
            if triple
            else ROOT / "target" / "release"
        )
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmathfinitemath" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / source.name)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no CPython ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Return the py3, none and platform parts of the wheel tag."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel carries a native library."""
        return True


setup(
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
    options={"build": {"build_base": str(ROOT / "target" / "python-build")}},
)
