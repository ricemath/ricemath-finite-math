Implement the amortization iterator and totals within the assigned module and specs.
Read the plan, provenance and spec contracts before writing the replay tests.
Confirm that tests fail against the stub, then implement stable closed forms.
Run the focused tests and repository gate; keep fixture and shared files unchanged.
Replay tests failed against the stub as expected; implemented scaled closed forms, exact final balance, and all four route P checks. Running focused validation next.
All 12 focused tests pass (both types, fixture counts, route P, exact iterator length and final zero). Added test crate documentation for the warnings-as-errors gate; full gate is running.
Completed: tools/gate.sh exited 0 with final line GATE GREEN; default and no_std host tests, clippy, docs, specs and fixture integrity all passed. Microcontroller build was skipped because its target is not installed. Only assigned implementation/test/spec paths and this required notes file changed.
