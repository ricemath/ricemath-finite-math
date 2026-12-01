Resolve the launcher merge conflicts while preserving both sides intent.
Inspect the AVX2 implementation and reproduce the failing checks.
Make targeted repairs, then run focused tests and the declared project gate.
Do not write git metadata; leave the resolved tree for the launcher.
Resolved smoke.c with the base refactor, preserving both precisions and all API checks; combined lint-baseline entries from both sides. Next: focused SIMD tests and the gate.
