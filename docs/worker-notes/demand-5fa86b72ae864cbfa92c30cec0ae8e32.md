This attempt fixes the lint checker post-check findings without changing the task plan.
I will inspect the checker and existing validation helpers, then reduce complexity and add types.
I will preserve lint policy and baseline semantics and run the checker self-test and project gate.
- 2026-12-01T06:06:35Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .cargo/config.toml, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/worker-notes/demand-5fa86b72ae864cbfa92c30cec0ae8e32.md, examples/validation_report.rs, src/absorbing.rs, src/amortization.rs, src/cash_flows.rs.
Reproduced 22 Ruff findings. Split the checker by policy, source scanning, and baseline validation; replaced mutation lambdas with data to stay within eight functions.
Focused self-test now exercises nine rejected regressions. The Ruff baseline shrinks to S603 only for its required shell-free subprocess; the executable is resolved to an absolute path.
Checker has exactly eight AST functions and no lambdas; strict Ruff complexity rules now pass. The full project gate is running, including fixture integrity and validation-report comparison.
The declared gate stopped at 11 Clippy errors in tests/edge_inputs.rs, which this task explicitly protects. I will leave that file unchanged and run the remaining gate checks separately; this does not establish GATE GREEN.
Strict Ruff checks for annotations, line length, branches, statements and cyclomatic complexity pass. Reviewed tools/check_fixtures.py:main; its accumulation pattern is reused, but fixture hashing is unrelated to lint policy validation.
