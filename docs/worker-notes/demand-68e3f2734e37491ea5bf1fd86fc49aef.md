Add C error-detail checks in smoke, fixture replay, and concurrent replay.
Update the example and document the ABI and caller rules.
Keep core, header, fixtures, dependencies, and gate unchanged.
Run focused checks, then the declared gate; launcher handles commits.
Added smoke layout/clearing checks and shared replay detail comparisons; next run focused C/Rust checks.
Focused replay/thread tests passed (6 tests, under 0.1 seconds); extended rectangular replay and drafted ABI docs and example.
C smoke passed; example compiled and ran, and its exact output was copied into docs/c-api.md. Running the full gate next.
Gate caught an unfulfilled existing unsafe-block lint expectation after splitting calls; removed that expectation and reran the gate.
Gate requires exact baseline exception counts, so retained the existing thread unsafe-block structure and expectation; no baseline or production code changed.
C lint flagged struct memcmp; made the required whole-record byte comparison explicit with unsigned-char pointers, without suppressions.
