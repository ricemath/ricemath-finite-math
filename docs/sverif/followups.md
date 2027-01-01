# Open verification follow-up

Rechecked 2027-01-01 (UTC), task base `07f770cf5776884a17741c84d272c333962dc61b`.
The D2.21 report qualification is restored and its unchanged regression passes.
F1, F2, F4 and F5 remain closed on the 45 focused Rust checks.

**F3 — B — D5.16 and D7.9 remain open.**

## D5.16: pure Go one-ulp parity

The current pure Go fresh test allows an oracle-tolerance fallback for `npv`,
`irr`, `rate` and `mirr`. The strict diagnostic in `report.md` rejects that
fallback and again fails on 15 of 120 fresh TVM points against the newly
generated Rust reference. C, wasm, Go cgo, ctypes and
pyo3 focused checks pass. No mathematical implementation was changed here.

A follow-up must bring pure Go within the existing one-ulp criterion and
retain the oracle-bound checks. Given the fresh Rust reference from
`capi/tests/fresh_parity.rs`, when `go/fresh_parity_test.go::TestFreshTVMParity`
checks all 120 points without the fallback, then every result must be within
one ulp and the oracle bound. Include the 15 failing cases named in the
report. Do not loosen D5.16 or substitute a passing oracle-only test for it.

## D7.9: full mutation score


The current report records the independent recheck of the closed findings.
The remaining mutation work is a full factory mutation scan on `src/annuity.rs`,
`src/depreciation.rs` and `src/tvm.rs`. Enumeration alone does not prove the
score, and the historical partial scan used an older inventory.

```sh
cargo mutants -p ricemath-finite-math -f src/annuity.rs -f src/depreciation.rs -f src/tvm.rs --list --json
nice -n 10 cargo mutants -p ricemath-finite-math -f src/annuity.rs -f src/depreciation.rs -f src/tvm.rs --test-tool nextest -j 2 -- -E 'not test(tracked_text_has_no_absolute_machine_paths)'
```

Use all test binaries except `tracked_text_has_no_absolute_machine_paths`,
which needs git metadata absent from the mutation scratch copy. Account for
every mutant in the inventory of the scanned source revision, with a killing
test or equivalence reason for each survivor or timeout. Read structured JSON
results. Record the complete score and dispositions in
`docs/mutants/6-annuity-depreciation.md`, then recheck D7.9.

The mutation scan is a limit of the available execution evidence and session budget; no
prohibited source is required. The historical nine misses have targeted tests
or reasons, but these do not establish a full current score. The factory scan
is already identified as work outside this repository recheck; no additional
source or input request is needed.

The factory must also run `tools/gate.sh` on the final head and confirm exit 0
with last line `GATE GREEN`. This session is explicitly restricted to focused
checks and does not claim a new full-gate result.
