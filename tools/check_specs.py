"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names an existing function module declared in src/lib.rs, has the keys below, a
`read:` value for each citation (and a `via:` line for each `read: via`), the routes O, S and
P (X where the spec has it), each with a test file, and a fixture name that has rows in
tests/fixtures/finite.tsv. Each `pub fn` of a function module has a spec; a spec has status
`implemented` exactly when its function exists, and then its test files exist.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "tvm",
    "periods_rate",
    "payment_parts",
    "cash_flows",
    "interest",
    "annuity",
    "amortization",
    "depreciation",
    "matrix",
    "linsys",
    "markov",
    "absorbing",
    "daycount",
    "bonds",
    "dated",
    "whole_task",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "signature",
    "summary",
    "args",
    "numpy_function",
    "fixture",
    "formula",
    "rules",
    "k_min",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}


def _validation_errors(text: str, where: pathlib.Path) -> list[str]:
    errors = []
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != len(
        re.findall(r"^\s+via:", text, re.MULTILINE)
    ):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if (
        sorted(set(routes) - {"X"}) != ["O", "P", "S"]
        or len(routes) != len(set(routes))
        or len(tests) != len(routes)
    ):
        errors.append(
            f"{where}: needs the routes O, S and P (and X at most once), each with a test"
        )
    return errors


def _implementation_errors(
    top: dict[str, str], fns: dict[str, str], text: str, where: pathlib.Path
) -> list[str]:
    errors = []
    name, mod, status = top["name"], top["module"], top["status"]
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    exists = fns.get(name) == mod
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif exists != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but pub fn {name} in src/{mod}.rs exists: {exists}"
        )
    elif status == "implemented":
        errors += [f"{where}: test file {t} missing" for t in tests if not (ROOT / t).is_file()]
    return errors


def _public_functions(lib: str, errors: list[str]) -> dict[str, str]:
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE):
            fns[name] = mod
    return fns


def main() -> None:
    """Report inconsistent specifications and exit with failure if any are found."""
    errors = []
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fixture = (ROOT / "tests" / "fixtures" / "finite.tsv").read_text(encoding="utf-8")
    for extra in ("bonds.tsv", "daycount.tsv", "dated.tsv", "whole_task.tsv"):
        fixture += "\n" + (ROOT / "tests" / "fixtures" / extra).read_text(encoding="utf-8")
    fixture_names = {
        line.split("\t", 1)[0] for line in fixture.splitlines() if not line.startswith("#")
    }
    fns = _public_functions(lib, errors)
    seen = set()
    specs = [*(ROOT / "spec").glob("*.yaml"), *(ROOT / "spec" / "expansion").glob("*.yaml")]
    for spec in sorted(specs):
        text = spec.read_text(encoding="utf-8")
        top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
        where = spec.relative_to(ROOT)
        missing = [k for k in KEYS if k not in top]
        if missing:
            errors.append(f"{where}: missing keys {missing}")
            continue
        name, mod = top["name"], top["module"]
        seen.add(name)
        if spec.stem != name:
            errors.append(f"{where}: file name differs from name {name}")
        if mod not in MODULES:
            errors.append(f"{where}: module {mod} is not a function module")
        if f"pub fn {name}<" not in top["signature"] and f"pub fn {name}(" not in top["signature"]:
            errors.append(f"{where}: signature does not name pub fn {name}")
        if top["fixture"] not in fixture_names:
            errors.append(
                f"{where}: fixture {top['fixture']} has no rows in tests/fixtures/finite.tsv"
            )
        errors.extend(_validation_errors(text, where))
        errors.extend(_implementation_errors(top, fns, text, where))
    errors += [
        f"src/{mod}.rs: pub fn {n} has no spec/{n}.yaml" for n, mod in fns.items() if n not in seen
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(
        f"check_specs: {len(seen)} specs, {len(fns)} public functions implemented, all consistent"
    )


if __name__ == "__main__":
    main()
