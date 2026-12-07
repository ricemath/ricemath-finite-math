KEY_TAIL: SVERIF-FIX-1-PAYMENT-SUBNORMALS
TITLE: Return finite payments when the exponent underflows
SIZE: m
DEPENDS_ON: none
TEXT:
F1: correct pmt and sinking_fund_payment at nonzero subnormal rates and positive fractional terms using stable ratio forms. Turn on tests/sverif.rs::{pmt_subnormal_f64,pmt_subnormal_f32,sinking_subnormal_f64,sinking_subnormal_f32}. Allowed files: src/tvm.rs, src/annuity.rs, tests/sverif.rs, tests/mutants_6_annuity_depreciation.rs, spec/pmt.yaml, spec/sinking_fund_payment.yaml. Update the existing mutant boundary expectation that enshrines NoValue; preserve genuine overflow errors. No dependency or fixture changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each F1 generated row, when the corresponding formerly ignored test runs in tests/sverif.rs, then the result is finite and agrees with the oracle tolerance in both float types.
2. Given the zero/subnormal/overflow cases in tests/mutants_6_annuity_depreciation.rs, when payment tests run, then finite formulas succeed and genuinely nonfinite formulas retain NoValue.
3. Given the revised functions, when tools/gate.sh runs, then it exits 0 with GATE GREEN, without adding dependencies or changing fixtures.

KEY_TAIL: SVERIF-FIX-2-PRECISION-DOCS
TITLE: Document each function's precision rule and current binding scope
SIZE: m
DEPENDS_ON: none
TEXT:
F2: add the applicable D45 computation rule to the 42 public function docs and reconcile the outdated release-scope documentation with present bindings. Allowed files: documentation comments in src/*.rs, PLAN.md, docs/ and tests/fn_docs.rs; no algorithm or task-packet changes. No ignored C-grade tests to enable.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all 42 release docs, when tests/fn_docs.rs checks their precision statements, then each explicitly identifies caller-type computation or justified f64 computation and one final rounding.
2. Given present bindings, when the scope documentation is read and tests/fn_docs.rs runs, then current binding surfaces are consistently described as present.

KEY_TAIL: SVERIF-FIX-3-VALIDATION-GAPS
TITLE: Strengthen independent verification and reconcile inconsistent criteria
SIZE: m
DEPENDS_ON: none
TEXT:
F3/F4: add the missing reproducible checks, starting with independent fresh cross-binding comparisons for the ten TVM functions and corrected formula/point-count criteria. Allowed files: tests/sverif.rs, tools/sverif/, tests/sverif/generated/, docs/sverif/ and existing binding test files. No implementation, original fixture, oracle-module or dependency changes. No ignored C-grade tests to enable. Clearly retain SKIPPED for unavailable upstream/tool checks, including the sandbox-blocked XLL Wine runtime; split remaining binding or audit work into a dependent continuation if the 40-minute writing limit is reached.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the ten TVM functions and present binding surfaces, when fresh-point parity tests run in tests/sverif.rs and binding replay scripts, then values and mapped errors agree with an independent reference at the stated bounds.
2. Given F4's contradictory statements, when docs/sverif/dod.md and its tests are reviewed, then npv scaling, TVM inverse signs, overflow inputs and calibrated tolerance requirements match the cited specs.
3. Given each remaining F3/F4 gap, when docs/sverif/report.md is read, then it names a reproducible check or an explicit source/tool limitation and any dependent continuation, without claiming unchecked evidence.
