"""Require standard rustdoc sections on every public function under src/."""

import argparse
import re
import sys
from pathlib import Path

# Mask non-code without moving offsets, so diagnostics retain source line numbers.
TOKEN = re.compile(
    r'//[^\n]*|/\*|(?:b|c)?r(?P<hashes>\#*)"(?s:.*?)"(?P=hashes)'
    r'|(?:b|c)?"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\''
)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe)\s+)*fn\s+(\w+)\b")
RESULT = re.compile(r"^\s*->\s*(?:\w+::)*Result\s*<")
SECTIONS = ("Usage", "Examples", "See also")


def code_only(source: str) -> str:
    """Blank comments and literals while preserving newlines and offsets."""
    parts = []
    position = 0
    while match := TOKEN.search(source, position):
        parts.append(source[position : match.start()])
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and end < len(source):
                marker = re.search(r"/\*|\*/", source[end:])
                if marker is None:
                    end = len(source)
                    break
                depth += 1 if marker.group() == "/*" else -1
                end += marker.end()
        parts.append(re.sub(r"[^\n]", " ", source[match.start() : end]))
        position = end
    parts.append(source[position:])
    return "".join(parts)


def documentation(source: str, code: str, start: int) -> str:
    """Collect the preceding /// block, across blank lines and attributes."""
    lines = source[:start].splitlines()
    masked = code[:start].splitlines()
    docs = []
    brackets = 0
    for original, clean in zip(reversed(lines), reversed(masked), strict=True):
        text = original.strip()
        if brackets or clean.rstrip().endswith("]"):
            brackets += clean.count("]") - clean.count("[")
        elif text.startswith("///") and not text.startswith("////"):
            docs.append(text[3:].strip())
        elif text:
            break
    return "\n".join(reversed(docs))


def headings(docs: str) -> set[str]:
    """Find actual level-one headings outside fenced example blocks."""
    found = set()
    fence = ""
    for line in docs.splitlines():
        if line.startswith(("~~~", "```")):
            marker = line[:3]
            fence = "" if fence == marker else fence or marker
        elif not fence and line.startswith("# "):
            found.add(line[2:].strip())
    return found


def return_type(signature: str) -> str:
    """Skip generic parameters and balanced arguments before inspecting a return."""
    angles = 0
    parentheses = 0
    for index, char in enumerate(signature):
        if char == "<" and not parentheses:
            angles += 1
        elif char == ">" and not parentheses and signature[index - 1] != "-":
            angles -= 1
        elif char == "(" and not angles:
            parentheses += 1
        elif char == ")" and not angles:
            parentheses -= 1
            if not parentheses:
                return signature[index + 1 :]
    return ""


def check(source: str) -> list[tuple[int, str, list[str]]]:
    """Return each public function's location, name and missing sections."""
    code = code_only(source)
    faults = []
    for match in FUNCTION.finditer(code):
        end = code.find("{", match.end())
        signature = code[match.end() : end]
        # Only inspect the return type, not a Result in the parameter list.
        returns = return_type(signature)
        required = (*SECTIONS, "Errors") if RESULT.search(returns) else SECTIONS
        present = headings(documentation(source, code, match.start()))
        missing = [f"# {section}" for section in required if section not in present]
        if missing:
            faults.append((source.count("\n", 0, match.start()) + 1, match[1], missing))
    return faults


def main() -> int:
    """Check the crate, or a supplied source tree used by regression tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", nargs="?", type=Path, default=Path(__file__).resolve().parents[2])
    root = parser.parse_args().root
    failed = False
    for path in sorted((root / "src").rglob("*.rs")):
        # The number-forms tool writes the documentation of src/generated/ from the plain function.
        if "generated" in path.relative_to(root).parts:
            continue
        for line, name, missing in check(path.read_text(encoding="utf-8")):
            print(
                f"{path.relative_to(root)}:{line}: {name}: missing {', '.join(missing)}",
                file=sys.stderr,
            )
            failed = True
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
