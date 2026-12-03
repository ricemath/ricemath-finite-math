# Copyright (c) 2026 Kevin J. Rice
"""Given package metadata and stubs, verify the public contract and loader."""

import ast
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_finite_math as fm

eq, ok = TestCase().assertEqual, TestCase().assertTrue


def test_public_contract() -> None:
    """Given exports, when inspected, then stubs match names and parameters."""
    root = Path(__file__).resolve().parents[2]
    stub = ast.parse((root / "python/ricemath_finite_math/__init__.pyi").read_text())
    names = {getattr(node, "name", getattr(node, "id", "")): node for node in ast.walk(stub)}
    for name in fm.__all__:
        ok(name in names)
        if inspect.isfunction(getattr(fm, name)):
            eq(
                list(inspect.signature(getattr(fm, name)).parameters),
                [arg.arg for arg in names[name].args.args],
            )
    eq(
        fm.__version__,
        re.search('^version = "([^"]+)"', (root / "Cargo.toml").read_text(), re.MULTILINE)[1],
    )
    ok((root / "python/ricemath_finite_math/py.typed").is_file())


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit library, when imported, then identify both paths."""
    missing = str(tmp_path / "absent-library")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_finite_math"],
        env=os.environ | {"RICEMATH_FINITE_MATH_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    ok(result.returncode != 0)
    for text in ("LibraryNotFoundError", missing, "repository default="):
        ok(text in result.stderr)
