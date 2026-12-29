# Copyright (c) 2026 Kevin J. Rice
"""Run notebooks/first_steps.ipynb in plain Python; compare each stored output (stdlib only).

Usage: python3 -I tools/check_notebook.py [--self-test]

The package is the one that the gate builds: set PYTHONPATH and RICEMATH_FINITE_MATH_LIB
as the Python tests do.
Text must be equal, and numbers in it must agree to 1e-12 relative. Jupyter is not needed.
Some results are also compared with the fixtures in tests/fixtures/ and with the numbers
on a guide page.
"""

import copy
import importlib.util
import json
import re
import sys
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
NOTEBOOK = ROOT / "notebooks" / "first_steps.ipynb"
FIXTURES = ROOT / "tests" / "fixtures" / "finite.tsv"
GUIDE = ROOT / "docs" / "guide" / "numbers-with-an-uncertainty.md"
RELATIVE = 1e-12
NUMBER = re.compile(r"[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?")

# variable of the notebook -> (function, inputs as the fixture file lists them)
FIXTURE_CASES = {
    "interest1": ("ipmt", (0.0824 / 12, 1.0, 12.0, 2500.0, 0.0)),
    "principal1": ("ppmt", (0.0824 / 12, 1.0, 12.0, 2500.0, 0.0)),
    "npv_8": ("npv", (0.08, -40000.0, 5000.0, 8000.0, 12000.0, 30000.0)),
    "npv_5": ("npv", (0.05, -40000.0, 5000.0, 8000.0, 12000.0, 30000.0)),
    "irr_small": ("irr", (-100.0, 39.0, 59.0, 55.0, 20.0)),
    "mirr_big": ("mirr", (0.08, 0.10, -120000.0, 39000.0, 30000.0, 21000.0, 37000.0)),
}


def load_generator() -> ModuleType:
    """Import tools/gen_notebook.py by its path."""
    spec = importlib.util.spec_from_file_location(
        "gen_notebook", ROOT / "tools" / "gen_notebook.py"
    )
    if spec is None or spec.loader is None:
        message = "cannot load tools/gen_notebook.py"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def close(a: float, b: float) -> bool:
    """Say whether two numbers agree to the relative limit."""
    return a == b or abs(a - b) <= RELATIVE * max(abs(a), abs(b))


def same_text(stored: str, fresh: str) -> str | None:
    """Return None when the texts agree, else the reason."""
    if NUMBER.sub("#", stored) != NUMBER.sub("#", fresh):
        return f"text differs: stored {stored!r}, new {fresh!r}"
    for a, b in zip(NUMBER.findall(stored), NUMBER.findall(fresh), strict=True):
        if not close(float(a), float(b)):
            return f"number {a} differs from {b}"
    return None


def outputs_text(cell: dict) -> str:
    """Join the stored output text of a code cell."""
    parts = [
        "".join(
            output["text"] if output["output_type"] == "stream" else output["data"]["text/plain"]
        )
        for output in cell.get("outputs", [])
    ]
    return "\n".join(parts)


def fresh_outputs(gen: ModuleType, notebook: dict) -> tuple[list[str], dict]:
    """Run the code of the notebook cells; return the text of each cell and the namespace."""
    cells = [(c["cell_type"], "".join(c["source"])) for c in notebook["cells"]]
    new_cells, namespace = gen.execute(cells)
    return [outputs_text(c) if c["cell_type"] == "code" else "" for c in new_cells], namespace


def fixture_value(function: str, args: tuple) -> float:
    """Return the route O value of the fixture row with these inputs."""
    for line in FIXTURES.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        fields = line.split("\t")
        if fields[0] != function or fields[2] == "begin" or fields[4].startswith("err:"):
            continue
        if tuple(float(x) for x in fields[3].split(",")) == args:
            return float(fields[4])
    message = f"no fixture row for {function}{args}"
    raise LookupError(message)


def compare(notebook: dict, gen: ModuleType) -> list[str]:
    """Return the problems: stored outputs against a new run."""
    problems = []
    fresh, _ = fresh_outputs(gen, notebook)
    for index, (cell, text) in enumerate(zip(notebook["cells"], fresh, strict=False), start=1):
        if cell["cell_type"] != "code":
            continue
        reason = same_text(outputs_text(cell), text)
        if reason:
            problems.append(f"cell {index} (id {cell['id']}): {reason}")
    return problems


def external(notebook: dict, gen: ModuleType) -> list[str]:
    """Return the problems: results against the fixtures and the guide page."""
    problems = []
    _, namespace = fresh_outputs(gen, notebook)
    for name, (function, args) in FIXTURE_CASES.items():
        try:
            want = fixture_value(function, args)
        except LookupError as error:
            problems.append(str(error))
            continue
        if not close(namespace[name], want) and abs(namespace[name] - want) > 4e-15 * max(
            1.0, abs(want)
        ):
            problems.append(f"{name} = {namespace[name]!r} differs from the fixture {want!r}")
    page = GUIDE.read_text(encoding="utf-8")
    found = re.search(r"plain: (\S+)\nuncertain: (\S+) \+/- (\S+)", page)
    if not found:
        problems.append("the guide page has no plain and uncertain lines")
    else:
        plain, nominal, spread = (float(x) for x in found.groups())
        got = (namespace["plain"], namespace["measured"].nominal, namespace["measured"].std_dev)
        for label, a, b in zip(
            ("plain", "nominal", "std_dev"), got, (plain, nominal, spread), strict=True
        ):
            if not close(a, b):
                problems.append(f"{label} {a!r} differs from the guide page {b!r}")
    return problems


def self_test(gen: ModuleType, notebook: dict) -> list[str]:
    """Change one stored number; the check must fail and name the cell."""
    changed = copy.deepcopy(notebook)
    for index, cell in enumerate(changed["cells"], start=1):
        for output in cell.get("outputs", []):
            key = (
                output["text"]
                if output["output_type"] == "stream"
                else output["data"]["text/plain"]
            )
            for line_no, line in enumerate(key):
                found = NUMBER.search(line)
                if found:
                    value = float(found.group())
                    key[line_no] = (
                        line[: found.start()] + repr(value * 1.000001 + 1e-3) + line[found.end() :]
                    )
                    problems = compare(changed, gen)
                    if problems and problems[0].startswith(f"cell {index} "):
                        return []
                    return [
                        f"self-test: a changed number in cell {index} was not named: {problems}"
                    ]
    return ["self-test: the notebook has no stored number"]


def main(argv: list[str]) -> int:
    """Run the check; print each problem."""
    gen = load_generator()
    notebook = json.loads(NOTEBOOK.read_text(encoding="utf-8"))
    problems = (
        self_test(gen, notebook)
        if "--self-test" in argv
        else compare(notebook, gen) + external(notebook, gen)
    )
    for problem in problems:
        print("FAIL:", problem, file=sys.stderr)
    if not problems:
        print(
            "self-test passed"
            if "--self-test" in argv
            else "notebook outputs agree with the package"
        )
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
