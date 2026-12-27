# Copyright (c) 2026 Kevin J. Rice
"""Given the type stub, verify its public names, members and IntEnum members on the built package."""

import ast
from pathlib import Path
from typing import Any

import pyrmathfinitemath as fm

STUB = Path(__file__).resolve().parents[2] / "pyrmathfinitemath" / "__init__.pyi"


def _check_top(node: Any, package: object, found: list[str]) -> None:
    """Record a public top-level name that the package lacks."""
    public = isinstance(
        node, (ast.ClassDef, ast.FunctionDef)
    ) and not node.name.startswith("_")
    if public and not hasattr(package, node.name):
        found.append(f"missing name {node.name}")


def _check_item(
    cname: str, cls: type, is_enum: bool, item: Any, found: list[str]
) -> None:
    """Record a missing method or field of a stub class, or a non-int IntEnum member."""
    if isinstance(item, ast.FunctionDef) and not hasattr(cls, item.name):
        found.append(f"missing method {cname}.{item.name}")
    is_field = isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name)
    if (
        is_field
        and not hasattr(cls, item.target.id)
        and not issubclass(cls, BaseException)
    ):
        found.append(f"missing field {cname}.{item.target.id}")
    if is_enum and isinstance(item, ast.Assign):
        value = item.value
        if not (isinstance(value, ast.Constant) and type(value.value) is int):
            found.append(f"member {cname} is not an int")


def problems(source: str, package: object = fm) -> list[str]:
    """Return the stub names that the package lacks or that break the IntEnum rule."""
    found: list[str] = []
    for node in ast.parse(source).body:
        _check_top(node, package, found)
        if not isinstance(node, ast.ClassDef) or not hasattr(package, node.name):
            continue
        cls = getattr(package, node.name)
        is_enum = any(isinstance(b, ast.Name) and b.id == "IntEnum" for b in node.bases)
        for item in node.body:
            _check_item(node.name, cls, is_enum, item, found)
    return found


def test_real_stub_has_no_problems() -> None:
    """Given the shipped stub, when checked against the built package, then nothing is missing."""
    assert not problems(STUB.read_text(encoding="utf-8"))


def test_missing_name_is_found() -> None:
    """Given a changed stub with an extra public name, when checked, then the name is reported."""
    changed = (
        STUB.read_text(encoding="utf-8")
        + "\ndef no_such_function(x: float) -> float: ...\n"
    )
    assert "missing name no_such_function" in problems(changed)


def test_missing_field_is_found() -> None:
    """Given a changed stub with an extra field in Period, when checked, then it is reported."""
    text = STUB.read_text(encoding="utf-8").replace(
        "class Period:\n", "class Period:\n    ghost: int\n", 1
    )
    assert "missing field Period.ghost" in problems(text)


def test_non_int_member_is_found() -> None:
    """Given a changed stub whose IntEnum member is a string, when checked, then it is reported."""
    text = STUB.read_text(encoding="utf-8").replace("END = 0", 'END = "0"', 1)
    assert "member When is not an int" in problems(text)
