"""Gate check of the CI runner names (standard library only): python3 -I tools/check_runners.py.

GitHub retired the macOS runners macos-13 and macos-14. A workflow job on one of them never ends.
No file under .github/workflows may name one of them (use macos-15-intel and macos-15).
Usage: check_runners.py [folder]   or   check_runners.py --self-test
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"
RETIRED = re.compile(r"macos-1[34]\b")


def retired_lines(text: str) -> list[int]:
    """Return the 1-based numbers of the lines that name a retired macOS runner."""
    return [n for n, line in enumerate(text.splitlines(), 1) if RETIRED.search(line)]


def check_texts(texts: dict[str, str]) -> list[str]:
    """Return one fault line for each use of a retired runner in a map of file name -> text."""
    return [
        f"{name}:{number}: retired macOS runner (use macos-15-intel or macos-15)"
        for name, text in sorted(texts.items())
        for number in retired_lines(text)
    ]


def check_folder(folder: pathlib.Path) -> list[str]:
    """Check the workflow files of a folder."""
    paths = [*folder.glob("*.yml"), *folder.glob("*.yaml")]
    return check_texts({p.name: p.read_text(encoding="utf-8") for p in paths})


def self_test() -> None:
    """Prove that the check fails on a retired runner and passes on the current ones."""
    assert retired_lines("os: macos-13\n") == [1]
    assert retired_lines("a\n  - { os: macos-14, target: aarch64 }\n") == [2]
    assert retired_lines("os: macos-15-intel\nos: macos-15\nos: macos-latest\n") == []
    assert retired_lines("os: macos-130\n") == []
    assert check_texts({"a.yml": "os: macos-15\n", "b.yml": "x\nos: macos-13\n"}) == [
        "b.yml:2: retired macOS runner (use macos-15-intel or macos-15)"
    ]
    print("check_runners self-test: ok")


def main(argv: list[str]) -> int:
    """Run the self-test or check a workflow folder; return the exit code."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    errors = check_folder(pathlib.Path(argv[1]) if len(argv) > 1 else WORKFLOWS)
    for error in errors:
        print(f"check_runners: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
