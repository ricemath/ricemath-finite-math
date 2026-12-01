# Notes demand-549efae17e404ae1a0d6fbab660a767d

- Task: resolve the merge conflict in capi/tests/smoke.c (branch vs dev-002).
- Both sides are lint refactors of the same smoke test. Plan: pick the lint-clean form that keeps every check, then verify with gcc, clang-tidy and the gate.
- Resolved: smoke.c is now the dev-002 form (same checks as the branch's per-topic macro form). The branch's brace fix in capi/examples/example.c is kept.
- Passed: capi release build, strict gcc -fanalyzer on smoke.c, C99 -Werror compile and link of smoke.c and example.c, check_lints.py.
- Not run (needed approval, not retried): tools/gate.sh, clang-tidy, cppcheck, the smoke binary. Stopping here.
