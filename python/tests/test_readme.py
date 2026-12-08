# Copyright (c) 2026 Kevin J. Rice
"""Check the package page on PyPI: the README example, its links and the metadata."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path
from unittest import TestCase

eq, ok = TestCase().assertEqual, TestCase().assertTrue
PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")


def test_example_output() -> None:
    """Given the README, when its first Python block runs, then it prints the next block."""
    code, rest = README.split("```python\n", 1)[1].split("```", 1)
    expected = rest.split("```text\n", 1)[1].split("```", 1)[0]
    result = subprocess.run(
        [sys.executable, "-"],
        input=code,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    eq(result.stdout, expected)


def test_sections() -> None:
    """Given the README, when read, then the title and sections are in order."""
    eq(README.splitlines()[0], "# pyrmathfinitemath")
    eq(
        re.findall(r"^## (.+)$", README, re.MULTILINE),
        [
            "Install",
            "Example",
            "What you can calculate",
            "Errors and number types",
            "Accuracy",
            "Rust core",
            "Licence",
        ],
    )
    ok("pip install pyrmathfinitemath\n" in README)


def test_text() -> None:
    """Given the README, when read, then links are absolute and no repository text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    ok(links)
    for link in links:
        ok(link.startswith("https://"), link)
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        ok(text not in README.lower(), text)


def test_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README and the project links."""
    source = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    ok('\nreadme = "README.md"\n' in source)
    project = tomllib.loads(source)["project"]
    ok(len(project["description"]) <= 120, project["description"])
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        ok(project["urls"][key].startswith("https://"), key)
