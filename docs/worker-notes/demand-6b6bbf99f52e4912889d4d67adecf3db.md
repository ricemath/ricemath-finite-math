D58: gate SIMD behind an opt-in feature; keep default scalar arithmetic and forbid unsafe code.
Add regression tests first, then update dispatch, lint policy, gate and documentation.
Verify both feature modes, deliberate unsafe rejection, and the complete project gate.
No git writes; launcher records the final files and verification notes.
Regression failed as intended: default kernel was AVX2 instead of scalar. Added feature gates, scalar fallback and gate/documentation changes; updating lint policy next.
UNSAFE-PROBE: temporarily inserted unsafe {} in scalar batch_kernel; default cargo build rejected it at forbid(unsafe_code). Restored source immediately; include this result in the launcher commit message.
Feature comparison exposed a test setup error: zero-size matrices are invalid. Kept empty-batch coverage, skipped only the invalid matrix setup; unsafe probe passed as expected.
Default clippy and lint checks pass. Review found the subprocess comparison must forward the aarch64 QEMU runner; added that before the gate reaches cross-target tests.
Gate stopped at benchmarks_doc: it requires the original scalar command verbatim. Documented both scalar and feature-enabled commands rather than editing the protected test. Restarting focused checks and gate.
Benchmark document regression now passes with both commands. Restarted gate; default workspace tests are progressing with no further failure.
Default/no_std tests, docs and thumb build pass. SIMD clippy required an explicit assertion; now require all 58 comparison records, strengthening coverage. Running SIMD clippy before the full gate restart.
SIMD focused clippy/test rerun and complete gate are in progress; waiting for cross-target and wrapper checks.
aarch64 QEMU tests passed, including the new subprocess bit comparison (0.27 s). Default and feature paths, lint self-tests and no_std builds pass; gate has reached C/Wasm wrapper checks.
Final wrapper checks continue after successful C and Wasm replay; no arithmetic, fixture, lockfile or wrapper-source changes were needed.
Gate environment failure: staticcheck attempted to write its read-only home cache. Rerunning unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE redirected to task-local /tmp caches.
Gate rerun uses writable temporary caches. All implementation changes are complete; checking the remaining gate result before handoff.
Writable-cache rerun passes Go lint with zero issues; race tests and remaining wrappers are running. Quick benchmark checks are running in default and SIMD feature modes.
Quick benchmarks pass: default reports scalar and SIMD feature reports AVX2. Go lint, race tests and cross builds pass; final wrapper gate checks continue.
Python ctypes (38), pyo3 (20) and Perl (2147) tests pass. MATLAB lint passes; gate is checking Octave and then Excel.
COMPLETE: unchanged tools/gate.sh command exited 0 with final line GATE GREEN using XDG_CACHE_HOME=/tmp/finitemath-d58-cache GOLANGCI_LINT_CACHE=/tmp/finitemath-d58-cache/golangci-lint. Both quick benchmark modes pass. Unsafe rejection recorded above for the launcher commit; no git writes performed.
