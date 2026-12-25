"""Check and write the register of sources and methods of the public functions.

Usage: python3 -I tools/bibliography.py --check | --write [--root DIR]

Files (see docs/bibliography/README.md): works.toml, functions.toml, first-gaps.txt,
../missing-citations.txt, docs/methods/<module>.md. --write makes works.bib,
docs/pages/bibliography.md, the "# References" part of the
rustdoc of each public function, a Sources line in docs/pages/functions.md and one README line.
"""

import argparse
import itertools
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*(?:where\b.*)?\{\s*$")
PUBFN = re.compile(r"^(\s*)pub fn (\w+)")
README_MARK = "Sources of the public functions:"


def scan_src(root: Path) -> dict[str, tuple[str, int]]:
    """Return name -> (file, line index) of each public function (Type::method in an impl)."""
    found: dict[str, tuple[str, int]] = {}
    for path in sorted((root / "src").glob("*.rs")):
        cur = None
        lines = path.read_text(encoding="utf-8").splitlines()
        for i, line in enumerate(lines):
            if line.startswith(("#[cfg(test)]", "mod tests")):
                break
            m = IMPL.match(line)
            if m:
                cur = m.group(1)
            elif line.startswith(("impl", "}")):
                cur = None
            m = PUBFN.match(line)
            if m:
                if m.group(1) == "":
                    found[m.group(2)] = (path.name, i)
                elif cur and len(m.group(1)) == 4:
                    found[f"{cur}::{m.group(2)}"] = (path.name, i)
    return found


def slug(heading: str) -> str:
    """Anchor of a heading."""
    return re.sub(r"[^a-z0-9_]+", "-", heading.strip().lower()).strip("-")


def load(root: Path) -> tuple[dict, dict, dict[str, str], set[str]]:
    """Load the register files."""
    b = root / "docs/bibliography"
    works = tomllib.loads((b / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((b / "functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    for line in (root / "docs/missing-citations.txt").read_text(encoding="utf-8").splitlines():
        if line.strip():
            n, _, reason = line.partition("\t")
            gaps[n] = reason
    first = {
        x.strip()
        for x in (b / "first-gaps.txt").read_text(encoding="utf-8").splitlines()
        if x.strip()
    }
    return works, funcs, gaps, first


def headings(root: Path, module: str) -> set[str]:
    """Anchors of docs/methods/<module>.md."""
    p = root / "docs/methods" / f"{module}.md"
    if not p.exists():
        return set()
    return {
        slug(m.group(1))
        for m in re.finditer(r"^#+\s+(.+)$", p.read_text(encoding="utf-8"), re.MULTILINE)
    }


def section(root: Path, method: str) -> str | None:
    """Text of the method section named by docs/methods/<module>.md#<anchor>."""
    path, _, anchor = method.partition("#")
    p = root / path
    if not method or not p.exists():
        return None
    parts = re.split(r"^(#+\s+.+)$", p.read_text(encoding="utf-8"), flags=re.MULTILINE)
    for h, body in zip(parts[1::2], parts[2::2], strict=False):
        if slug(h.lstrip("# ")) == anchor:
            return body
    return None


def entry_of(funcs: dict, name: str) -> dict | None:
    """Entry of a function, or of its Type::*."""
    if name in funcs:
        return funcs[name]
    if "::" in name and f"{name.split('::', maxsplit=1)[0]}::*" in funcs:
        return funcs[f"{name.split('::', maxsplit=1)[0]}::*"]
    return None


def complete(root: Path, funcs: dict, name: str, seen: tuple[str, ...] = ()) -> bool:
    """Tell whether the function is complete by the rule of the README."""
    e = entry_of(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(root, funcs, e.get("of", ""), (*seen, name))
    body = section(root, e.get("method", ""))
    if body is None:
        return False
    if kind == "definition":
        return "Definition:" in body
    if kind == "derived":
        return "Derivation:" in body
    return any(
        r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
        for r in e.get("refs", [])
    )


def check_refs(name: str, e: dict, works: dict) -> list[str]:
    """Return the faults of the refs of one entry."""
    errs = []
    for r in e.get("refs", []):
        read, loc = r.get("read"), r.get("locator")
        faults = [
            (r.get("work") not in works, f"ref names no work in works.toml: {r.get('work')}"),
            (read not in READS, "ref read must be direct, via or none"),
            (r.get("role") not in ROLES, f"ref role must be one of {sorted(ROLES)}"),
            (
                read == "via" and r.get("via") not in works,
                "ref with read via needs via = key of a work",
            ),
            (
                read in ("direct", "via") and loc in (None, "", "missing"),
                "a direct or via ref needs a locator; write the page, section or function",
            ),
        ]
        errs += [f"{name}: {msg}" for bad, msg in faults if bad]
    return errs


def check_entry(root: Path, name: str, e: dict, src: dict, works: dict) -> list[str]:
    """Return the faults of one entry of functions.toml."""
    errs = []
    if name.endswith("::*"):
        if not any(s.startswith(name[:-1]) for s in src):
            errs.append(f"{name}: no such type in src/")
    elif name not in src:
        errs.append(f"{name}: not a public function in src/; remove the entry")
    if e.get("kind") not in KINDS:
        errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if e.get("kind") == "same-as":
        if e.get("of") not in src:
            errs.append(f"{name}: same-as names no function in 'of'")
        return errs
    method = e.get("method", "")
    mod, _, anchor = method.removeprefix("docs/methods/").partition(".md#")
    if not method or anchor not in headings(root, mod):
        want = method or "docs/methods/<module>.md#<heading>"
        errs.append(f"{name}: method heading is missing; write a section for {want}")
    return errs + check_refs(name, e, works)


def check_gaps(root: Path, funcs: dict, gaps: dict, first: set[str], src: dict) -> list[str]:
    """Return the faults of the gap list."""
    errs = []
    for name in sorted(src):
        done = complete(root, funcs, name)
        if entry_of(funcs, name) is None and name not in gaps:
            errs.append(
                f'{name}: public function has no entry; add ["{name}"] to functions.toml'
                " or a line to missing-citations.txt"
            )
        elif done and name in gaps:
            errs.append(f"{name}: complete, so remove it from missing-citations.txt")
        elif not done and name not in gaps:
            errs.append(
                f"{name}: not complete and not in missing-citations.txt; add 'name<TAB>reason'"
            )
    for name in gaps:
        if name not in first:
            errs.append(f"{name}: gap name is not in first-gaps.txt (the list only gets shorter)")
        if name not in src:
            errs.append(f"{name}: gap name does not exist in src/")
    return errs


def check(root: Path) -> list[str]:
    """Return the faults of the register."""
    works, funcs, gaps, first = load(root)
    src = scan_src(root)
    errs = check_gaps(root, funcs, gaps, first, src)
    for name, e in funcs.items():
        errs += check_entry(root, name, e, src, works)
    if errs:
        return errs  # the generated files cannot be judged while the register is broken
    for path, text in generated(root).values():
        p = root / path
        if not p.exists() or p.read_text(encoding="utf-8") != text:
            errs.append(
                f"{path}: differs from what --write gives; run tools/bibliography.py --write"
            )
    return errs + check_specs(root, works, funcs)


def check_specs(root: Path, works: dict, funcs: dict) -> list[str]:
    """Check that a spec citation with work: <key> says no more than the register."""
    errs = []
    order = {"none": 0, "via": 1, "direct": 2}
    best: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r["work"]] = max(best.get(r["work"], 0), order.get(r.get("read"), 0))
    for spec in sorted((root / "spec").glob("*.yaml")):
        text = spec.read_text(encoding="utf-8")
        for m in re.finditer(
            r"^\s+work:\s*(\S+)\s*\n(?:\s+(?!read:).*\n)*?\s+read:\s*(\w+)", text, re.MULTILINE
        ):
            if m.group(1) not in works:
                errs.append(f"{spec.name}: work {m.group(1)} is not in works.toml")
            elif order.get(m.group(2), 0) > best.get(m.group(1), 0):
                errs.append(
                    f"{spec.name}: read {m.group(2)} is more than the register says"
                    f" for {m.group(1)}"
                )
    return errs


def author_text(w: dict) -> str:
    """Give the authors in one line."""
    return ", ".join(w.get("authors", []))


def source_text(funcs: dict, works: dict, gaps: dict, root: Path, name: str) -> str:
    """Give the plain Sources statement of a function."""
    e = entry_of(funcs, name)
    if e is None:
        return f"not complete: {gaps.get(name, 'no entry')}."
    if e["kind"] == "same-as":
        return f"same method as `{e['of']}`."
    parts = []
    for r in e.get("refs", []):
        w = works[r["work"]]
        if r["read"] == "direct":
            state = "read directly"
        elif r["read"] == "via" and r.get("via") in works:
            state = f"not read; known through {works[r['via']]['title']}"
        else:
            state = "not read by the authors"
        parts.append(
            f"{author_text(w)} ({w['year']}), {w['title']}, {r['locator']} ({r['role']}; {state})"
        )
    kind = {"definition": "a definition", "derived": "derived in this repository"}.get(
        e["kind"], e["kind"]
    )
    head = "; ".join(parts) if parts else kind
    tail = (
        ""
        if complete(root, funcs, name)
        else f" Not complete: {gaps.get(name, 'see the gap list')}."
    )
    return f"{head}. Method: {e['method']}.{tail}"


def rustdoc_lines(funcs: dict, gaps: dict, root: Path, name: str) -> list[str]:
    """Give the lines of the rustdoc References part (work keys and locators in backticks)."""
    e = entry_of(funcs, name)
    if e is None:
        return [f"Not complete: {gaps.get(name, 'no entry')}."]
    if e["kind"] == "same-as":
        return [f"Same method as `{e['of']}`."]
    lines = []
    for r in e.get("refs", []):
        state = {"direct": "read directly", "via": "not read; known through", "none": "not read"}
        via = f" `{r['via']}`" if r["read"] == "via" else ""
        lines.append(f"`{r['work']}`, `{r['locator']}`: {r['role']}; {state[r['read']]}{via}.")
    lines.append(f"Method: `{e['method']}`.")
    if not complete(root, funcs, name):
        lines.append(f"Not complete: {gaps.get(name, 'see the gap list')}.")
    return lines


def bibtex(key: str, w: dict) -> str:
    """One BibTeX entry."""
    typ = {"paper": "article", "book": "book", "report": "techreport"}.get(w["kind"], "misc")
    f = [
        ("author", " and ".join(w.get("authors", []))),
        ("title", w["title"]),
        ("year", str(w["year"])),
        ("journal" if typ == "article" else "howpublished", w.get("container", "")),
        ("volume", str(w.get("volume", ""))),
        ("number", str(w.get("issue", ""))),
        ("pages", w.get("pages", "")),
        ("publisher", w.get("publisher", "")),
        ("edition", w.get("edition", "")),
        ("doi", w.get("doi", "")),
        ("url", w.get("url", "")),
    ]
    body = ",\n".join(f"  {k} = {{{v}}}" for k, v in f if v)
    return f"@{typ}{{{key},\n{body}\n}}\n"


def generated(root: Path) -> dict[str, tuple[str, str]]:
    """Return generated path -> (path, expected text)."""
    works, funcs, gaps, _ = load(root)
    src = scan_src(root)
    out = {}
    out["bib"] = (
        "docs/bibliography/works.bib",
        "\n".join(itertools.starmap(bibtex, sorted(works.items()))),
    )
    users: dict[str, list[str]] = {k: [] for k in works}
    state: dict[str, str] = {}
    for n, e in sorted(funcs.items()):
        for r in e.get("refs", []):
            users[r["work"]].append(n)
            if r["read"] == "direct" or r["work"] not in state:
                state[r["work"]] = r["read"]
    words = {
        "direct": "read directly by the authors",
        "via": "not read; the facts come through another work",
        "none": "not read by anyone on this project",
        None: "not used by any function yet",
    }
    md = [
        "# Bibliography",
        "",
        "Each work that a public function names, the functions that use it and what was read.",
        "",
    ]
    for k, w in sorted(works.items()):
        line = f"{author_text(w)} ({w['year']}). {w['title']}."
        md += [
            f"## {k}",
            "",
            line,
            "",
            f"Read: {words[state.get(k)]}.",
            "",
            "Functions: " + (", ".join(f"`{u}`" for u in users[k]) or "none") + ".",
            "",
        ]
    out["page"] = ("docs/pages/bibliography.md", "\n".join(md))
    fpage = root / "docs/pages/functions.md"
    if fpage.exists():
        out["functions"] = (
            "docs/pages/functions.md",
            page_text(fpage.read_text(encoding="utf-8"), (funcs, works, gaps, root), src),
        )
    rd = root / "README.md"
    if rd.exists():
        total = len(src)
        done = len([n for n in src if complete(root, funcs, n)])
        line = (
            f"{README_MARK} {done} of {total} are complete; {total - done} are in the gap list."
            " See [the bibliography](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/bibliography.md)."
        )
        t = re.sub(
            rf"^{re.escape(README_MARK)}.*\n?",
            "",
            rd.read_text(encoding="utf-8"),
            flags=re.MULTILINE,
        )
        t = re.sub(r"\n{3,}", "\n\n", t)
        anchor = "## Numbers with an uncertainty"
        if anchor in t:
            t = t.replace(anchor, f"{line}\n\n{anchor}", 1)
        else:
            t = t.replace("<!-- user-page -->", f"{line}\n\n<!-- user-page -->", 1)
        out["readme"] = ("README.md", t)
    for fname, text in rustdoc_edits(root, funcs, gaps, src).items():
        out[fname] = (fname, text)
    return out


def page_text(text: str, ctx: tuple[dict, dict, dict, Path], src: dict) -> str:
    """functions.md with a Sources line at the end of each function section."""
    funcs, works, gaps, root = ctx
    res = []
    for part in re.split(r"(?m)^(?=#{2,3} )", text):
        m = re.match(r"### (\w+)\s*\n", part)
        if m and m.group(1) in src:
            body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n+", "", part).rstrip("\n")
            line = source_text(funcs, works, gaps, root, m.group(1))
            res.append(f"{body}\n\n**Sources:** {line}\n\n")
        else:
            res.append(part)
    return "".join(res).rstrip("\n") + "\n"


def rustdoc_edits(root: Path, funcs: dict, gaps: dict, src: dict) -> dict[str, str]:
    """Return src/<file> -> text with the generated '# References' part in each doc comment."""
    by_file: dict[str, list[tuple[int, str]]] = {}
    for n, (f, i) in src.items():
        by_file.setdefault(f, []).append((i, n))
    out = {}
    for f, items in by_file.items():
        lines = (root / "src" / f).read_text(encoding="utf-8").splitlines()
        for i, n in sorted(items, reverse=True):
            ind = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
            j = i - 1
            while j >= 0 and lines[j].strip().startswith("#["):
                j -= 1
            end = j
            while j >= 0 and lines[j].strip().startswith("///"):
                j -= 1
            if end == j:
                continue
            keep = []
            for b in lines[j + 1 : end + 1]:
                if b.strip() == "/// # References":
                    break
                keep.append(b)
            while keep and keep[-1].strip() == "///":
                keep.pop()
            refs = [f"{ind}/// {x}" for x in rustdoc_lines(funcs, gaps, root, n)]
            lines[j + 1 : end + 1] = [
                *keep,
                f"{ind}///",
                f"{ind}/// # References",
                f"{ind}///",
                *refs,
            ]
        out[f"src/{f}"] = "\n".join(lines) + "\n"
    return out


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    a = ap.parse_args(argv)
    root = Path(a.root)
    if a.write:
        for path, text in generated(root).values():
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            (root / path).write_text(text, encoding="utf-8")
        return 0
    errs = check(root)
    for e in errs:
        print(f"bibliography: {e}", file=sys.stderr)
    if not errs:
        print("bibliography: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
