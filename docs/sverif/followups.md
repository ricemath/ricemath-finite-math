KEY_TAIL: SVERIF-FIX-R4-1-FULL-MUTATION-SCAN
TITLE: Complete the annuity, depreciation and TVM mutation scan
SIZE: m
DEPENDS_ON: none
TEXT:
F3 D7.9: cargo-mutants on src/annuity.rs, src/depreciation.rs and src/tvm.rs (289 mutants) has never completed with all test binaries; 123 mutants were never tested. The 9 misses of the partial run have reasons in docs/mutants/6-annuity-depreciation.md. Run the scan to its end, for example per file or with sharding (`--shard k/n`) so that each part completes in one session, and give a killing test or an equivalence reason for every new survivor. The fn_docs test that calls git fails in the scratch copy; filter it out and say so. Ignored tests to turn on: none.
Files it may change: tests/mutants_6_annuity_depreciation.rs, tests/mutants_4_tvm.rs, docs/mutants/, docs/sverif/report.md.
Limits: tests only. Do not change the implementation. Summarize the result without reading logfiles. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 289 mutants of the three modules, when cargo-mutants runs with all test binaries (in shards if needed), then docs/mutants/6-annuity-depreciation.md gives caught, missed, timeout and unviable counts that add up to 289.
2. Given each missed or timed-out mutant, when docs/mutants/6-annuity-depreciation.md is read, then it names a test that kills it or a reason why it is equivalent.
3. Given the counts, when the D7.9 score is computed as in docs/sverif/dod.md, then the document states the score and whether D7.9 is met.
4. Given a new killing test, when `cargo test --offline --test mutants_6_annuity_depreciation` or `--test mutants_4_tvm` runs, then it passes in under one minute.
