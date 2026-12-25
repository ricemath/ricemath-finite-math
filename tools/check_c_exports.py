#!/usr/bin/env python3
"""Check that the C header declarations and the exported rm_ functions are the same set.

Usage: python3 -I tools/check_c_exports.py <static library> <header> [<header> ...]

Standard library only. Exit 0 when both lists are equal and non-empty; exit 1 otherwise
(a difference, an empty list, a missing nm or a missing file).
"""

import platform
import re
import subprocess
import sys

PREFIX = "rm_"
CALL_NAME = re.compile(r"\b(rm_[A-Za-z0-9_]+)\s*\(")
TOKEN = re.compile(r"\b(static|typedef)\b")


def strip_comments(text):
    """Remove /* */ and // comments; keep line breaks so line structure stays."""
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def strip_preprocessor(text):
    """Remove preprocessor lines, including backslash-continued ones."""
    out = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            out.append("")
        else:
            out.append(line)
    return "\n".join(out)


def file_level_statements(text):
    """Yield the text of each statement at file level (outside any braces or parentheses)."""
    brace = 0
    paren = 0
    buf = []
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
            paren -= 1
        if ch == ";" and paren == 0:
            yield "".join(buf)
            buf = []
            continue
        buf.append(ch)


def top_level_parens(statement):
    """Return the statement with everything inside parentheses blanked to spaces."""
    out = []
    depth = 0
    for ch in statement:
        if ch == "(":
            depth += 1
            out.append("(")
        elif ch == ")":
            depth -= 1
            out.append(")")
        elif depth > 0:
            out.append(" ")
        else:
            out.append(ch)
    return "".join(out)


def declared_names(text):
    """Return the rm_ function names declared at file level in one header text."""
    names = set()
    text = strip_preprocessor(strip_comments(text))
    # The C++ guard opens a linkage block whose declarations are file level.
    text = re.sub(r'extern\s+"C"\s*\{', " ", text)
    for statement in file_level_statements(text):
        if TOKEN.search(statement):
            continue
        flat = top_level_parens(statement)
        # The name is the one directly before the first '(' at parenthesis depth 0.
        match = CALL_NAME.search(flat)
        if match and match.group(1).startswith(PREFIX):
            names.add(match.group(1))
    return names


def header_names(paths):
    names = set()
    for path in paths:
        with open(path, encoding="utf-8") as handle:
            names |= declared_names(handle.read())
    return names


def exported_names(library):
    """Return the defined global T symbols starting with rm_ (leading '_' removed on macOS)."""
    try:
        result = subprocess.run(
            ["nm", "-g", "--defined-only", library],
            check=True,
            capture_output=True,
            text=True,
        )
    except FileNotFoundError:
        raise SystemExit("check_c_exports: nm is missing")
    except subprocess.CalledProcessError as error:
        raise SystemExit("check_c_exports: nm failed: " + error.stderr.strip())
    names = set()
    mac = platform.system() == "Darwin"
    for line in result.stdout.splitlines():
        fields = line.split()
        if len(fields) != 3 or fields[1] != "T":
            continue
        name = fields[2]
        if mac and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def main(argv):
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
    print("header equals exports: %d functions" % len(exported))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
