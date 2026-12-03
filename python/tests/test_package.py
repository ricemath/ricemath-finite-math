# Copyright (c) 2026 Kevin J. Rice
"""Given package metadata and stubs, verify the public contract and loader."""

import ast
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_finite_math as fm


def _equal(actual: object, expected: object) -> None:
    """Fail with both values without conflicting assertion lint rules."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def test_public_contract() -> None:
    """Given exports, when inspected, then stubs match names and parameters."""
    root = Path(__file__).resolve().parents[2]
    stub = ast.parse((root / "python/ricemath_finite_math/__init__.pyi").read_text())
    names = {}
    for node in stub.body:
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            names[node.name] = node
        elif isinstance(node, ast.ImportFrom):
            names.update({alias.asname or alias.name: node for alias in node.names})
        elif isinstance(node, ast.AnnAssign):
            names[node.target.id] = node
    for name in fm.__all__:
        _equal(expected=True, actual=name in names)
        if inspect.isfunction(getattr(fm, name)):
            _equal(
                list(inspect.signature(getattr(fm, name)).parameters),
                [arg.arg for arg in names[name].args.args],
            )
    _equal(
        fm.__version__,
        re.search(r'^version = "([^"]+)"', (root / "Cargo.toml").read_text(), re.MULTILINE)[1],
    )
    _equal(expected=True, actual=(root / "python/ricemath_finite_math/py.typed").is_file())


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
    _equal(expected=True, actual=result.returncode != 0)
    _equal(
        expected=True,
        actual=all(
            text in result.stderr
            for text in ("LibraryNotFoundError", missing, "repository default=")
        ),
    )
