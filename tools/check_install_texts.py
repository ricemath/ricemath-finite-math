#!/usr/bin/env python3
"""Check registry install wording on user pages."""

from __future__ import annotations

import argparse
import json
import re
import tomllib
from pathlib import Path

REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+"
    r"(?:nuget(?:\.org)?|maven\s+central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)
GENERIC_ABSENCE = re.compile(
    r"\b(?:package|crate|release)\b[^\n.]{0,100}\bnot\s+published\b"
    r"|\bnot\s+published\b[^\n.]{0,100}\b(?:package|crate|release)\b",
    re.IGNORECASE,
)
PACKAGE_INDEX_ABSENCE = re.compile(
    r"\b(?:package|crate)\b[^\n.]{0,100}\bnot\s+in\s+a\s+package\s+(?:index|registry)\b",
    re.IGNORECASE,
)
CONDITION = "If the registry does not have this version, build it from the source:"


def problems_for(text: str, name: str) -> list[str]:
    """Return registry absence statements found in one user page."""
    problems: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        if name == "python/README.md" and line.lstrip().startswith("|") and "PyPI" in line:
            continue
        if (
            REGISTRY_ABSENCE.search(line)
            or GENERIC_ABSENCE.search(line)
            or PACKAGE_INDEX_ABSENCE.search(line)
        ):
            problems.append(f"{name}:{number}: registry availability must not be stated as absent")
    return problems


def check_install_order(root: Path) -> list[str]:
    """Check package install commands and build instructions against project metadata."""
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    version = cargo["version"]
    csharp_values = _xml_values(root / "csharp/src/RiceMath.FiniteMath.csproj")
    pom_values = _xml_values(root / "java/pom.xml")
    npm = json.loads((root / "wasm/js/package.json").read_text(encoding="utf-8"))
    if (
        csharp_values.get("Version") != version
        or pom_values.get("version") != version
        or npm.get("version") != version
    ):
        return ["package project versions must match Cargo.toml"]
    expected = {
        "csharp/README.md": f"dotnet add package {csharp_values['PackageId']}",
        "java/README.md": f"<artifactId>{pom_values['artifactId']}</artifactId>",
        "wasm/js/README.md": f"npm install {npm['name']}@{version}",
    }
    errors: list[str] = []
    for relative, command in expected.items():
        path = root / relative
        text = path.read_text(encoding="utf-8")
        command_at = text.find(command)
        condition_at = text.find(CONDITION)
        if (
            command_at < 0
            or condition_at < 0
            or command_at > condition_at
        ):
            errors.append(
                f"{relative}: install command must come before the source-build condition"
            )
        elif relative == "wasm/js/README.md":
            if "WebAssembly guide" not in text[condition_at:]:
                errors.append(f"{relative}: source-build steps must follow the condition")
        elif (
            text.find("From the source", condition_at) < 0
            and text.find("To build from the source", condition_at) < 0
            and relative != "csharp/README.md"
        ):
            errors.append(f"{relative}: source-build steps must follow the condition")
    java = (root / "java/README.md").read_text(encoding="utf-8")
    gradle = f"implementation '{pom_values['groupId']}:{pom_values['artifactId']}:{version}'"
    if gradle not in java:
        errors.append("java/README.md: Gradle install command is missing")
    return errors


def user_pages(root: Path) -> list[Path]:
    """Return Markdown pages intended for package users."""
    pages = [root / "README.md"]
    for folder in ("docs", "csharp", "vb", "java", "kotlin", "perl", "wasm", "python", "excel"):
        pages.extend((root / folder).rglob("*.md"))
    return sorted({path for path in pages if path.is_file()})


def _xml_values(path: Path) -> dict[str, str]:
    """Read simple leaf values from trusted local package project files."""
    text = path.read_text(encoding="utf-8")
    values: dict[str, str] = {}
    for key, value in re.findall(r"<([A-Za-z][\w.-]*)>([^<]*)</\1>", text):
        values.setdefault(key, value)
    return values


def self_test() -> None:
    """Check representative accepted and rejected install text."""
    phrase = "The package is not on NuGet yet."
    found = problems_for(phrase, "sample.md")
    if len(found) != 1 or "sample.md" not in found[0]:
        message = "self-test failed: registry absence must name the page"
        raise SystemExit(message)
    if problems_for("Use `dotnet add package RiceMath.FiniteMath`.", "sample.md"):
        message = "self-test failed: install command was rejected"
        raise SystemExit(message)
    if problems_for("| Other platforms | source package | not on PyPI yet |", "python/README.md"):
        message = "self-test failed: platform availability table was rejected"
        raise SystemExit(message)
    print("install text check self-test: OK")


def main() -> int:
    """Run install-text checks and return a process status."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    if args.self_test:
        self_test()
    errors = check_install_order(root)
    for path in user_pages(root):
        page_text = path.read_text(encoding="utf-8")
        page_name = path.relative_to(root).as_posix()
        errors.extend(problems_for(page_text, page_name))
    if errors:
        print("\n".join(errors))
        return 1
    print("install texts: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
