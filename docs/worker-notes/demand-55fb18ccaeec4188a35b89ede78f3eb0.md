Implement the planned C API workspace member and time-value wrappers within the named file set.
Read the repository plan and rules, then write tests before wrapper implementation.
Check bit equality, error behavior and ABI layout, then run the declared gate.
Keep the core crate and generated fixtures unchanged.
Tests first confirmed the base has no C API package; the new wrapper crate builds and all four focused tests pass, including bit equality and panic capture. Next check formatting, line budget and the full gate.
Completed: all 14 scalar wrappers, status mapping, fixed-layout thread-local errors and static strings. Focused tests pass; the project gate ended GATE GREEN (microcontroller target unavailable and skipped). Verified the lockfile adds only the local C API member and the core, fixtures and tools are unchanged.
