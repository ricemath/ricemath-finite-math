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

import pyrmathfinitemath as fm

eq, ok = TestCase().assertEqual, TestCase().assertTrue


def test_public_contract() -> None:
    """Given exports, when inspected, then stubs match names and parameters."""
    root = Path(__file__).resolve().parents[2]
    stub = ast.parse((root / "python/pyrmathfinitemath/__init__.pyi").read_text())
    names = {getattr(node, "name", getattr(node, "id", "")): node for node in ast.walk(stub)}
    # A name used as an annotation must not hide the stub's own definition.
    names.update({n.name: n for n in stub.body if isinstance(n, ast.FunctionDef)})
    for name in fm.__all__:
        ok(name in names)
        if inspect.isfunction(getattr(fm, name)):
            signature = inspect.signature(getattr(fm, name))
            eq(list(signature.parameters), [arg.arg for arg in names[name].args.args])
    cargo = (root / "Cargo.toml").read_text()
    eq(fm.__version__, re.search('^version = "([^"]+)"', cargo, re.MULTILINE)[1])
    ok((root / "python/pyrmathfinitemath/py.typed").is_file())


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit library, when imported, then identify both paths."""
    missing = str(tmp_path / "absent-library")
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathfinitemath"],
        env=os.environ | {"RICEMATH_FINITE_MATH_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    ok(result.returncode != 0)
    for text in ("LibraryNotFoundError", missing, "repository default="):
        ok(text in result.stderr)
