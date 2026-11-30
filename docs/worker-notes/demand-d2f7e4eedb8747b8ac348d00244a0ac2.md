Implement the remaining WebAssembly schedule and array calls within the assigned file set.
Read the repository rules, core signatures, and replay closures before writing dispatch code.
Add direct-core comparison and error tests first, and confirm they fail on the base.
Update the ABI documentation, run focused tests, and finish with the project gate.
The new direct-core array and schedule tests fail on the base with BadCall; scalar tests still pass. Implementing checked buffer sizing and dispatch next.
All focused tests now pass for both float types; completed the 42-function ABI table and documented both limits. Running the full repository gate.
Finished: focused tests pass, and tools/gate.sh exited 0 with final line GATE GREEN. The optional microcontroller target check was skipped because that target is not installed; implementation and documentation are complete.
