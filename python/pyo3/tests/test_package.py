# Copyright (c) 2026 Kevin J. Rice
"""Given the installed extension, verify signatures, types and isolated metadata."""

import ast
import inspect
import tomllib
from pathlib import Path

import ricemath_finite_math_pyo3 as fm

PACKAGE = Path(__file__).resolve().parents[1]


def test_public_contract() -> None:
    """Given public names, when inspected, then stubs match and version agrees."""
    tree = ast.parse((PACKAGE / "ricemath_finite_math_pyo3.pyi").read_text())
    names = {node.name: node for node in tree.body if hasattr(node, "name")}
    for name in dir(fm):
        if name.startswith("_"):
            continue
        assert name in names
        value = getattr(fm, name)
        if inspect.isbuiltin(value):
            assert list(inspect.signature(value).parameters) == [
                arg.arg for arg in names[name].args.args
            ]
    cargo = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    assert fm.__version__ == cargo["package"]["version"]
    assert any(isinstance(node, ast.AnnAssign) for node in tree.body)
    assert fm.When.END == 0
    assert fm.When.BEGIN == 1
    for name in names:
        if name.endswith("Error") and name != "FiniteMathError":
            assert issubclass(getattr(fm, name), fm.FiniteMathError)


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
    assert all(row["name"] in existing | approved for row in lock["package"] if "source" in row)
    cargo = tomllib.loads((root / "Cargo.toml").read_text())
    assert "python/pyo3" in cargo["workspace"]["exclude"]
