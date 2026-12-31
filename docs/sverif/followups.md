## Current finding disposition

The latest recheck in `report.md` supersedes its earlier open and SKIPPED
entries. Historical results remain historical; no new grade is assigned here.

| Finding | Disposition and proof |
|---|---|
| F1 | repaired on the base: `tests/sverif.rs::{pmt_subnormal_f32,pmt_subnormal_f64,sinking_subnormal_f32,sinking_subnormal_f64}` exercise the finite ratio limit. No ignore attribute remains on these tests. |
| F2 | repaired on the base: `tests/fn_docs.rs` checks precision documentation and the present bindings. |
| F3 except D7.9 | repaired on the base: Recheck 3 records the D5.13/D5.16 Python fresh parity proof and the D1.9/D2.19 upstream proof; `tests/sverif.rs` retains the upstream, quota, cross-precision and repeatability checks. |
| F3 D7.9 | Not repaired: requires a completed external long mutation run. `cargo mutants -p ricemath-finite-math -f src/annuity.rs -f src/depreciation.rs -f src/tvm.rs --list --json` currently enumerates 306 mutants, rather than the historical 289. The historical partial-run counts cannot be used as the current denominator. `NEEDS_INPUT.json` requests structured results for all current mutants with all test binaries, excluding only the documented git-dependent test. No outcomes or score are inferred from enumeration. |
| F4 | repaired on the base: `tests/fixtures.rs::every_function_has_at_least_20_cases_in_both_files` proves the fixture quota. |
| F5 | repaired on the base: `tests/sverif.rs::fresh_bases_are_a_fixed_case_set` and the generator reproduction recorded in Recheck 3 establish the fixed input set. |

The initial upstream-source SKIPPED entry in `dod.md` describes its original
input limits; Recheck 3 records the supplied upstream copy and the corresponding
tests. The 120 upstream X values were not recomputed by that generator run;
`upstream_values_match_x_column_within_bound` checks the recorded values against
the crate. This is a documented limit, not a claim of fresh upstream execution.

The continuation below preserves the original full-scan requirements. Its 289
count refers to the historical source revision; a run on the current sources
must account for all 306 enumerated mutants and investigate each survivor or
timeout from that run. The scan cannot be completed within this session's limit;
the task's long-tool input protocol is required. Read structured JSON results,
not logfiles. The factory must run the full gate after the repair work.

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
