Review gate scope against the five acceptance criteria.
Keep the merge gate unchanged; adjust review selection only where needed.
Extend existing focused self-tests before changing selection behavior.
Run focused Rust and scope checks; leave the whole gate to the factory.
Existing selector misses tests-only, neutral documentation, and language-owned support files; CodeGraph index is empty, so reading named files directly. Add failing self-test cases before ownership and selection changes.
Regression self-test first failed on the missing rules, then passed after ownership and Rust selection changes. Preserve repository-wide Python-titled checks and upstream NEEDS; next test dependency closure and gate-part filtering.
Added focused coverage for Rust-only selection, neutral docs, unknown fallbacks, language support files and NEEDS closure. Rust harness compilation is running; lint found minor formatting issues being corrected. Gate-part selection now preserves shared parts while excluding unrelated language parts.
Focused Rust harness and scope self-test pass; lint standard check passes. Selection counts: PHP 24/105 steps, tests-only 35/105, neutral README 23/105. Checking an inherited shell-variable dependency that retains MATLAB during XLL selection.
Stronger all-language isolation checks exposed inherited parsing bugs: environment-prefixed test commands looked like setup, one-line helper functions stayed in unrelated steps, and same-line overwrites retained unrelated checks. Added regressions and corrected those shell-selection rules; final focused checks follow.
Final: all five criteria covered by gate_scope self-tests; direct self-test passed and Rust gate_scope_self_test_passes passed in 8.97 s. Ruff check/format, lint standard check/self-test, and diff whitespace check passed. Whole gate deliberately left to factory; tools/gate.sh unchanged.
