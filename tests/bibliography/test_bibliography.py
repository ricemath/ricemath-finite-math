"""Each failure of tools/bibliography.py --check, proved on a small sample repository."""

import contextlib
import importlib.util
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("bib", ROOT / "tools" / "bibliography.py")
assert spec is not None
assert spec.loader is not None
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

SRC = """/// Doc of f.
pub fn f() {}

/// Doc of g.
pub fn g() {}
"""
WORKS = '[w1]\nkind = "book"\nauthors = ["A"]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
FUNCS = (
    '["f"]\nkind = "definition"\nmethod = "docs/methods/m.md#f"\n'
    '["g"]\nkind = "published"\nmethod = "docs/methods/m.md#g"\n'
    'refs = [ { work = "w1", locator = "p. 1", read = "direct", role = "formula" } ]\n'
)
METHODS = "# M\n\n## f\n\nDefinition: f is f.\n\n## g\n\ng is from w1.\n"


def sample(**kw: str) -> Path:
    """Make a sample repository, write its generated files, and return its root."""
    d = Path(tempfile.mkdtemp())
    files = {
        "src/lib.rs": kw.get("src", SRC),
        "docs/bibliography/works.toml": kw.get("works", WORKS),
        "docs/bibliography/functions.toml": kw.get("funcs", FUNCS),
        "docs/bibliography/first-gaps.txt": kw.get("first", ""),
        "docs/missing-citations.txt": kw.get("gaps", ""),
        "docs/methods/m.md": kw.get("methods", METHODS),
    }
    for rel, text in files.items():
        (d / rel).parent.mkdir(parents=True, exist_ok=True)
        (d / rel).write_text(text, encoding="utf-8")
    (d / "spec").mkdir()
    # A broken register cannot be written; the check must still name the fault.
    with contextlib.suppress(KeyError, TypeError, ValueError):
        bib.main(["--write", "--root", str(d)])
    return d


def faults(d: Path) -> str:
    """Return the faults of a sample, and remove it."""
    try:
        return "\n".join(bib.check(d))
    finally:
        shutil.rmtree(d)


def test_good_sample_passes() -> None:
    """Good sample passes."""
    assert faults(sample()) == ""


def test_function_without_entry_fails_and_names_it() -> None:
    """Function without entry fails and names it."""
    d = sample(src=SRC + "\npub fn h() {}\n")
    assert "h: public function has no entry" in faults(d)


def test_complete_function_in_gap_list_fails() -> None:
    """Complete function in gap list fails."""
    d = sample(gaps="f\tnot needed\n", first="f\n")
    assert "f: complete, so remove it" in faults(d)


def test_gap_name_not_in_first_gaps_fails() -> None:
    """Gap name not in first gaps fails."""
    d = sample(src=SRC + "\npub fn h() {}\n", gaps="h\tnext part\n", first="")
    assert "h: gap name is not in first-gaps.txt" in faults(d)


def test_gap_name_missing_in_src_fails() -> None:
    """Gap name missing in src fails."""
    d = sample(gaps="zz\tnext part\n", first="zz\n")
    assert "zz: gap name does not exist in src/" in faults(d)


def test_read_none_without_derivation_must_be_in_gap_list() -> None:
    """Read none without derivation must be in gap list."""
    funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
    d = sample(funcs=funcs)
    assert "g: not complete and not in missing-citations.txt" in faults(d)


def test_read_none_in_gap_list_passes() -> None:
    """Read none in gap list passes."""
    funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
    d = sample(funcs=funcs, gaps="g\tnobody read it\n", first="g\n")
    assert faults(d) == ""


def test_name_not_in_src_fails() -> None:
    """Name not in src fails."""
    d = sample(funcs=FUNCS + '["nope"]\nkind = "definition"\nmethod = "docs/methods/m.md#f"\n')
    assert "nope: not a public function in src/" in faults(d)


def test_ref_to_unknown_work_fails() -> None:
    """Ref to unknown work fails."""
    d = sample(funcs=FUNCS.replace('work = "w1"', 'work = "w9"'))
    assert "ref names no work" in faults(d)


def test_via_without_key_fails() -> None:
    """Via without key fails."""
    d = sample(funcs=FUNCS.replace('read = "direct"', 'read = "via"'))
    assert "needs via = key of a work" in faults(d)


def test_missing_heading_fails() -> None:
    """Missing heading fails."""
    d = sample(methods="# M\n\n## f\n\nDefinition: f.\n")
    assert "g: method heading is missing" in faults(d)


def test_direct_ref_without_locator_fails() -> None:
    """Direct ref without locator fails."""
    d = sample(funcs=FUNCS.replace('"p. 1"', '"missing"'), gaps="g\tx\n", first="g\n")
    assert "a direct or via ref needs a locator" in faults(d)


def test_edited_generated_page_is_written_not_compared() -> None:
    """The two files that are not in git are written by --check and never compared."""
    d = sample()
    page = d / "docs/pages/bibliography.md"
    page.write_text("changed\n", encoding="utf-8")
    (d / "docs/bibliography/works.bib").unlink()
    try:
        assert bib.check(d) == []
        assert page.read_text(encoding="utf-8").startswith("# Bibliography")
        assert (d / "docs/bibliography/works.bib").is_file()
    finally:
        shutil.rmtree(d)


def test_edited_rustdoc_fails() -> None:
    """A generated rustdoc part that was edited still fails the check."""
    d = sample()
    src = d / "src/lib.rs"
    text = src.read_text(encoding="utf-8").replace("# References", "# Changed")
    src.write_text(text, encoding="utf-8")
    assert "src/lib.rs: differs" in faults(d)


def test_spec_read_more_than_register_fails() -> None:
    """Spec read more than register fails."""
    d = sample(
        funcs=FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"'),
        gaps="g\tx\n",
        first="g\n",
    )
    (d / "spec/g.yaml").write_text(
        "citations:\n  - source: x\n    work: w1\n    locator: y\n    read: direct\n",
        encoding="utf-8",
    )
    assert "is more than the register says" in faults(d)


if __name__ == "__main__":
    tests = [v for k, v in sorted(globals().items()) if k.startswith("test_") and callable(v)]
    for fn in tests:
        fn()
    sys.stdout.write(f"{len(tests)} tests ok\n")
