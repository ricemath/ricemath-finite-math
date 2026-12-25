# Copyright (c) 2026 Kevin J. Rice
"""Check the package page on PyPI: the README examples, its links and the metadata."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from unittest import TestCase

eq, ok = TestCase().assertEqual, TestCase().assertTrue
PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
PAIR = re.compile(
    r"```python\n((?:(?!```).)*?)```\n\nOutput:\n\n```text\n(.*?)```", re.DOTALL
)


def test_example_output() -> None:
    """Given the README, when each Python example runs, then it prints the block after it."""
    pairs = PAIR.findall(README)
    ok(len(pairs) >= 42, len(pairs))
    env = os.environ | {"PYTHONPATH": str(PYTHON)} | {"PYTHONDONTWRITEBYTECODE": "1"}
    for code, expected in pairs:
        result = subprocess.run(
            [sys.executable, "-"],
            input=code,
            check=False,
            capture_output=True,
            text=True,
            timeout=10,
            env=env,
        )
        eq(result.stderr, "", code)
        eq(result.stdout, expected, code)


def test_sections() -> None:
    """Given the README, when read, then the title and sections are in order."""
    eq(README.splitlines()[0], "# pyrmathfinitemath")
    eq(
        re.findall(r"^## (.+)$", README, re.MULTILINE),
        [
            "Install",
            "Quick start",
            "Functions",
            "Uncertain inputs",
            "Errors",
            "Number types",
            "Accuracy",
            "Release notes",
            "Help",
        ],
    )
    ok("pip install pyrmathfinitemath\n" in README)


def test_each_function_has_a_section() -> None:
    """Given the type stubs, when compared, then each public function has a full section."""
    stub = (PYTHON / "pyrmathfinitemath" / "__init__.pyi").read_text(encoding="utf-8")
    names = re.findall(r"^def ([a-z]\w*)", stub, re.MULTILINE)
    names = [n for n in names if not n.endswith("_f32")]
    ok(len(names) >= 42, len(names))
    labels = (
        "In plain words",
        "Call",
        "Inputs",
        "Result",
        "Errors",
        "Example",
        "Method",
    )
    for name in names:
        pattern = rf"^### `{name}`\n(.*?)(?=^##|\Z)"
        match = re.search(pattern, README, re.MULTILINE | re.DOTALL)
        assert match is not None, name
        for label in labels:
            ok(f"**{label}:**" in match.group(1), f"{name} {label}")
        ok(f"](#{name})" in README, name)


def test_text() -> None:
    """Given the README, when read, then links are absolute and no repository text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    ok(links)
    for link in links:
        ok(link.startswith(("https://", "#")), link)
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        ok(text not in README.lower(), text)


def test_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README and the project links."""
    source = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    ok('\nreadme = "README.md"\n' in source)
    project = tomllib.loads(source)["project"]
    ok(len(project["description"]) <= 120, project["description"])
    ok(project["keywords"])
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        ok(
            project["urls"][key].startswith(
                "https://github.com/ricemath/ricemath-finite-math"
            ),
            key,
        )
