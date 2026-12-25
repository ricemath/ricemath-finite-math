"""Each failure of tools/bibliography.py --check, proved on a small sample repository."""

import importlib.util
import shutil
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("bib", ROOT / "tools" / "bibliography.py")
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


def sample(src=SRC, works=WORKS, funcs=FUNCS, gaps="", first="", methods=METHODS):
    """Make a sample repository, write its generated files, and return its root."""
    d = Path(tempfile.mkdtemp())
    for rel, text in {
        "src/lib.rs": src,
        "docs/bibliography/works.toml": works,
        "docs/bibliography/functions.toml": funcs,
        "docs/bibliography/first-gaps.txt": first,
        "docs/missing-citations.txt": gaps,
        "docs/methods/m.md": methods,
    }.items():
        (d / rel).parent.mkdir(parents=True, exist_ok=True)
        (d / rel).write_text(text, encoding="utf-8")
    (d / "spec").mkdir()
    try:
        bib.main(["--write", "--root", str(d)])
    except (KeyError, TypeError, ValueError):
        pass  # a broken register cannot be written; the check must still name the fault
    return d


class Check(unittest.TestCase):
    """One test for each rule of --check."""

    def faults(self, d):
        """Return the faults of a sample, and remove it."""
        try:
            return "\n".join(bib.check(d))
        finally:
            shutil.rmtree(d)

    def test_good_sample_passes(self):
        self.assertEqual(self.faults(sample()), "")

    def test_function_without_entry_fails_and_names_it(self):
        d = sample(src=SRC + "\npub fn h() {}\n")
        self.assertIn("h: public function has no entry", self.faults(d))

    def test_complete_function_in_gap_list_fails(self):
        d = sample(gaps="f\tnot needed\n", first="f\n")
        self.assertIn("f: complete, so remove it", self.faults(d))

    def test_gap_name_not_in_first_gaps_fails(self):
        d = sample(src=SRC + "\npub fn h() {}\n", gaps="h\tnext part\n", first="")
        self.assertIn("h: gap name is not in first-gaps.txt", self.faults(d))

    def test_gap_name_missing_in_src_fails(self):
        d = sample(gaps="zz\tnext part\n", first="zz\n")
        self.assertIn("zz: gap name does not exist in src/", self.faults(d))

    def test_read_none_without_derivation_must_be_in_gap_list(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        d = sample(funcs=funcs)
        self.assertIn("g: not complete and not in missing-citations.txt", self.faults(d))

    def test_read_none_in_gap_list_passes(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        d = sample(funcs=funcs, gaps="g\tnobody read it\n", first="g\n")
        self.assertEqual(self.faults(d), "")

    def test_name_not_in_src_fails(self):
        d = sample(funcs=FUNCS + '["nope"]\nkind = "definition"\nmethod = "docs/methods/m.md#f"\n')
        self.assertIn("nope: not a public function in src/", self.faults(d))

    def test_ref_to_unknown_work_fails(self):
        d = sample(funcs=FUNCS.replace('work = "w1"', 'work = "w9"'))
        self.assertIn("ref names no work", self.faults(d))

    def test_via_without_key_fails(self):
        d = sample(funcs=FUNCS.replace('read = "direct"', 'read = "via"'))
        self.assertIn("needs via = key of a work", self.faults(d))

    def test_missing_heading_fails(self):
        d = sample(methods="# M\n\n## f\n\nDefinition: f.\n")
        self.assertIn("g: method heading is missing", self.faults(d))

    def test_direct_ref_without_locator_fails(self):
        d = sample(funcs=FUNCS.replace('"p. 1"', '"missing"'), gaps="g\tx\n", first="g\n")
        self.assertIn("a direct or via ref needs a locator", self.faults(d))

    def test_edited_generated_file_fails(self):
        d = sample()
        (d / "docs/pages/bibliography.md").write_text("changed\n", encoding="utf-8")
        self.assertIn("docs/pages/bibliography.md: differs", self.faults(d))

    def test_spec_read_more_than_register_fails(self):
        d = sample(funcs=FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"'), gaps="g\tx\n", first="g\n")
        (d / "spec/g.yaml").write_text("citations:\n  - source: x\n    work: w1\n    locator: y\n    read: direct\n", encoding="utf-8")
        self.assertIn("is more than the register says", self.faults(d))


if __name__ == "__main__":
    unittest.main()
