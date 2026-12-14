"""Check the user pages of ricemath-finite-math (standard library only).

Usage: tools/check_pages.py [--self-test]
The Languages line and the footer below are the constants that every user page copies.
"""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-finite-math/blob/main/"
U = B + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", B + "README.md"),
    ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"),
    ("C", B + "docs/c-api.md"),
    ("R (under construction)", U + "r"),
    ("Perl", B + "docs/perl.md"),
    ("Java (under construction)", U + "java"),
    ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"),
    ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET (under construction)", U + "csharp"),
    ("Excel", B + "docs/excel.md"),
    ("PHP (under construction)", U + "php"),
    ("Swift (under construction)", U + "swift"),
    ("Visual Basic (under construction)", U + "vb"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = (
    "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X|"
    "not yet published|names no overlap"
).split("|")
PAGES = (
    "README.md python/README.md wasm/js/README.md go/README.md docs/*.md docs/pages/*.md".split()
)
SOURCE_PAGES = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def public_functions(lib_text: str) -> list[str]:
    """Return the function names that the crate root re-exports."""
    names = []
    for m in re.finditer(r"pub use ([a-z_]+)::(\{[^}]*\}|[A-Za-z_]+);", lib_text):
        for raw in m.group(2).strip("{}").split(","):
            tok = raw.strip()
            if re.fullmatch(r"[a-z][a-z0-9_]*", tok):
                names.append(tok)
    return names


def plain_paragraphs(text: str) -> dict[str, str | None]:
    """Map a normalized function name to its In plain words paragraph."""
    out: dict[str, str | None] = {}
    pat = r"^###\s+`?([A-Za-z0-9_]+)`?[^\n]*\n(.*?)(?=^#{1,3}\s|\Z)"
    for m in re.finditer(pat, text, re.MULTILINE | re.DOTALL):
        p = re.search(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
        out[norm(m.group(1))] = p.group(1).strip() if p else None
    return out


def headers(text: str) -> set[str]:
    """Return the normalized names that appear as headers."""
    found = set()
    for m in re.finditer(r"^#{1,6}\s+(.+)$", text, re.MULTILINE):
        h = re.sub(r"[`*]|\(.*", "", m.group(1)).strip()
        if re.fullmatch(r"[A-Za-z0-9_]+", h):
            found.add(norm(h))
    return found


def check_functions(text: str, funcs: list[str]) -> list[str]:
    """Check that functions.md has a header and plain words for each function."""
    errs = []
    paras = plain_paragraphs(text)
    for f in funcs:
        if norm(f) not in paras:
            errs.append(f"functions.md: no ### header for function {f}")
        elif not paras[norm(f)]:
            errs.append(f"functions.md: no In plain words paragraph for function {f}")
    return errs


def check_page(name: str, text: str, funcs: list[str], paras: dict[str, str | None]) -> list[str]:
    """Check one page that has the user-page line."""
    if MARK not in text:
        return []
    errs = []
    if LANGUAGES_LINE not in text:
        errs.append(f"{name}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{name}: the footer text is missing or changed")
    source = Path(name).name in SOURCE_PAGES
    if not source and not re.search(r"^## Release notes\s*$", text, re.MULTILINE):
        errs.append(f"{name}: the section '## Release notes' is missing")
    cut = [m.start() for m in re.finditer(r"^## Technical notes\s*$", text, re.MULTILINE)]
    body = text[: cut[-1]] if cut else text
    errs.extend(f"{name}: banned text {b!r}" for b in BANNED if b in body)
    if source:
        return errs
    return errs + check_functions_in_page(name, text, funcs, paras)


def check_functions_in_page(
    name: str, text: str, funcs: list[str], paras: dict[str, str | None]
) -> list[str]:
    """Check that the page documents each function with the exact plain words."""
    errs = []
    omitted: set[str] = set()
    for m in re.finditer(r"^Not in this language:\s*(.+)$", text, re.MULTILINE):
        omitted |= {norm(x.strip(" `.")) for x in m.group(1).split(",")}
    hs = headers(text)
    flat = re.sub(r"\s+", " ", text)
    for f in funcs:
        key = norm(f)
        if key in hs or "new" + key in hs:
            want = paras.get(key)
            if want and re.sub(r"\s+", " ", want) not in flat:
                errs.append(f"{name}: plain words of {f} differ from functions.md")
        elif key not in omitted:
            errs.append(f"{name}: no section for function {f} and no 'Not in this language' line")
    return errs


def run(root: Path) -> list[str]:
    """Check every page under root and return the faults."""
    funcs = public_functions((root / "src/lib.rs").read_text())
    ftext = (root / "docs/pages/functions.md").read_text()
    errs = check_functions(ftext, funcs)
    paras = plain_paragraphs(ftext)
    files = sorted({p for pat in PAGES for p in root.glob(pat)})
    for p in files:
        errs += check_page(str(p.relative_to(root)), p.read_text(), funcs, paras)
    return errs


def self_test() -> None:
    """Check that each fault is found."""
    lib = "pub use a::{alpha_one, beta};\npub use float::Float;\n"
    s1 = "**In plain words:** Says one.\n\n"
    s2 = "**In plain words:** Says two.\n\n"
    fn = f"# T\n\n## G\n\n### alpha_one\n\n{s1}### beta\n\n{s2}"
    good = (
        f"# T\n\n{LANGUAGES_LINE}\n\n### AlphaOne\n\n{s1}### beta\n\n{s2}"
        f"## Release notes\n\nx\n\n{FOOTER}\n"
    )
    no_beta = good.replace(f"### beta\n\n{s2}", "")
    cases = {
        "good": (good, None),
        "missing section": (no_beta, "no section for function beta"),
        "omitted by line": (
            good.replace(f"### beta\n\n{s2}", "Not in this language: beta\n\n"),
            None,
        ),
        "changed words": (good.replace("Says two.", "Says 2."), "differ from functions.md"),
        "missing footer": (good.replace(FOOTER, MARK), "footer"),
        "missing languages": (good.replace(LANGUAGES_LINE, ""), "Languages line"),
        "banned text": (good.replace("x\n", "see PLAN.md\n"), "banned text 'PLAN.md'"),
        "technical notes ok": (
            good.replace(FOOTER, "## Technical notes\n\nPLAN.md\n\n" + FOOTER),
            None,
        ),
        "no release notes": (good.replace("## Release notes", "## Other"), "Release notes"),
    }
    funcs = public_functions(lib)
    if funcs != ["alpha_one", "beta"]:
        sys.exit(f"self-test: functions {funcs}")
    paras = plain_paragraphs(fn)
    if check_functions(fn, funcs):
        sys.exit("self-test: functions.md case")
    bad = check_functions(fn.replace("### beta", "### other"), funcs)
    if not bad or "no ### header" not in bad[0]:
        sys.exit(f"self-test: missing header not found {bad}")
    bad = check_functions(fn.replace(PLAIN + " Says two.", "Says two."), funcs)
    if not bad or "In plain words" not in bad[0]:
        sys.exit(f"self-test: missing paragraph not found {bad}")
    for label, (text, want) in cases.items():
        errs = check_page("page.md", text, funcs, paras)
        ok = not errs if want is None else any(want in e for e in errs)
        if not ok or not all(e.startswith("page.md:") for e in errs):
            sys.exit(f"self-test: case {label}: {errs}")
    if check_page("none.md", "no mark", funcs, paras):
        sys.exit("self-test: page without mark")
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        (root / "src").mkdir()
        (root / "docs/pages").mkdir(parents=True)
        (root / "src/lib.rs").write_text(lib)
        (root / "docs/pages/functions.md").write_text(fn)
        (root / "README.md").write_text(good)
        if run(root):
            sys.exit("self-test: run on a good tree")
    print("check_pages self-test ok")


def main() -> int:
    """Run the check or the self-test."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    errs = run(Path(__file__).resolve().parent.parent)
    for e in errs:
        print("FAIL " + e)
    if not errs:
        print("check_pages ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
