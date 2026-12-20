Release metadata is still at 0.1.1 on the assigned base; the task is not already done.
Apply only the listed 0.1.2 metadata, release notes and matching test/gate expectations.
Remove the root publishing guard while preserving guards in binding manifests.
First run the requested README assertion as a failing test, then run focused checks and the repository gate.
The new README release assertion failed on 0.1.1 as expected; all listed source texts matched and the exact release edits are now applied. Running the focused README suite and declared gate next.
All 8 README tests pass; diff review confirms the requested replacements and preserved history. Root version/guard and unchanged binding-guard assertions pass; the gate passed prerequisite, metadata, fixture, spec, formatting and clippy checks and continues.
The gate cleared C, JavaScript, Python and shell lint and has started the Rust test suite. No release edit needed adjustment; continuing the gate.
Workspace Rust tests and all 48 core doctests passed; the validation report matches. The gate is now checking no_std mode and then the binding surfaces.
The no_std host tests and doctests passed, and cargo doc completed with warnings denied. The gate continues with cross-target and binding checks.
Microcontroller no_std build passed; SIMD clippy and unit tests passed and SIMD integration tests continue. The only extra file is this worker note required by the session instructions.
SIMD integration tests, scalar-forced tests and ARM NEON clippy/no_std builds passed. The gate is running ARM batch tests under qemu; no failures so far.
ARM emulation passed all 27 unit tests including NEON parity; ARM batch tests are still progressing successfully. Continuing the unchanged gate.
ARM tests, C smoke/header/examples and WebAssembly checks passed; all 7,040 wasm fixture rows match native bits. Go lint passed and its race-enabled tests are running.
Go race tests and benchmark smoke runs passed; cross builds for Linux, macOS, Windows, WebAssembly and big-endian Linux are running. Waiting for the remaining binding checks.
Go cross builds and standalone module tests passed. Ada built and formatted successfully; gnatprove proved all 50 checks, while the gate reported gnatcheck skipped. Ada runtime tests are next.
The gate stopped at Ada test Errors and constants : Version equals Cargo.toml (21/22 passed): Ada still reports 0.1.1. Ada files are outside the explicit release edit list, so no out-of-scope fix was made. Running the remaining declared gate steps separately to validate the other bindings.
The remaining checks passed all 58 Python ctypes tests, then the wheel build failed because python/pyo3/Cargo.lock needs updating under --locked. That lockfile is not in the allowed edit list. Checking the authorized Perl, MATLAB and Excel surfaces independently next; the full gate remains failed.
- 2026-12-20T18:10:13Z launcher: no commit for 60 s; 730 s elapsed. Files changed so far: CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, docs/worker-notes/demand-1ee85ece75804ae0abcfe6ad82718dac.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/CHANGELOG.md, go/INSTALL.md.
Perl syntax, POD, critic, tidy, all 8,457 repository tests and all 8,390 standalone tarball tests passed. MATLAB lint passed and Octave/Excel checks continue. The first extracted Perl check lacked its helper; reran it with the exact helper and all Perl checks passed.
MATLAB/Octave replay passed all 7,040 fixture rows with zero differences; Excel generation and TypeScript checks are running. No files outside the requested edits and mandatory worker note were changed.
Final validation: Excel lint, formatting, manifest, all 40 Node tests and add-in build passed; MATLAB replay passed 7,040 rows. All requested release edits are present, with no missing source text. Work stops partial because the full gate cannot pass without out-of-list Ada version and python/pyo3/Cargo.lock updates; those files remain untouched. No publish, push or git write was performed.
