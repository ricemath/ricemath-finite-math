# Copyright (c) 2026 Kevin J. Rice
"""Check the executable example and the documented public API."""

import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_finite_math as fm

eq, ok = TestCase().assertEqual, TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[2]


def test_example() -> None:
    """Given the example, when run, then stdout equals the marked document block."""
    document = (ROOT / "docs/python.md").read_text()
    marker = "<!-- expected output of python/examples/example.py -->"
    expected = document.split(marker, 1)[1].split("```text\n", 1)[1].split("```", 1)[0]
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    eq(result.stdout, expected)
    eq(result.stderr, "")


def test_documented_api() -> None:
    """Given the public API, when documented, then every export and section appears."""
    document = (ROOT / "docs/python.md").read_text()
    for section in (
        "Status",
        "Why ctypes",
        "Setup",
        "API",
        "Arrays",
        "Threads",
        "Equal bits",
        "Example",
    ):
        ok(f"## {section}\n" in document, section)
    api = document.split("## API\n", 1)[1].split("## Arrays\n", 1)[0]
    for name in vars(fm)["__all__"]:
        ok(f"`{name}`" in api, name)
