Implement nper and rate within the assigned module and specs.
Read the repository plan, shared interfaces, and function specs before writing code.
Add replay and property tests first and confirm the missing functions fail to compile.
Use the shared solver and stable Float formulas, then run the focused tests and project gate.
The new replay/property tests failed as expected because nper and rate were missing; implemented stable formulas, input checks, shared solver calls, docs, and spec status changes next.
All six focused replay/property tests passed for f32 and f64; added zero-denominator and non-finite-input edge tests and fixed test documentation before the full gate.
Completed: all eight focused tests pass in std and no_std host modes; full tools/gate.sh exited 0 with GATE GREEN, including fixture integrity, specs, formatting, clippy, tests, and docs. Microcontroller target check was skipped because the target is not installed; protected files were not edited.
