# Notes demand-549efae17e404ae1a0d6fbab660a767d

- Task: resolve the merge conflict in capi/tests/smoke.c (branch vs dev-002).
- Both sides are lint refactors of the same smoke test. Plan: pick the lint-clean form that keeps every check, then verify with gcc, clang-tidy and the gate.
