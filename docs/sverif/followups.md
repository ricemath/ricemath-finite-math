KEY_TAIL: SVERIF-FIX-R2-1-SCALAR-ORACLES
TITLE: Complete scalar oracle quotas and edge sweeps
SIZE: m
DEPENDS_ON: none
TEXT:
F3: complete D2.1/D2.6/D2.11/D2.21/D3.15-D3.17/D3.23/D4.27/D6.3 using independent O/S calculations, exact exponent grids and five solver constructions. Audit the applicability of published coefficients without inventing a source. Ignored tests to turn on: none; all F1 tests already pass.
Files it may change: tests/sverif.rs, tools/sverif/, tests/sverif/generated/, docs/sverif/report.md.
Limits: tests only. Preserve implementation, original fixtures, spec bounds and dependencies. Each new test under one minute and each numerical case under five seconds; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given independent O/S references, when tests/sverif.rs replays them, then fv/pv/pmt each have 50 fresh points, each annuity has 30 and irr has 30 single-sign-change flows per float type, all at k_min.
2. Given D3.15-D3.17, when tests/sverif.rs runs, then exact exponent grids, switch neighbours and five solver cases have oracle-backed outcomes.
3. Given each applicable scalar domain, when tests/sverif.rs sweeps 10,000 seeded valid points, then no successful result is nonfinite and all errors are checked.
4. Given each release function and its documented precision rule, when tests/sverif.rs checks 20 f32-rounded points, then cross-precision bounds pass and D2.21 applicability is supported by read evidence.

KEY_TAIL: SVERIF-FIX-R2-2-FIXTURE-COVERAGE
TITLE: Fill the original fixture coverage quota
SIZE: m
DEPENDS_ON: none
TEXT:
F4 D7.3: add independent generated coverage for the 20 below-quota functions named in the report, including matrix and chain cases. Ignored tests to turn on: none.
Files it may change: tools/oracle/gen_fixtures.py, tests/fixtures/, tests/fixtures.rs, docs/validation-report.json, docs/sverif/report.md.
Limits: tests only. Generate every value and MANIFEST through the existing tools; preserve implementation and tolerances. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given both generated fixture files, when tests/fixtures.rs counts cases, then every release function has at least 20 cases including applicable M9 hard regimes.
2. Given regenerated O/S/X evidence, when the existing Rust and binding replay suites run, then every case passes at its unchanged calibrated bound and tools/check_fixtures.py accepts the MANIFEST.

KEY_TAIL: SVERIF-FIX-R2-3-C-WASM-GO-PARITY
TITLE: Check fresh C WebAssembly and Go parity
SIZE: m
DEPENDS_ON: none
TEXT:
F3 D5.16/D5.19: consume fresh independent TVM points through C, wasm, Go pure and Go cgo and add the eight-worker C check. Respect the existing f64-only cgo surface. Ignored tests to turn on: none.
Files it may change: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, tools/sverif/, tests/sverif/generated/, docs/sverif/report.md.
Limits: tests only. Do not change binding implementations or add dependencies. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh independent points for all ten TVM functions, when C, wasm and Go replay tests run in their named test folders, then each present float surface agrees with the reference and within one ulp of Rust, with checked mapped errors.
2. Given eight simultaneous C callers, when capi/tests/threads.rs runs, then repeated results equal the baseline without shared error-detail state.

KEY_TAIL: SVERIF-FIX-R2-4-PYTHON-PARITY
TITLE: Check fresh Python binding parity
SIZE: m
DEPENDS_ON: none
TEXT:
F3 D5.13/D5.16: add fresh comparisons for ctypes and pyo3, not copies of the original fixtures. Ignored tests to turn on: none.
Files it may change: python/tests/, python/pyo3/tests/, tools/sverif/, tests/sverif/generated/, docs/sverif/report.md.
Limits: tests only. Preserve binding implementations and dependencies. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given 20 fresh points per release function/type and a native Rust reference, when Python binding replay tests run, then ctypes and pyo3 are bit-equal to Rust for identical inputs and map errors correctly.
2. Given the ten TVM functions, when Python binding replay tests consume independent O/S evidence, then both bindings satisfy oracle tolerances and D5.16's one-ulp comparison.

KEY_TAIL: SVERIF-FIX-R2-5-SOURCE-DOC-AUDITS
TITLE: Finish upstream and documentation audits
SIZE: m
DEPENDS_ON: none
TEXT:
F3 D1.9/D2.19/D6.6/D6.9: obtain the permitted upstream source through an owner-authorized source route, check API and numeric parity, compare the six documentation tables with the 42-function list and complete the identity audit. The current session cannot fetch upstream. Ignored tests to turn on: none.
Files it may change: tools/sverif/, tests/sverif.rs, tests/fn_docs.rs, docs/sverif/report.md, docs/sverif/generated/.
Limits: tests only. Read no denied source; no unverified locator, dependency, machine identity or absolute machine path. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the licensed source with its recorded hash, when tests/sverif.rs and tools/sverif/ compare names and shared valid inputs, then every upstream name is accounted for and numeric differences meet the stated bounds or documented API exceptions.
2. Given README and the validation/C/Go/Python/wasm tables, when tests/fn_docs.rs checks normalized function names, then all 42 appear consistently.
3. Given tracked source and documents, when a tests/fn_docs.rs audit runs, then prohibited machine identities, development names and absolute machine paths are absent without scanning build products.

KEY_TAIL: SVERIF-FIX-R2-6-VALIDATION-AUDIT
TITLE: Complete tolerance and mutation evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F3 D7.4/D7.8/D7.9/D7.10: recompute historical calibration evidence, finish the interrupted mutation report and run the four exact scratch-copy probes. Recheck the unchanged gate with a provisioned writable Wine runtime; do not change the gate to bypass the harness. Ignored tests to turn on: none.
Files it may change: tools/sverif/, tests/sverif.rs, docs/mutants/, docs/sverif/report.md, docs/sverif/generated/.
Limits: tests only. Do not change original fixtures, implementation or tolerance checks. Summarize evidence without reading logfiles. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the historical fixture inputs and generator calibration, when tools/sverif/ recomputes NumPy error bounds, then each k satisfies M9 or has the required recorded tolerance exception.
2. Given the previously interrupted mutation scope, when the checks named in docs/mutants/6-annuity-depreciation.md complete, then the report gives the required score and a reason for every survivor.
3. Given isolated scratch copies, when the four D7.10 pv/ipmt/irr/inverse mutations run, then the corresponding Rust tests fail and the original tree remains unchanged.
4. Given a writable provisioned Wine runtime, when tools/gate.sh runs, then the XLL harness passes and the last line is GATE GREEN.
