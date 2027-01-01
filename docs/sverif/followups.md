# Open verification follow-up

**F3 — B — D7.9: full mutation score remains unverified.**

The current report records the independent recheck of the closed findings.
The remaining work is a full factory mutation scan on `src/annuity.rs`,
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

This is a limit of the available execution evidence and session budget; no
prohibited source is required. The historical nine misses have targeted tests
or reasons, but these do not establish a full current score. The factory scan
is already identified as work outside this repository recheck; no additional
source or input request is needed.

The factory must also run `tools/gate.sh` on the final head and confirm exit 0
with last line `GATE GREEN`. This session is explicitly restricted to focused
checks and does not claim a new full-gate result.
