Implement the C99 header and smoke program against the existing Rust C ABI.
Read repository rules and all C exports; preserve existing implementations and gate steps.
Exercise every export, layout, exact examples, and error records; add offline gate checks.
Verify the deliberate int64_t layout failure, restore the header, and run the full gate.
- 2026-11-30T08:05:38Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-a3badf26b8274c9d85d1bbbd67be622d.md.
Started with the smoke test: compilation failed as expected because the header did not exist; wrote the hand-authored ABI declarations next.
Focused C99 smoke and C++11 header checks passed; added gate steps took 2.843 seconds including initial release build.
Commit-message evidence: smoke has 289 checks; added gate steps took 2.843 s including initial release build. The int64_t status mutation was tried once: compilation succeeded, smoke exited 1 (error size/name/reason offsets and both error records failed); correct int32_t header restored. No ABI discrepancy required a Rust change.
All 87 header declarations are unique and present as calls in the preprocessed smoke program; smoke runtime measured 0.0009 s. Full offline gate is running; Rust tests and the C ABI unit tests have passed so far.
Finished: tools/gate.sh exited 0 with final line GATE GREEN; C99 smoke printed 289 checks and C++11 passed, with no C steps skipped. Existing optional thumbv7em target was unavailable. Original gate steps are byte-for-byte preserved; src/, tests/, capi/src/lib.rs remain unchanged. Launcher owns commits; retain the mutation result and 2.843 s added-step timing in its commit message.
