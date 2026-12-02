I will add the permanent public-function rustdoc section check and wire it into the project gate.
I will read the repository plan and lint conventions before implementing the stdlib-only checker.
I will verify missing-section failures, run the check against the crate, and run the full gate.
The task permits the lint script and gate changes; any missing API documentation will be completed in place.
The gate already checks rustdoc links with -D warnings; regression tests now exercise missing sections, Result returns, attributes, recursive source discovery, and ignored comments/strings. When::factor needs the three mandatory sections.
The initial Rust tests failed before the checker existed. The first checker run correctly found When::factor; testing also caught tuple returns confusing Result detection, now corrected. The checker and gate step are written, and the helper documentation is completed.
Regression coverage now includes each required heading separately, headings inside example fences, neighboring functions, and callback Result types. Ruff findings are fixed in code rather than adding baseline exceptions. Starting the full declared gate next.
The first full gate stopped on Clippy's inline-format rule in the new Rust assertions; fixed without lint exceptions. The restarted gate has passed source checks, Clippy, and the lint-policy self-test and is building the C checks.
- 2026-12-02T07:11:11Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-f1c70368d1d24f36ab8f06ddeda7b300.md, src/input.rs, tests/fn_docs.rs, tools/gate.sh, tools/lint/check_fn_docs.py.
Workspace Rust tests and all 48 doctests passed, including the new When::factor example. The validation report matches; the gate is now checking no_std mode before rustdoc and platform checks.
The no_std test suite, all doctests, rustdoc with -D warnings, and the microcontroller build passed. The gate continues with scalar SIMD parity and remaining platform/C/WebAssembly/Go checks.
Scalar parity checks and ARM Clippy/no_std builds passed; ARM tests are running under QEMU. No additional implementation changes are needed while the remaining gate checks run.
All Rust, ARM/QEMU, C, and WebAssembly checks passed. The gate stopped at Go Staticcheck because its default cache is read-only; rerunning with XDG_CACHE_HOME under target/ keeps cache writes inside the checkout without changing project code.
- 2026-12-02T07:14:43Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: docs/worker-notes/demand-f1c70368d1d24f36ab8f06ddeda7b300.md, src/input.rs, tests/fn_docs.rs, tools/gate.sh, tools/lint/check_fn_docs.py.
The gate rerun with a writable cache again passed Rust tests, doctests, rustdoc, and the microcontroller build. It is repeating the existing platform checks before retrying Go lint.
The writable cache resolved Go lint: Staticcheck and golangci-lint passed with zero issues. The full gate is now running Go race tests and cross builds; all earlier checks passed again.
Go race tests and benchmark checks passed. The final cross-platform builds are still running with the fresh writable cache; no failures have been reported.
Completed: the full declared gate exited successfully with GATE GREEN using XDG_CACHE_HOME under target/. The stdlib-only checker, Rust regression tests, gate integration, and missing When::factor documentation are complete; no fixture, dependency, or lint-baseline changes were needed.
