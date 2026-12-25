# Copyright (c) 2026 Kevin J. Rice
"""Given the installed extension, verify signatures, types and isolated metadata."""

import ast
import inspect
import tomllib
from pathlib import Path
from unittest import TestCase

from pyrmathfinitemath import _native_pyo3 as fm

ok = TestCase().assertTrue
PACKAGE = Path(__file__).resolve().parents[1]


def test_public_contract() -> None:
    """Given public names, when inspected, then stubs match and version agrees."""
    tree = ast.parse((PACKAGE / "ricemath_finite_math_pyo3.pyi").read_text())
    functions = {
        node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)
    }
    names = {node.name for node in tree.body if isinstance(node, ast.ClassDef)}
    names.update(functions)
    names.update(node.id for node in ast.walk(tree) if isinstance(node, ast.Name))
    for name in vars(fm)["__all__"]:
        ok(name in names)
        value = getattr(fm, name)
        if inspect.isbuiltin(value):
            ok(
                list(inspect.signature(value).parameters)
                == [arg.arg for arg in functions[name].args.args],
            )
    cargo = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    ok(fm.__version__ == cargo["package"]["version"])
    ok(fm.When.END == 0)
    ok(fm.When.BEGIN == 1)
    for name in names:
        if name.endswith("Error") and name != "FiniteMathError":
            ok(issubclass(getattr(fm, name), fm.FiniteMathError))


def test_lock_isolation() -> None:
    """Given lockfiles, when listed, then only approved dependencies were added."""
    root = PACKAGE.parents[1]
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text())
    base = tomllib.loads((root / "Cargo.lock").read_text())
    approved = {
        "heck",
        "libc",
        "once_cell",
        "portable-atomic",
        "proc-macro2",
        "pyo3",
        "pyo3-build-config",
        "pyo3-ffi",
        "pyo3-macros",
        "pyo3-macros-backend",
        "quote",
        "syn",
        "target-lexicon",
        "unicode-ident",
    }
    existing = {row["name"] for row in base["package"]}
    ok(
        all(
            row["name"] in existing | approved
            for row in lock["package"]
            if "source" in row
        )
    )
    cargo = tomllib.loads((root / "Cargo.toml").read_text())
    ok("python/pyo3" in cargo["workspace"]["exclude"])
