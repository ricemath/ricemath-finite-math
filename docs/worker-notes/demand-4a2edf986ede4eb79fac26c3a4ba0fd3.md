I will reproduce the retained Ada formatting failure and inspect the existing implementation.
I will keep the change within the Ada row and preserve its fixture and helper checks.
I will run focused Ada checks, then the declared project gate, and record the results.
Reproduced the gnatformat failure, formatted the Ada helper body, and passed gnatformat plus all seven AUnit tests; next run the full gate.
Verified the source diff changes only whitespace; the full gate has passed prerequisites, fixture integrity, specs, and Rust clippy and continues through binding checks.
- 2026-12-15T02:54:20Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, ada/src/ricemath_finite_math-libm64.adb, docs/worker-notes/demand-4a2edf986ede4eb79fac26c3a4ba0fd3.md.
The gate passed C, JavaScript, Python, and shell lint and is compiling Rust tests; no additional source change is needed so far.
The full gate remains in the Rust test build with no new diagnostics; waiting for the required gate result.
Rust workspace tests and doctests passed, and the validation report matched; the gate now checks the no-default-features build.
The no-default-features test build is still compiling without new diagnostics; continuing the required gate run.
The no-default-features build completed successfully and its tests are passing so far; the source change remains formatting only.
No-default-features tests, documentation, the microcontroller build, and SIMD clippy passed; SIMD tests are compiling next.
SIMD tests are still compiling without new diagnostics; continuing full validation before handoff.
The SIMD test build has no new output; focused Ada checks remain green and the full gate is still running.
SIMD tests and forced-scalar checks passed; the gate moved to the aarch64 SIMD checks.
The aarch64 build continues without new diagnostics; no additional changes have been needed.
The aarch64 clippy check and build passed; cross-target batch tests are compiling for QEMU.
The QEMU test build is still compiling without errors; waiting for the next gate result.
All aarch64 unit tests passed under QEMU; cross-target batch tests are running.
Cross-target tests and C smoke tests passed; WebAssembly replay passed all 7040 fixture rows with equal bits.
WebAssembly documentation checks and Go lint passed; Go race tests and benchmarks precede the Ada gate steps.
Go race tests, benchmarks, and cross builds passed; the gate is checking the Go module in isolation next.
Ada gate steps passed: warnings-as-errors build, gnatformat, all 50 SPARK checks, and all seven AUnit tests; gnatcheck was skipped because it is absent. Remaining bindings are next.
Python ctypes tests passed all 58 cases and the Python extension wheel built; installation and replay checks follow.
Python wheel tests and Perl tests, including the standalone package, passed; separate PyO3 package checks are running.
Separate PyO3 clippy and release build passed; the package wheel is building next.
All 41 PyO3 tests passed; MATLAB lint and replay passed all 7040 fixture rows with zero differences.
Excel passed all 40 tests and its add-in build; the gate is checking the native XLL binding next.
The gate passed Ada and later binding checks but Wine failed because /run/user/1000 is read-only; rerunning with XDG_RUNTIME_DIR in writable Ada build output.
Rerunning the gate with a command-local writable runtime directory; cached prerequisite and Rust checks are passing again.
The rerun passed standard and no-default-features Rust checks again and is progressing through SIMD checks.
SIMD checks passed again; the rerun reached QEMU batch tests with no failures.
The rerun passed Ada build, formatting, proofs, and all AUnit tests again, then Python checks; Perl checks are next.
Perl tests and standalone package checks passed again; finishing PyO3, MATLAB, Excel, and the Wine harness rerun.
PyO3 passed all 41 tests again and MATLAB lint passed; Octave tests are running before the final Excel and XLL checks.
MATLAB replay and all 40 Excel tests passed again; the rerun has reached XLL with the writable runtime directory set.
Wine ignored the command-local runtime override and again failed on read-only /run/user/1000/wine; the full gate cannot finish in this environment.
Finished: retained Ada formatting failure is fixed; focused checks and both gate runs passed Ada build, format, 50 proofs, and seven AUnit tests. The outstanding test is the gate XLL UDF harness under Wine.
