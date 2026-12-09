"""Gate check of the action pins in the workflow files (standard library only).

Run it as: python3 -I tools/check_action_pins.py.

The pypa/gh-action-pypi-publish pin aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b does not exist, so a
publish job on it fails before it uploads. A `uses: owner/repo@<sha>` line whose sha is hex but not
40 lowercase hex characters is a short or malformed pin and is also a fault.
Usage: check_action_pins.py [folder]   or   check_action_pins.py --self-test
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)@([^\s#]+)")
HEX = re.compile(r"^[0-9a-fA-F]+$")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def fault_lines(text: str) -> list[tuple[int, str]]:
    """Return (1-based line number, message) for each bad action pin in one workflow text."""
    faults = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            message = (
                "pins pypa/gh-action-pypi-publish to a commit that does not exist "
                "(use 7245906fb61fa33a13554f9d5fb856fe61758086)"
            )
            faults.append((number, message))
            continue
        for match in USES.finditer(line):
            ref = match.group(2)
            if HEX.match(ref) and not FULL_SHA.match(ref):
                faults.append((number, f"action pin {ref!r} is not a 40 lowercase hex commit sha"))
    return faults


def check_texts(texts: dict[str, str]) -> list[str]:
    """Return one fault line for each bad action pin in a map of file name -> text."""
    return [
        f"{name}:{number}: {message}"
        for name, text in sorted(texts.items())
        for number, message in fault_lines(text)
    ]


def check_folder(folder: pathlib.Path) -> list[str]:
    """Check the workflow files of a folder."""
    paths = [*folder.glob("*.yml"), *folder.glob("*.yaml")]
    return check_texts({p.name: p.read_text(encoding="utf-8") for p in paths})


def self_test() -> None:
    """Prove the check fails on the bad pin and a short sha, and passes on a correct file."""
    bad = f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    assert [n for n, _ in fault_lines(bad)] == [1]
    short = "steps:\n  - uses: actions/checkout@aef6c9b\n"
    assert [n for n, _ in fault_lines(short)] == [2]
    good = (
        "steps:\n"
        "  - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
        "  - uses: actions/checkout@v4\n"
        "  - uses: ./local/action\n"
    )
    assert fault_lines(good) == []
    upper = "  - uses: actions/checkout@AEF6C9B6E301DC803E1BC9133E9CE67AE9B0906B\n"
    assert [n for n, _ in fault_lines(upper)] == [1]
    assert check_texts({"a.yml": good, "b.yml": "x\n" + short}) == [
        "b.yml:3: action pin 'aef6c9b' is not a 40 lowercase hex commit sha"
    ]
    print("check_action_pins self-test: ok")


def main(argv: list[str]) -> int:
    """Run the self-test or check a workflow folder; return the exit code."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    errors = check_folder(pathlib.Path(argv[1]) if len(argv) > 1 else WORKFLOWS)
    for error in errors:
        print(f"check_action_pins: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
