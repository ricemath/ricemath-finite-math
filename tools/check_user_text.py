"""Check that the text a user reads has no internal words.

Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "FINITEMATH-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "FINITEMATH-".

Scanned: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/ (text outside fenced code blocks), the citation fields of spec/
(source, via, read, locator, note) and the doc comments of src/.

Not scanned: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/, docs/sources/
(names such as RM-...-OK are real COBOL names there). The key "row:" of a spec file is not a
citation field and stays. Work notes in docs/ that no page links to are listed in WORK_NOTES.

Standard library only. Usage:
  python3 tools/check_user_text.py            check the repository
  python3 tools/check_user_text.py --self-test  check the checker
"""

import pathlib
import re
import sys
from collections.abc import Iterator

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to: each has a reason. They are not scanned.
WORK_NOTES = {
    "docs/commit-msg.txt": "commit message draft; not a page",
}

EXCLUDED_DIRS = ("cobol", "docs/planning", "docs/expansion", "docs/sources")
EXCLUDED_FILES = ("PROVENANCE.md", "PLAN.md")
PAGE_FOLDERS = ("docs/pages", "docs/guide", "docs/validation")

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"FINITEMATH-[A-Z0-9]+(?:-[A-Z0-9]+){2,}")
TASK_BEFORE = re.compile(r"\b(?:Row|task) FINITEMATH-")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
CITATION_KEY = re.compile(r"^\s*(?:[-*]\s*)?`?(source|via|read|locator|note)`?\s*:", re.IGNORECASE)
FENCE = re.compile(r"^\s*(```|~~~)")
DOC_COMMENT = re.compile(r"^\s*(?://[/!])\s?(.*)$")


def problems(
    text: str, name: str, *, only_citations: bool = False, doc_comments: bool = False
) -> Iterator[tuple[str, int, str]]:
    """Yield (path, line number, message) for each bad line of text."""
    in_fence = False
    for number, raw in enumerate(text.splitlines(), 1):
        line = _scanned_line(raw, only_citations=only_citations, doc_comments=doc_comments)
        if line is None:
            continue
        if not doc_comments and FENCE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        yield from _line_problems(line, name, number)


def _scanned_line(raw: str, *, only_citations: bool, doc_comments: bool) -> str | None:
    """Return a line's scannable text, or None when the line is out of scope."""
    line = raw
    if doc_comments:
        match = DOC_COMMENT.match(raw)
        if not match:
            return None
        line = match.group(1)
    if only_citations and not CITATION_KEY.match(line):
        return None
    return line


def _line_problems(line: str, name: str, number: int) -> Iterator[tuple[str, int, str]]:
    """Yield internal-word violations on one scannable line."""
    if PLAN_ROW.search(line):
        yield name, number, "plan row is internal wording"
    if TASK_NAME.search(line) or TASK_BEFORE.search(line):
        yield name, number, "task name is internal wording"
    # Platform availability tables are allowed to describe which builds exist.
    if not line.lstrip().startswith("|") and REGISTRY_ABSENCE.search(line):
        yield name, number, "registry availability must not be stated"


def _files_in(folder: str) -> list[pathlib.Path]:
    """Return the files under a folder of the repository, sorted."""
    return sorted(path for path in (ROOT / folder).rglob("*") if path.is_file())


def _listed_paths() -> list[tuple[pathlib.Path, dict[str, bool]]]:
    """Return (path, options) for every file named by the scope, before exclusions."""
    listed = [(ROOT / name, {}) for name in ("README.md", "CHANGELOG.md")]
    listed += [(path, {}) for path in sorted(ROOT.glob("*/README.md"))]
    listed += [(path, {}) for path in sorted(ROOT.glob("docs/*.md"))]
    listed += [(path, {}) for folder in PAGE_FOLDERS for path in _files_in(folder)]
    listed += [(path, {"only_citations": True}) for path in _files_in("spec")]
    listed += [(path, {"doc_comments": True}) for path in sorted((ROOT / "src").rglob("*.rs"))]
    return listed


def _excluded(rel: str) -> bool:
    """Return True when a repository path is not scanned."""
    if rel in WORK_NOTES or rel in EXCLUDED_FILES:
        return True
    return any(rel == d or rel.startswith(d + "/") for d in EXCLUDED_DIRS)


def scope() -> Iterator[tuple[pathlib.Path, str, dict[str, bool]]]:
    """Yield (path, rel, options) for every file in scope."""
    """Yield (path, rel, options) for every file in scope."""
    for path, options in _listed_paths():
        rel = path.relative_to(ROOT).as_posix()
        if not _excluded(rel):
            yield path, rel, options


def check_repository() -> list[tuple[str, int, str]]:
    """Return every bad line of the user-facing text."""
    found = []
    for path, rel, options in scope():
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        found += problems(text, rel, **options)
    return found


def self_test() -> int:
    """Check the checker itself; return 0 when it passes."""
    bad = [
        "The step is in plan row 4.",
        "See the plan rows above.",
        "Read task FINITEMATH-DATED-CASH-FLOWS-RS for the formulas.",
        "Row FINITEMATH-BONDS-AND-DAY-COUNTS-RS holds this.",
        "The name FINITEMATH-ALPHA-BETA-GAMMA appears here.",
        "The package is not on NuGet yet.",
        "The crate is not yet in crates.io.",
        "This release is not in Maven Central.",
    ]
    good = [
        "The check compares RM-ADD-OK with the COBOL source.",
        "The library has no task list for the user.",
        "Use the FINITEMATH library from a package manager.",
        "| Free-threaded Python | built with the free-threaded feature | not on PyPI |",
    ]
    failures = [f"should fail: {line}" for line in bad if not list(problems(line, "self-test"))]
    failures += [f"should pass: {line}" for line in good if list(problems(line, "self-test"))]
    if list(problems("```\nplan row 4\n```\n", "self-test")):
        failures.append("should skip code blocks")
    registry_problem = list(problems("The package is not on NuGet yet.", "example.md"))
    if registry_problem != [("example.md", 1, "registry availability must not be stated")]:
        failures.append("should reject registry availability text")
    if list(problems("| Free-threaded Python | not on PyPI |", "example.md")):
        failures.append("should allow platform availability tables")
    citation = 'source: "the task FINITEMATH-AAA-BBB-CCC"'
    if not list(problems(citation, "self-test", only_citations=True)):
        failures.append("should fail on a citation field")
    if list(problems("row: FINITEMATH-AAA-BBB-CCC", "self-test", only_citations=True)):
        failures.append("the key row: should not be scanned")
    if failures:
        for item in failures:
            print("check_user_text self-test: " + item)
        return 1
    print("check_user_text self-test: OK")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the repository check; return the exit code."""
    if "--self-test" in argv:
        return self_test()
    found = check_repository()
    for name, number, message in found:
        print(f"{name}:{number}: {message}")
    if found:
        print(f"check_user_text: {len(found)} line(s) with internal words")
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
