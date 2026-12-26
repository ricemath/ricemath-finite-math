"""Check that the C header declarations and the exported rm_ functions are the same set.

Usage: python3 -I tools/check_c_exports.py <static library> <header> [<header> ...]

Standard library only. Exit 0 when both lists are equal and non-empty; exit 1 otherwise
(a difference, an empty list, a missing nm or a missing file).
"""

import os
import platform
import re
import sys
import tempfile
from pathlib import Path

PREFIX = "rm_"
CALL_NAME = re.compile(r"\b(rm_[A-Za-z0-9_]+)\s*\(")
SKIP_WORDS = re.compile(r"\b(static|typedef)\b")
EXTERN_C = re.compile(r'extern\s+"C"\s*\{')


def strip_comments(text: str) -> str:
    """Remove block and line comments; keep line breaks so the line structure stays."""
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", "", text)


def strip_preprocessor(text: str) -> str:
    """Blank preprocessor lines, including backslash-continued ones."""
    out = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            out.append("")
        else:
            out.append(line)
    return "\n".join(out)


def file_level_statements(text: str) -> list[str]:
    """Return each statement outside any braces or parentheses, without its ';'."""
    statements = []
    brace = 0
    paren = 0
    buf: list[str] = []
    for ch in text:
        if ch == "{":
            brace += 1
            continue
        if ch == "}":
            brace = max(brace - 1, 0)
            if brace == 0:
                buf = []  # a struct, enum, union or function body ends here
            continue
        if brace > 0:
            continue
        if ch == "(":
            paren += 1
        elif ch == ")":
            paren = max(paren - 1, 0)
        if ch == ";" and paren == 0:
            statements.append("".join(buf))
            buf = []
            continue
        buf.append(ch)
    return statements


def top_level_parens(statement: str) -> str:
    """Return the statement with everything inside parentheses blanked to spaces."""
    out = []
    depth = 0
    for ch in statement:
        if ch == "(":
            depth += 1
            out.append("(")
        elif ch == ")":
            depth = max(depth - 1, 0)
            out.append(")")
        elif depth > 0:
            out.append(" ")
        else:
            out.append(ch)
    return "".join(out)


def declared_names(text: str) -> set[str]:
    """Return the rm_ function names declared at file level in one header text."""
    names = set()
    text = strip_preprocessor(strip_comments(text))
    # The C++ guard opens a linkage block whose declarations are file level.
    text = EXTERN_C.sub(" ", text)
    for statement in file_level_statements(text):
        if SKIP_WORDS.search(statement):
            continue
        # The name is the one directly before the first '(' at parenthesis depth 0.
        match = CALL_NAME.search(top_level_parens(statement))
        if match and match.group(1).startswith(PREFIX):
            names.add(match.group(1))
    return names


def header_names(paths: list[str]) -> set[str]:
    """Return the rm_ names declared in all the given header files."""
    names: set[str] = set()
    for path in paths:
        names |= declared_names(Path(path).read_text(encoding="utf-8"))
    return names


def exported_names(library: str) -> set[str]:
    """Return the defined global T symbols starting with rm_ (leading '_' removed on macOS)."""
    # posix_spawnp with a fixed argv list, no shell; the library path is an argument of nm
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        actions = [(os.POSIX_SPAWN_DUP2, out.fileno(), 1), (os.POSIX_SPAWN_DUP2, err.fileno(), 2)]
        try:
            pid = os.posix_spawnp(
                "nm", ["nm", "-g", "--defined-only", library], os.environ, file_actions=actions
            )
        except FileNotFoundError as error:
            msg = "check_c_exports: nm is missing"
            raise SystemExit(msg) from error
        _, status = os.waitpid(pid, 0)
        if status != 0:
            err.seek(0)
            msg = "check_c_exports: nm failed: " + err.read().decode(errors="replace").strip()
            raise SystemExit(msg)
        out.seek(0)
        stdout = out.read().decode(errors="replace")
    names = set()
    mac = platform.system() == "Darwin"
    for line in stdout.splitlines():
        fields = line.split()
        if len(fields) != 3 or fields[1] != "T":
            continue
        name = fields[2]
        if mac and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def main(argv: list[str]) -> int:
    """Compare the exports of the library with the declarations of the headers."""
    if len(argv) < 3:
        print("usage: check_c_exports.py <static library> <header> [<header> ...]", file=sys.stderr)
        return 1
    library, headers = argv[1], argv[2:]
    exported = exported_names(library)
    declared = header_names(headers)
    if not exported:
        print("check_c_exports: no exported rm_ function in " + library)
        return 1
    if not declared:
        print("check_c_exports: no rm_ declaration in the headers")
        return 1
    failed = False
    for name in sorted(exported - declared):
        print("exported, not in the header: " + name)
        failed = True
    for name in sorted(declared - exported):
        print("in the header, not exported: " + name)
        failed = True
    if failed:
        return 1
    print(f"header equals exports: {len(exported)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
