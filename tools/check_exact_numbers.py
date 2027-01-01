# Exact numbers: in the files of tools/exact_scope.txt (code before a line `#[cfg(test)]`)
# a decimal literal passes when its value is an integer or has a power of two as
# denominator, or when it has a mark. Marks: `// cited: <source>` (measured or fitted
# number, rule g), `// exact-ok: <reason>` (tolerance or limit), and the ranges
# `// cited-begin: <source>` with `// cited-end`, `// exact-ok-begin: <reason>` with
# `// exact-ok-end`. A mark needs text after the colon.
"""Check that decimal literals in Rust files stay exact (fractions, not rounded text)."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
RAW = re.compile(r"b?r(#*)\"")
CHAR = re.compile(r"'(?:\\.[^']*|[^\\'])'")
NUMBER = re.compile(
    r"(?<![\w.])(?:0[xXoObB][0-9a-fA-F_]+|"
    r"(?P<int>\d[\d_]*)(?P<frac>\.\d[\d_]*|\.(?![.\w]))?(?P<exp>[eE][+-]?[\d_]*\d[\d_]*)?"
    r"(?P<suf>_?(?:f32|f64|[iu](?:8|16|32|64|128|size)))?)(?!\w)"
)
MARK = re.compile(r"^(cited|exact-ok):(.*)$")
BEGIN = re.compile(r"^(cited|exact-ok)-begin:(.*)$")
END = re.compile(r"^(cited|exact-ok)-end\b")


def line_end(text: str, i: int) -> int:
    """Return the index of the newline that ends the line of index i."""
    j = text.find("\n", i)
    return len(text) if j < 0 else j


def block_end(text: str, i: int) -> int:
    """Return the index after the nested block comment that starts at i."""
    depth = 0
    while i < len(text):
        if text.startswith("/*", i):
            depth += 1
            i += 2
        elif text.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return i


def string_end(text: str, i: int) -> int:
    """Return the index after the string that opens at index i."""
    i += 1
    while i < len(text) and text[i] != '"':
        i += 2 if text[i] == "\\" else 1
    return min(i + 1, len(text))


def raw_end(text: str, i: int, hashes: str) -> int:
    """Return the index after the raw string whose body starts at index i."""
    j = text.find('"' + hashes, i)
    return len(text) if j < 0 else j + 1 + len(hashes)


def skip_item(text: str, i: int, comments: dict[int, str]) -> int:
    """Return the end of the non-code item at index i, or i when there is none."""
    ident_before = i > 0 and (text[i - 1].isalnum() or text[i - 1] == "_")
    raw = None if ident_before else RAW.match(text, i)
    if text.startswith("//", i):
        end = line_end(text, i)
        comments[text.count("\n", 0, i) + 1] = text[i + 2 : end]
        return end
    if text.startswith("/*", i):
        return block_end(text, i)
    if raw:
        return raw_end(text, raw.end(), raw.group(1))
    if text[i] == '"':
        return string_end(text, i)
    char = CHAR.match(text, i) if text[i] == "'" else None
    return char.end() if char else i


def scan(text: str) -> tuple[str, dict[int, str]]:
    """Return the text with comments and literals blanked, and the `//` comment of each line."""
    comments: dict[int, str] = {}
    out: list[str] = []
    i = 0
    while i < len(text):
        end = skip_item(text, i, comments)
        if end == i:
            out.append(text[i])
            i += 1
        else:
            out.append(re.sub(r"[^\n]", " ", text[i:end]))
            i = end
    return "".join(out), comments


def is_exact(value: Fraction) -> bool:
    """Return True when the value is an integer or has a power of two as denominator."""
    den = value.denominator
    return den & (den - 1) == 0


def decimal_value(match: re.Match[str]) -> tuple[str, Fraction] | None:
    """Return the text and value of a decimal literal, or None when the token is not decimal."""
    if match.group("int") is None:
        return None
    frac, exp, suf = match.group("frac"), match.group("exp"), match.group("suf") or ""
    if not (frac or exp or "f" in suf):
        return None
    number = match.group("int").replace("_", "") + (frac or "").replace("_", "").rstrip(".")
    number += (exp or "").replace("_", "")
    return match.group(0), Fraction(number)


def comment_marks(
    comments: dict[int, str], errors: list[str], name: str
) -> tuple[set[int], set[int]]:
    """Return the marked lines and the lines inside a range; add the errors of bad marks."""
    marked: set[int] = set()
    ranged: set[int] = set()
    open_range = False
    for line in range(1, max(comments, default=0) + 1):
        text = comments.get(line, "").lstrip("/!").strip()
        begin, mark = BEGIN.match(text), MARK.match(text)
        if begin or mark:
            found = begin or mark
            if found is not None and not found.group(2).strip():
                errors.append(f"{name}:{line}: mark with no text")
                continue
        if begin:
            open_range = True
        elif END.match(text):
            open_range = False
        elif mark:
            marked.add(line)
        if open_range:
            ranged.add(line)
    return marked, ranged


def check_text(text: str, name: str) -> list[str]:
    """Return the error messages for the code of a file text."""
    cut = re.search(r"^[ \t]*#\[cfg\(test\)\][ \t]*$", text, re.MULTILINE)
    if cut:
        text = text[: cut.start()]
    code, comments = scan(text)
    errors: list[str] = []
    marked, ranged = comment_marks(comments, errors, name)
    for number, line in enumerate(code.split("\n"), 1):
        for match in NUMBER.finditer(line):
            found = decimal_value(match)
            if found and not is_exact(found[1]) and number not in marked and number not in ranged:
                errors.append(
                    f"{name}:{number}: literal {found[0]} is not exact; use a fraction or mark"
                )
    return errors


def passing_cases() -> list[str]:
    """Return the texts that the check accepts."""
    return [
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        'let s = "0.1"; // 0.1\n/* a /* 0.1 */ 0.2 */ let r = r#"0.3"#;',
        "3f64 + 2_f32 + 1_000.5",
        "let a = 1;\n#[cfg(test)]\nlet b = 0.3;",
        "fn f<'a>(x: &'a f64) {}",
        "let c = '\\''; let d = 'x';",
    ]


def failing_cases() -> list[str]:
    """Return the texts that the check refuses."""
    return [
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:\n1",
        "// cited-begin: x\n// cited-end\n0.1",
        "0.1; // note: cited: x",
    ]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    bad = [f"must pass: {t!r}" for t in passing_cases() if check_text(t, "t.rs")]
    bad += [f"must fail: {t!r}" for t in failing_cases() if not check_text(t, "t.rs")]
    message = check_text("a\n\nlet x = 0.3333333333333333;", "t.rs")
    if message != ["t.rs:3: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        bad.append(f"message form: {message!r}")
    for line in bad:
        print(line)
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def run_scope() -> int:
    """Check each file of the scope; return the exit code."""
    errors: list[str] = []
    for raw in Path(SCOPE).read_text(encoding="utf-8").splitlines():
        path = raw.strip()
        if not path:
            continue
        if not Path(path).is_file():
            print(f"{SCOPE}: {path} is not a file")
            return 1
        errors += check_text(Path(path).read_text(encoding="utf-8"), path)
    for line in errors:
        print(line)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the scope check."""
    return self_test() if argv[1:] == ["--self-test"] else run_scope()


if __name__ == "__main__":
    sys.exit(main(sys.argv))
