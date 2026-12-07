KEY_TAIL: SVERIF-FIX-R3-1-FRESH-EVIDENCE-REPRODUCIBLE
TITLE: Make the fresh oracle evidence reproducible again
SIZE: m
DEPENDS_ON: none
TEXT:
F5: `python3 -I -B tools/sverif/fresh_points.py --check` fails at f64 irr case 2 because the generator draws its points from base rows of the original fixture files, and the F4 fix added rows to those files. Make the generator choose its base rows from a fixed set, or regenerate the evidence and rerun every fresh consumer. Ignored tests to turn on: none.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only. Do not change the implementation, the original fixtures or tools/oracle/. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the committed fresh evidence, when `python3 -I -B tools/sverif/fresh_points.py --check` runs, then it exits 0 and reports every O/S row checked.
2. Given a later change that adds rows to the original fixture files, when the generator runs with the same seed, then it gives the same fresh points.
3. Given the fresh evidence, when `cargo test --offline --test sverif` and the C, wasm, Go and Python fresh replay tests run, then all pass.

KEY_TAIL: SVERIF-FIX-R3-2-PYTHON-FRESH-PARITY
TITLE: Compare Python bindings with the Rust reference on fresh points
SIZE: m
DEPENDS_ON: none
TEXT:
F3 D5.13/D5.16: python/tests/test_fresh_parity.py and python/pyo3/tests/test_fresh_parity.py replay six fresh points per function and type against oracle tolerance only. Add 20 fresh points per release function and type and compare ctypes and pyo3 results with the Rust reference that capi/tests/fresh_parity.rs writes. Run the pyo3 tests with the extension built. Ignored tests to turn on: none.
Files it may change: python/tests/, python/pyo3/tests/, tools/sverif/, tests/sverif/generated/, docs/sverif/report.md.
Limits: tests only. Do not change binding implementations or dependencies. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given 20 fresh points per release function and type, when the ctypes and pyo3 fresh parity tests run, then each result is bit-equal to the Rust reference for the same inputs and each error maps to the same kind.
2. Given the ten TVM functions, when the Python fresh parity tests run, then both bindings meet the oracle tolerance and agree within one ulp of Rust.

KEY_TAIL: SVERIF-FIX-R3-3-MUTATION-SCORE
TITLE: Finish the annuity and depreciation mutation score
SIZE: m
DEPENDS_ON: none
TEXT:
F3 D7.9: the cargo-mutants scan of src/annuity.rs, src/depreciation.rs and src/tvm.rs stopped at 166 of 289 with 9 missed mutants. Run the full scan with all test binaries and give a reason or a killing test for every survivor. Ignored tests to turn on: none.
Files it may change: tests/mutants_6_annuity_depreciation.rs, tests/mutants_4_tvm.rs, docs/mutants/, docs/sverif/report.md.
Limits: tests only. Do not change the implementation. Summarize the result without reading logfiles. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 289 mutants of the three modules, when cargo-mutants runs with all test binaries, then docs/mutants/6-annuity-depreciation.md gives the full count and the score that D7.9 requires.
2. Given each missed mutant, when docs/mutants/6-annuity-depreciation.md is read, then it names a test that kills it or a reason why it is equivalent.

KEY_TAIL: SVERIF-FIX-R3-4-UPSTREAM-PARITY
TITLE: Check API and numeric parity with the permitted upstream
SIZE: m
DEPENDS_ON: none
TEXT:
F3 D1.9/D2.19: no permitted upstream source is in the repository and numpy_financial is not installed. Get the source through an owner-authorized route, record its hash and compare names and shared valid inputs. Ignored tests to turn on: none.
Files it may change: tools/sverif/, tests/sverif.rs, tests/sverif/generated/, docs/sverif/report.md.
Limits: tests only. Read no denied source; write no unverified locator, dependency, machine identity or absolute machine path. Each new test under one minute; no whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the permitted upstream source with its recorded hash, when tools/sverif/ lists its public names, then each name maps to a release function or a documented API exception.
2. Given shared valid inputs, when tests/sverif.rs compares the crate with the recorded upstream values, then each difference meets the stated bound.
