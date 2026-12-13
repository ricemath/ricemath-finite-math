#!/usr/bin/env python3
"""Check the user pages of ricemath-finite-math (standard library only).

Usage: tools/check_pages.py [--self-test]
The Languages line and the footer below are the constants that every user page copies.
"""
import glob
import os
import re
import sys
import tempfile

B = "https://github.com/ricemath/ricemath-finite-math/blob/main/"
U = B + "docs/pages/under-construction.md#"
_LANGS = [("Rust", B + "README.md"), ("Go", B + "go/README.md"), ("Python", B + "python/README.md"),
          ("JavaScript and TypeScript", B + "wasm/js/README.md"), ("C", B + "docs/c-api.md"),
          ("R (under construction)", U + "r"), ("Perl", B + "docs/perl.md"),
          ("Java (under construction)", U + "java"), ("Ada (under construction)", U + "ada"),
          ("Kotlin (under construction)", U + "kotlin"), ("Fortran (under construction)", U + "fortran"),
          ("MATLAB and Octave", B + "docs/matlab.md"), ("C# and .NET (under construction)", U + "csharp"),
          ("Excel", B + "docs/excel.md"), ("PHP (under construction)", U + "php"),
          ("Swift (under construction)", U + "swift"), ("Visual Basic (under construction)", U + "vb")]
LANGUAGES_LINE = "**Languages:** " + " | ".join("[%s](%s)" % p for p in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->")
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "docs/*.md", "docs/pages/*.md"]
SOURCE_PAGES = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").lower()


def public_functions(lib_text):
    names = []
    for m in re.finditer(r"pub use ([a-z_]+)::(\{[^}]*\}|[A-Za-z_]+);", lib_text):
        for tok in m.group(2).strip("{}").split(","):
            tok = tok.strip()
            if re.fullmatch(r"[a-z][a-z0-9_]*", tok):
                names.append(tok)
    return names


def plain_paragraphs(text):
    """Map normalized function name to its In plain words paragraph."""
    out = {}
    for m in re.finditer(r"^###\s+`?([A-Za-z0-9_]+)`?[^\n]*\n(.*?)(?=^#{1,3}\s|\Z)", text, re.M | re.S):
        p = re.search(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", m.group(2), re.S)
        out[norm(m.group(1))] = p.group(1).strip() if p else None
    return out


def headers(text):
    found = set()
    for m in re.finditer(r"^#{1,6}\s+(.+)$", text, re.M):
        h = re.sub(r"[`*]|\(.*", "", m.group(1)).strip()
        if re.fullmatch(r"[A-Za-z0-9_]+", h):
            found.add(norm(h))
    return found


def check_functions(text, funcs):
    errs = []
    paras = plain_paragraphs(text)
    for f in funcs:
        if norm(f) not in paras:
            errs.append("functions.md: no ### header for function %s" % f)
        elif not paras[norm(f)]:
            errs.append("functions.md: no In plain words paragraph for function %s" % f)
    return errs


def check_page(name, text, funcs, paras):
    if MARK not in text:
        return []
    base = os.path.basename(name)
    errs = []
    if LANGUAGES_LINE not in text:
        errs.append("%s: the Languages line is missing or changed" % name)
    if FOOTER not in text:
        errs.append("%s: the footer text is missing or changed" % name)
    if base not in SOURCE_PAGES and not re.search(r"^## Release notes\s*$", text, re.M):
        errs.append("%s: the section '## Release notes' is missing" % name)
    parts = re.split(r"^## Technical notes\s*$", text, flags=re.M)
    body = text if len(parts) < 2 else text[:text.rfind(parts[-1]) - len("## Technical notes")]
    for b in BANNED:
        if b in body:
            errs.append("%s: banned text %r" % (name, b))
    if base == "functions.md":
        return errs
    omitted = set()
    for m in re.finditer(r"^Not in this language:\s*(.+)$", text, re.M):
        omitted |= {norm(x.strip(" `.")) for x in m.group(1).split(",")}
    hs = headers(text)
    flat = re.sub(r"\s+", " ", text)
    for f in funcs:
        key = norm(f)
        if key in hs or "new" + key in hs:
            if paras.get(key) and re.sub(r"\s+", " ", paras[key]) not in flat:
                errs.append("%s: plain words of %s differ from functions.md" % (name, f))
        elif key not in omitted:
            errs.append("%s: no section for function %s and no 'Not in this language' line" % (name, f))
    return errs


def run(root):
    funcs = public_functions(open(os.path.join(root, "src/lib.rs")).read())
    fpath = os.path.join(root, "docs/pages/functions.md")
    ftext = open(fpath).read()
    errs = check_functions(ftext, funcs)
    paras = plain_paragraphs(ftext)
    files = sorted({p for pat in PAGES for p in glob.glob(os.path.join(root, pat))})
    for p in files:
        errs += check_page(os.path.relpath(p, root), open(p).read(), funcs, paras)
    return errs


def self_test():
    lib = "pub use a::{alpha_one, beta};\npub use float::Float;\n"
    fn = "# T\n\n## G\n\n### alpha_one\n\n**In plain words:** Says one.\n\n### beta\n\n**In plain words:** Says two.\n\n"
    good_head = "# T\n\n" + LANGUAGES_LINE + "\n\n"
    good = good_head + "### AlphaOne\n\n**In plain words:** Says one.\n\n### beta\n\n**In plain words:** Says two.\n\n## Release notes\n\nx\n\n" + FOOTER + "\n"
    cases = {
        "good": (good, None),
        "missing section": (good.replace("### beta\n\n**In plain words:** Says two.\n\n", ""), "no section for function beta"),
        "omitted by line": (good.replace("### beta\n\n**In plain words:** Says two.\n\n", "Not in this language: beta\n\n"), None),
        "changed words": (good.replace("Says two.", "Says 2."), "differ from functions.md"),
        "missing footer": (good.replace(FOOTER, MARK), "footer"),
        "missing languages": (good.replace(LANGUAGES_LINE, ""), "Languages line"),
        "banned text": (good.replace("x\n", "see PLAN.md\n"), "banned text 'PLAN.md'"),
        "technical notes ok": (good.replace(FOOTER, "## Technical notes\n\nPLAN.md\n\n" + FOOTER), None),
        "no release notes": (good.replace("## Release notes", "## Other"), "Release notes"),
    }
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(os.path.join(d, "src"))
        os.makedirs(os.path.join(d, "docs/pages"))
        open(os.path.join(d, "src/lib.rs"), "w").write(lib)
        funcs = public_functions(lib)
        assert funcs == ["alpha_one", "beta"], funcs
        paras = plain_paragraphs(fn)
        assert not check_functions(fn, funcs)
        bad = check_functions(fn.replace("### beta", "### other"), funcs)
        assert bad and "no ### header" in bad[0], bad
        bad = check_functions(fn.replace("**In plain words:** Says two.", "Says two."), funcs)
        assert bad and "In plain words" in bad[0], bad
        for label, (text, want) in cases.items():
            errs = check_page("page.md", text, funcs, paras)
            if want is None:
                assert not errs, (label, errs)
            else:
                assert errs and all(e.startswith("page.md:") for e in errs) and any(want in e for e in errs), (label, errs)
        assert not check_page("none.md", "no mark", funcs, paras)
    print("check_pages self-test ok")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return 0
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    errs = run(root)
    for e in errs:
        print("FAIL " + e)
    if not errs:
        print("check_pages ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
