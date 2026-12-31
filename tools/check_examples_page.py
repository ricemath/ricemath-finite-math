"""Run the Python blocks of docs/pages/examples.md and compare each with its printed result.

Usage: check_examples_page.py [--self-test]. Standard library only. The Python package
pyrmathfinitemath is needed to run the blocks; without it the check prints a message and passes.
"""

import importlib.util
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs" / "pages" / "examples.md"


def blocks(text: str, lang: str) -> list[str]:
    """Return the bodies of the fenced blocks with the given language."""
    return re.findall(rf"^```{lang}\n(.*?)^```", text, re.MULTILINE | re.DOTALL)


def check(text: str) -> list[str]:
    """Return the faults: a Python block whose output differs from its printed result."""
    faults = []
    py_blocks = blocks(text, "python")
    results = blocks(text, "text")
    if len(py_blocks) != len(results):
        return [f"{len(py_blocks)} Python blocks but {len(results)} printed results"]
    for code, want in zip(py_blocks, results):
        proc = subprocess.run(
            [sys.executable, "-I", "-c", code], capture_output=True, text=True, check=False
        )
        if proc.returncode != 0 or proc.stdout != want:
            faults.append(f"Python block printed {proc.stdout!r}, page says {want!r}")
    return faults


def self_test() -> None:
    """A wrong printed result is a fault."""
    good = "```python\nprint('x: 1')\n```\n\n```text\nx: 1\n```\n"
    bad = good.replace("x: 1\n```", "x: 2\n```")
    if check(good) or not check(bad):
        sys.exit("self-test: printed result not compared")


def main() -> int:
    """Run the check on the page."""
    if "--self-test" in sys.argv:
        self_test()
    if not PAGE.exists():
        print("docs/pages/examples.md is not in this copy: examples page not checked")
        return 0
    if importlib.util.find_spec("pyrmathfinitemath") is None:
        print("pyrmathfinitemath is not installed: Python examples not run")
        return 0
    faults = check(PAGE.read_text())
    for f in faults:
        print(f"examples page: {f}")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
