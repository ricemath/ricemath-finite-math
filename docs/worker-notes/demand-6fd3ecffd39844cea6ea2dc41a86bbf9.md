# Worker notes: demand-6fd3ecffd39844cea6ea2dc41a86bbf9 (FINITEMATH-REFACTORY-30-BASELINE-TESTS-MOD-HARNESS)

Goal: Remove 4 lint exceptions in 2 files (`excel-xll/tests/harness.c` and `tests/common/mod.rs`), fix the underlying lints without changing behavior or public APIs, lower counts in `tools/lint/baseline.txt`, and verify `tools/gate.sh` ends with `GATE GREEN`.
Plan:
1. Inspect `excel-xll/tests/docs.c` and how `harness.c` is compiled/linted in `tools/gate.sh` to see how to eliminate `#include "docs.c" // NOLINT(bugprone-suspicious-include)`.
2. Inspect all uses of `tests/common/mod.rs` (including examples) to see how to eliminate `expect_used`, `indexing_slicing`, and `panic` under `not(test)`.
3. Apply minimal, behavior-preserving fixes to both files and update `tools/lint/baseline.txt`, then run clippy, C lints, `check_lints.py`, and full `tools/gate.sh`.

- Started: read `harness.c`, `tests/common/mod.rs`, `tools/lint/baseline.txt`, `tools/lint/check_lints.py`. Next: inspect `docs.c`, `tools/gate.sh`, and examples referencing `tests/common/mod.rs`.
