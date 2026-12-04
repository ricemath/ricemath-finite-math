Implement the 19 remaining Excel custom functions in the permitted Excel files.
Write parity and error tests first, then add functions using the existing engine and error handling.
Extend fixture replay to require every non-callback f64 wrapper member and report the replay count.
Run focused Excel checks and the declared project gate; keep the existing branch and leave commits to the launcher.
CodeGraph has no source entries; reviewed existing Excel dispatch and replay patterns. Preparing tests before adding adapters.
Wrote part3 tests first; built the wasm target. Checking that all 19 missing functions fail before implementation.
All 19 parity checks now pass. Corrected Markov error input because stochasticity is intentionally not checked; extending strict replay coverage and resolving lint/type checks.
Focused Excel suite passes: 29 tests, including 19 two-input parity checks and complete fixture replay. Full gate started; checking total changed lines against the 400-line limit.
Strict replay passed all 3129 f64 R lines; all 29 Excel tests passed. Full gate is running; only the three permitted Excel files and required worker notes differ from the checkout base.
Excel types, eslint and prettier pass. Final focused suite has 28 tests; removed redundant boundary checks already covered by replay to stay within the row line limit. Full gate passed workspace tests.
Gate passed no_std host tests, rustdoc and microcontroller build; SIMD checks are now running. No implementation changes remain.
Gate passed SIMD on x86_64 and ARM64, C checks, and wasm replay (6234 rows). It has reached Go checks; Excel source remains unchanged since focused validation.
Gate stopped at Go staticcheck because its default cache path is read-only. Rerunning unchanged gate with XDG_CACHE_HOME inside target to keep cache writes within the checkout.
- 2026-12-04T12:25:34Z launcher: no commit for 60 s; 612 s elapsed. Files changed so far: docs/worker-notes/demand-be893d4da8e0444da3d58ede2f95b825.md, excel/src/functions.ts, excel/tests/part3.test.ts, excel/tests/replay.test.ts.
Gate rerun with workspace-local XDG cache is passing; cached Rust checks completed again and scalar/SIMD parity checks continue.
Workspace-local cache resolved Go staticcheck. Go lint and race tests passed; cross builds are running.
Go cross builds, ctypes Python tests and Perl checks passed. Gate is now building and testing the PyO3 package before MATLAB and Excel steps.
PyO3 and MATLAB checks completed. Excel gate passed strict types, eslint, prettier and all 28 tests; replay count is 3129 f64 R lines. Existing add-in packaging steps skip because their tooling is absent; XLL checks remain.
Full gate reached XLL linking and stopped after Excel passed. Reproducing the linker failure directly to identify whether it is an environment issue; no XLL source changes are authorized.
XLL links successfully in isolation. Gate leaves CARGO_TARGET_DIR at target/pyo3, while its XLL link step expects target/x86_64-pc-windows-gnu; prebuilt that expected library without editing source. Rerunning the unchanged gate.
Final gate rerun is passing through SIMD checks; both prior blockers were handled through local cache/build preparation, with no gate or XLL source edits.
Final rerun passed Go, Python and Perl again and is at MATLAB checks. The 19 adapters and complete replay tests remain unchanged.
Stopped for owner direction: Excel implementation and all 28 tests pass, replaying 3129 f64 R lines; final gate fails on pre-existing XLL misc-include-cleaner errors for size_t in two protected files. Recorded options in NEEDS_OWNER.json; no gate, XLL or other protected source was edited.
