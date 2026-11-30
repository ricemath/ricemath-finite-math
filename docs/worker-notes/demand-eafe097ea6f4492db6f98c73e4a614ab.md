Implement the absorbing-chain functions within the assigned module and specs.
Read the seed contracts and linear-system API before choosing workspace layouts.
Write replay and property tests first and verify that the missing functions fail.
Then implement, run focused tests and the declared gate, and record the outcome.
The replay and route P tests fail to compile because all three functions are absent, as required; the linear-system dependency is available. Next implement checked workspace layouts and the formulas.
All nine replay/property tests pass for f32 and f64 with unchanged fixture tolerances. Added validation, singularity, and arithmetic edge coverage; next run formatting and the full project gate.
The first gate found a type error in the new overflow edge test; corrected its dimension argument. Clippy now passes and the full gate is running again.
Finished: all three APIs and specs implemented; 10 absorbing tests pass, full gate exits 0 with GATE GREEN, protected paths unchanged. Microcontroller target check skipped because the target is not installed.
