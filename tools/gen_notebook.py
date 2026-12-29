# Copyright (c) 2026 Kevin J. Rice
"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md (standard library only).

Usage: python3 -I tools/gen_notebook.py [--check]

The text file holds ordinary paragraphs and ```python blocks. Each run of paragraphs is one text
cell and each block is one code cell. The code cells run one after the other in one namespace.
The printed text and the value of the last expression are stored. Lines that start with % are
left out of the run. The same input gives the same bytes. With --check the file is not written;
the exit code is 1 when it differs.
"""

import ast
import builtins
import contextlib
import io
import json
import os
import sys
import warnings
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"


def parse(text: str) -> list[tuple[str, str]]:
    """Return the cells as (kind, text) pairs, kind being "markdown" or "code"."""
    cells: list[tuple[str, str]] = []
    prose: list[str] = []
    code: list[str] | None = None
    for line in text.splitlines():
        if code is None and line.strip() == "```python":
            if "\n".join(prose).strip():
                cells.append(("markdown", "\n".join(prose).strip("\n")))
            prose, code = [], []
        elif code is not None and line.strip() == "```":
            cells.append(("code", "\n".join(code)))
            code = None
        elif code is not None:
            code.append(line)
        else:
            prose.append(line)
    if code is not None:
        message = "a python block is not closed"
        raise ValueError(message)
    if "\n".join(prose).strip():
        cells.append(("markdown", "\n".join(prose).strip("\n")))
    return cells


LAST_NAME = "_last_value_"


def run_code(source: str, namespace: dict) -> tuple[str, str | None]:
    """Run one code cell; return the printed text and the repr of the last expression, or None."""
    lines = [line for line in source.splitlines() if not line.startswith("%")]
    tree = ast.parse("\n".join(lines))
    last = None
    tail = tree.body[-1] if tree.body else None
    if isinstance(tail, ast.Expr):
        tree.body.pop()
        last = ast.Assign(targets=[ast.Name(id=LAST_NAME, ctx=ast.Store())], value=tail.value)
        tree.body.append(ast.copy_location(last, tail))
        ast.fix_missing_locations(tree)
    buffer = io.StringIO()
    value = None
    with contextlib.redirect_stdout(buffer), warnings.catch_warnings():
        warnings.simplefilter("ignore")
        execute_code = builtins.exec
        execute_code(compile(tree, "<cell>", "exec"), namespace)
        if last is not None:
            value = namespace.pop(LAST_NAME)
    return buffer.getvalue(), None if value is None else repr(value)


def has_code(source: str) -> bool:
    """Say whether a cell has a line to run (a line that does not start with %)."""
    return any(line.strip() and not line.startswith("%") for line in source.splitlines())


def execute(cells: list[tuple[str, str]]) -> tuple[list[dict], dict]:
    """Run the code cells in one namespace; return the notebook cells and the namespace."""
    os.environ.setdefault("MPLBACKEND", "Agg")
    for entry in reversed([e for e in os.environ.get("PYTHONPATH", "").split(os.pathsep) if e]):
        if entry not in sys.path:  # python3 -I ignores PYTHONPATH; the gate sets it for the package
            sys.path.insert(0, entry)
    namespace: dict = {"__name__": "__notebook__"}
    out: list[dict] = []
    count = 0
    for index, (kind, text) in enumerate(cells, start=1):
        cell_id = f"cell-{index:02d}"
        source = text.splitlines(keepends=True)
        if source and source[-1].endswith("\n"):
            source[-1] = source[-1].rstrip("\n")
        if kind == "markdown":
            out.append({"cell_type": "markdown", "id": cell_id, "metadata": {}, "source": source})
            continue
        outputs: list[dict] = []
        number = None
        if has_code(text):
            count += 1
            number = count
            printed, value = run_code(text, namespace)
            if printed:
                outputs.append(
                    {
                        "name": "stdout",
                        "output_type": "stream",
                        "text": printed.splitlines(keepends=True),
                    }
                )
            if value is not None:
                outputs.append(
                    {
                        "data": {"text/plain": value.splitlines(keepends=True)},
                        "execution_count": number,
                        "metadata": {},
                        "output_type": "execute_result",
                    }
                )
        out.append(
            {
                "cell_type": "code",
                "execution_count": number,
                "id": cell_id,
                "metadata": {},
                "outputs": outputs,
                "source": source,
            }
        )
    return out, namespace


def build(text: str) -> tuple[str, dict]:
    """Return the notebook text and the namespace of the run."""
    cells, namespace = execute(parse(text))
    notebook = {
        "cells": cells,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }
    return json.dumps(notebook, indent=1, ensure_ascii=False, sort_keys=True) + "\n", namespace


def main(argv: list[str]) -> int:
    """Write the notebook, or with --check compare it to the file."""
    check = "--check" in argv
    text, _ = build(SOURCE.read_text(encoding="utf-8"))
    data = text.encode("utf-8")
    if check:
        if not TARGET.exists() or TARGET.read_bytes() != data:
            print(
                f"FAIL: {TARGET.relative_to(ROOT)} differs from the output of this tool",
                file=sys.stderr,
            )
            return 1
        print("notebook is up to date")
        return 0
    TARGET.write_bytes(data)
    print(f"wrote {TARGET.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
