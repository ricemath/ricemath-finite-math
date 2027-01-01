"""Run the Python blocks of docs/pages/examples.md and compare each with its printed result.

Usage: check_examples_page.py [--self-test]. Standard library only. The Python package
pyrmathfinitemath is needed to run the blocks; a missing package fails the check.
"""

import contextlib
import importlib.util
import io
import re
import runpy
import sys
import tempfile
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
    for code, want in zip(py_blocks, results, strict=True):
        out = io.StringIO()
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "block.py"
            script.write_text(code)
            with contextlib.redirect_stdout(out):
                runpy.run_path(str(script), run_name="__main__")
        if out.getvalue() != want:
            faults.append(f"Python block printed {out.getvalue()!r}, page says {want!r}")
    return faults


def self_test() -> None:
    """Fail on a wrong printed result."""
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
    sys.path.insert(0, str(ROOT / "python"))
    if importlib.util.find_spec("pyrmathfinitemath") is None:
        print("MISSING TOOL: pyrmathfinitemath", file=sys.stderr)
        return 1
    faults = check(PAGE.read_text())
    for f in faults:
        print(f"examples page: {f}")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
