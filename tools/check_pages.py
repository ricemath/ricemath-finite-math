"""Check the user pages (Usage: check_pages.py [--self-test]). User pages copy the constants."""

import re
import sys
from pathlib import Path

B = "https://github.com/ricemath/ricemath-finite-math/blob/main/"
_LANGS = (
    "Rust=README.md;Go=go/README.md;Python=python/README.md;"
    "JavaScript and TypeScript=wasm/js/README.md;C=docs/c-api.md;R=r/README.md;"
    "Perl=docs/perl.md;Java=java/README.md;Ada=docs/ada.md;"
    "Kotlin=kotlin/README.md;Fortran=fortran/README.md;COBOL=cobol/README.md;"
    "MATLAB and Octave=docs/matlab.md;C# and .NET=csharp/README.md;"
    "Excel=docs/excel.md;PHP=php/README.md;Swift=swift/README.md;"
    "Visual Basic=vb/README.md"
)
_PAIRS = [x.split("=") for x in _LANGS.split(";")]
LANGUAGES_LINE = "**Languages:** " + " | ".join(
    f"[{n}]({B + u})" for n, u in _PAIRS
)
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
BANNED = re.split(
    "[|]",
    "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X|"
    "not yet published|names no overlap",
)
PAGES = re.split(
    " ",
    "README.md r/README.md python/README.md wasm/js/README.md go/README.md java/README.md "
    "csharp/README.md fortran/README.md cobol/README.md kotlin/README.md php/README.md "
    "swift/README.md vb/README.md docs/*.md docs/pages/*.md "
    "docs/guide/numbers-with-an-uncertainty.md",
)
SOURCE_PAGES = (
    "functions.md",
    "under-construction.md",
    "uncertainty-scope.md",
    "numbers-with-an-uncertainty.md",
)
PLAIN = "**In plain words:**"
PREP = "<!-- package: in preparation -->"
# Pages that must name every function of functions.md, not only the crate-root ones.
STRICT_PAGES = ("wasm/js/README.md", "docs/c-api.md")


def doc_functions(ftext: str) -> list[str]:
    """Return the names of the ### headers of functions.md."""
    return re.findall(r"^###\s+`?([a-z][a-z0-9_]*)`?\s*$", ftext, re.MULTILINE)


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def generated_names() -> set[str]:
    """Return the names that src/generated/ declares; their own tasks bring them to the pages."""
    folder = Path(__file__).resolve().parents[1] / "src/generated"
    found = re.compile(r"^pub fn (\w+)", re.MULTILINE)
    return {n for f in folder.glob("*.rs") for n in found.findall(f.read_text())}


def public_functions(lib_text: str) -> list[str]:
    """Return the function names that the crate root re-exports."""
    names = []
    skip = generated_names()
    for m in re.finditer(r"pub use ([a-z_]+)::(\{[^}]*\}|[A-Za-z_]+);", lib_text):
        for raw in m.group(2).strip("{}").split(","):
            tok = raw.strip()
            if re.fullmatch(r"[a-z][a-z0-9_]*", tok) and tok not in skip:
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
            errs.append(f"functions.md: no In plain words paragraph for {f}")
    return errs


def check_page(name: str, text: str, funcs: list[str], paras: dict[str, str | None]) -> list[str]:
    """Check one page that has the user-page line."""
    if MARK not in text:
        return []
    errs = [
        f"{name}: the {label} is missing or changed"
        for label, const in (("Languages line", LANGUAGES_LINE), ("footer text", FOOTER))
        if const not in text
    ]
    source = Path(name).name in SOURCE_PAGES
    if not source and not re.search(r"^## Release notes\s*$", text, re.MULTILINE):
        errs.append(f"{name}: the section '## Release notes' is missing")
    body = re.split(r"^## Technical notes\s*$", text, flags=re.MULTILINE)[0]
    errs.extend(f"{name}: banned text {b!r}" for b in BANNED if b in body)
    if source or PREP in text:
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
    every = doc_functions(ftext)
    for p in files:
        rel = str(p.relative_to(root))
        errs += check_page(rel, p.read_text(), every if rel in STRICT_PAGES else funcs, paras)
    return errs


def self_test_extra(good: str, fn: str, funcs: list[str], paras: dict, s2: str) -> None:
    """Check strict pages and pages in preparation."""
    # A strict page must name a function that the crate root does not re-export.
    extra = fn + "### gamma\n\n**In plain words:** Says three.\n\n"
    every = doc_functions(extra)
    paras3 = plain_paragraphs(extra)
    strict = check_page("page.md", good, every, paras3)
    if not any("no section for function gamma" in e for e in strict):
        sys.exit(f"self-test: strict page {strict}")
    omitted = check_page("page.md", good + "Not in this language: `gamma`.\n", every, paras3)
    if omitted:
        sys.exit(f"self-test: strict omitted {omitted}")
    # A page in preparation needs no functions; without the line all checks apply.
    prep = good.replace("### AlphaOne", "### Other").replace(f"### beta\n\n{s2}", "")
    prep = prep.replace("# T\n", f"# T\n\n{PREP}\n", 1)
    if check_page("kotlin/README.md", prep, funcs, paras):
        sys.exit("self-test: page in preparation")
    if not check_page("kotlin/README.md", prep.replace(PREP, ""), funcs, paras):
        sys.exit("self-test: page without the preparation line")
    if check_page("none.md", "no mark", funcs, paras):
        sys.exit("self-test: no mark")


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
    tech = "## Technical notes\n\nPLAN.md\n\n"
    cases = {
        "good": (good, None),
        "missing section": (no_beta, "no section for function beta"),
        "omitted by line": (no_beta + "Not in this language: beta\n", None),
        "changed words": (good.replace("Says two.", "Says 2."), "differ from functions.md"),
        "missing footer": (good.replace(FOOTER, MARK), "footer"),
        "missing languages": (good.replace(LANGUAGES_LINE, ""), "Languages line"),
        "banned text": (good.replace("x\n", "see PLAN.md\n"), "banned text 'PLAN.md'"),
        "technical notes ok": (good.replace(FOOTER, tech + FOOTER), None),
        "no release notes": (good.replace("## Release notes", "## Other"), "Release notes"),
    }
    funcs = public_functions(lib)
    paras = plain_paragraphs(fn)
    if funcs != ["alpha_one", "beta"] or check_functions(fn, funcs):
        sys.exit(f"self-test: functions {funcs}")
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
    if doc_functions(fn) != ["alpha_one", "beta"]:
        sys.exit("self-test: doc_functions")
    self_test_extra(good, fn, funcs, paras, s2)
    print("check_pages self-test ok")


def main() -> int:
    """Run the check or the self-test."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    errs = run(Path(__file__).resolve().parent.parent)
    print("\n".join("FAIL " + e for e in errs) or "check_pages ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
