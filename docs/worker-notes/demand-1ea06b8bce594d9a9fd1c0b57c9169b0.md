# Worker notes: FINITEMATH-PAGES-2-RUST

- Plan: rebuild README.md in the new section order with one section for each of the 42 functions.
- Each example lives in tests/doc_examples.rs (macro `ex!`); a test runs it and compares its output with the README block.
- README text is built from a generator script in /tmp (not committed); plain words come from docs/pages/functions.md.
- Then: move the citation table to PROVENANCE.md, update tests/readme_for_users.rs, run tools/gate.sh.
