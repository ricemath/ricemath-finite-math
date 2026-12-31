## Current finding disposition

The latest recheck in `report.md` supersedes its earlier open and SKIPPED
entries. Historical results remain historical; no new grade is assigned here.

| Finding | Disposition and proof |
|---|---|
| F1 | repaired on the base: `tests/sverif.rs::{pmt_subnormal_f32,pmt_subnormal_f64,sinking_subnormal_f32,sinking_subnormal_f64}` exercise the finite ratio limit. No ignore attribute remains on these tests. |
| F2 | repaired on the base: `tests/fn_docs.rs` checks precision documentation and the present bindings. |
| F3 except D7.9 | repaired on the base: Recheck 3 records the D5.13/D5.16 Python fresh parity proof and the D1.9/D2.19 upstream proof; `tests/sverif.rs` retains the upstream, quota, cross-precision and repeatability checks. |
| F3 D7.9 | Cannot be closed in this repository session: the full mutation run is a factory job outside this task. The current inventory has 306 mutants; the historical 289-mutant partial run cannot establish their score. The command and required evidence are below. No outcomes or score are inferred from enumeration. |
| F4 | repaired on the base: `tests/fixtures.rs::every_function_has_at_least_20_cases_in_both_files` proves the fixture quota. |
| F5 | repaired on the base: `tests/sverif.rs::fresh_bases_are_a_fixed_case_set` and the generator reproduction recorded in Recheck 3 establish the fixed input set. |

The initial upstream-source SKIPPED entry in `dod.md` describes its original
input limits; Recheck 3 records the supplied upstream copy and the corresponding
tests. The 120 upstream X values were not recomputed by that generator run;
`upstream_values_match_x_column_within_bound` checks the recorded values against
the crate. This is a documented limit, not a claim of fresh upstream execution.

## Factory mutation job (F3 D7.9)

The full mutation scan is a job of the factory outside this task. It exceeds
this repository session's time budget. This is an explicit limit on the
available proof; D7.9 remains unverified until the factory completes the scan.
No additional input request is needed to finish the repository repair work.

Inventory command (306 mutants on the current sources):

```sh
cargo mutants -p ricemath-finite-math -f src/annuity.rs -f src/depreciation.rs -f src/tvm.rs --list --json
```

Full-scan command for the factory:

```sh
nice -n 10 cargo mutants -p ricemath-finite-math -f src/annuity.rs -f src/depreciation.rs -f src/tvm.rs --test-tool nextest -j 2 -- -E 'not test(tracked_text_has_no_absolute_machine_paths)'
```

Run all test binaries, excluding only
`tests/fn_docs.rs::tracked_text_has_no_absolute_machine_paths`: it calls git,
and the mutation scratch copy has no git repository. The exclusion and the
nextest route are documented in `docs/mutants/6-annuity-depreciation.md`.
Shards may be used if their structured results together cover the full
inventory. Read structured JSON results, not logfiles.

The factory must account for all 306 current mutants as caught, missed,
timeout or unviable. If the source changes before the scan, enumerate it again
and use that inventory as the denominator. For each survivor or timeout, give
a killing test or an equivalence reason; then report the score against D7.9
in `docs/mutants/6-annuity-depreciation.md`. The 123 untested mutants and nine
misses in the historical partial run belong to its older 289-mutant inventory.
The nine historical misses already have killing tests or reasons in that
report; they do not establish outcomes for the current inventory.

Existing killing tests run with:

```sh
nice -n 10 cargo test --offline --locked -j 2 --test mutants_6_annuity_depreciation --test mutants_4_tvm
```

No ignored verification test remains to turn on. The factory must also run
`tools/gate.sh` on the final head and confirm exit 0 with last line
`GATE GREEN`. Focused checks in this session do not establish that result.
