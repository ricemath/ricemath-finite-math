Resolve the README merge conflict against dev-002 while keeping both sides' documentation intent.
Read PLAN.md and AGENTS.md before changing the conflicted document.
Inspect the conflict and the declared gate, then make the smallest documentation repair.
Run the project gate and record its result; leave git metadata to the launcher.
Resolved the sole conflict by retaining both Excel XLL and Office.js add-in bullets; README link and conflict-marker checks pass, and the full gate is running.
README regression and whitespace checks pass; Rust documentation examples and link tests pass in the gate, which continues through the remaining checks.
Gate Rust documentation tests passed, including README links and examples; remaining Rust suites continue without reported failures.
Host and aarch64 Rust checks and C smoke/documentation checks passed; the gate has reached WebAssembly and the language bindings.
WebAssembly replay passed all 6234 rows with equal bits and 19 wrapper checks; Go lint passed and race-detector tests are running.
Go race tests, benchmarks, and cross builds passed; Python binding lint passed and package tests are running. No further edits are needed for the conflict.
Python ctypes (38 tests), Perl (2147 tests), and Python pyo3 (29 tests) passed; the gate is checking MATLAB before Excel and XLL.
Gate exposed MinGW rejection of %zu diagnostics in the existing XLL documentation test; changed them to %llu with explicit unsigned long long casts, and the focused Windows compiler check passes. MATLAB and Excel tests passed.
The focused MinGW harness syntax check passes with warnings as errors; a fresh full gate is passing its Rust and SIMD checks using cached builds.
Full gate rerun again passed Rust, C, WebAssembly, Go and Perl checks; awaiting MATLAB, Excel and the corrected XLL documentation harness.
XLL now cross-compiles, but clang-tidy found the harness could read after EOF or a read error; guarded that trailing-data check with stream status checks, preserving failure detection.
- 2026-12-04T20:20:20Z launcher: no commit for 60 s; 694 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release-ci.yml, README.md, docs/excel.md, docs/worker-notes/demand-2f199310cb5d45bfb38ff2ac2231bb0b.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel/examples/example.ts, excel/generated/functions.json, excel/manifest.xml, excel/src/functions.html.
Moved trailing-data validation into a small helper to satisfy the harness complexity limit while rejecting read errors and trailing bytes without rereading EOF streams; checking with clang-tidy before the running gate reaches XLL.
Focused XLL clang-tidy passes with no errors; whitespace checks pass. Full gate has again passed Rust, C, WebAssembly, Go and Perl and is finishing the bindings.
Python pyo3 and MATLAB checks passed again, including all 6234 MATLAB replay rows; awaiting final Excel and XLL build, lint and Wine checks.
Final result: README conflict resolved with both Excel links retained; XLL format diagnostics and stream-state checks fixed. Full gate passed through XLL cross-build, clang-tidy and cppcheck; Wine runtime could not start because /run/user/1000/wine is read-only. XLL UDF/documentation harness under Wine remains unverified in this environment; GATE GREEN was not reached. Final README and whitespace checks pass.
