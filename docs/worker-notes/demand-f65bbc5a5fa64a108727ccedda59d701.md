I will port depreciation and interest to the existing generic Ada library.
I will read the project plan and existing error and fixture helpers first.
I will write replay and behavior tests before implementing the packages.
I will keep edits within Ada plus this required note and run the project gate.
Tests were written first; the initial build failed for missing target packages. Added named bounds and count helpers, and both generic module ports; now checking compilation and fixture replay.
All 350 target fixture rows pass in both precisions, with Rust route P properties. Added boundary tests; checking the 400-line budget and the full gate next.
Boundary tests and all 17 AUnit tests pass. gnatformat and diff checks pass; all subprograms remain below 80 lines. The full gate is running.
- 2026-12-15T09:17:27Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: ada/src/ricemath_finite_math-depreciation.adb, ada/src/ricemath_finite_math-depreciation.ads, ada/src/ricemath_finite_math-interest.adb, ada/src/ricemath_finite_math-interest.ads, ada/src/ricemath_finite_math-numeric.ads, ada/tests/finance_checks.adb, docs/worker-notes/demand-f65bbc5a5fa64a108727ccedda59d701.md.
Rust default and no_std tests pass. The gate is checking SIMD and the language bindings; no code changes are needed.
- 2026-12-15T09:19:28Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: ada/src/ricemath_finite_math-depreciation.adb, ada/src/ricemath_finite_math-depreciation.ads, ada/src/ricemath_finite_math-interest.adb, ada/src/ricemath_finite_math-interest.ads, ada/src/ricemath_finite_math-numeric.ads, ada/tests/finance_checks.adb, docs/worker-notes/demand-f65bbc5a5fa64a108727ccedda59d701.md.
SIMD tests pass on the host. The gate is now running AArch64 cross tests; the Ada code remains unchanged.
AArch64, C, WebAssembly and Go checks pass so far. Waiting for the remaining binding checks and final Ada gate steps.
Ada gate build, formatting, SPARK proofs and all 17 AUnit tests pass; gnatcheck is unavailable. The gate continues through other bindings.
- 2026-12-15T09:22:59Z launcher: no commit for 60 s; 724 s elapsed. Files changed so far: ada/src/ricemath_finite_math-depreciation.adb, ada/src/ricemath_finite_math-depreciation.ads, ada/src/ricemath_finite_math-interest.adb, ada/src/ricemath_finite_math-interest.ads, ada/src/ricemath_finite_math-numeric.ads, ada/tests/finance_checks.adb, docs/worker-notes/demand-f65bbc5a5fa64a108727ccedda59d701.md.
Python and Perl checks pass so far. Shortened package comments to keep the complete row within 400 added lines, including these notes.
Python wheel checks and MATLAB replay pass. Rechecked the Ada library build after shortening comments; waiting for the final gate steps.
- 2026-12-15T09:25:30Z launcher: no commit for 60 s; 875 s elapsed. Files changed so far: ada/src/ricemath_finite_math-depreciation.adb, ada/src/ricemath_finite_math-depreciation.ads, ada/src/ricemath_finite_math-interest.adb, ada/src/ricemath_finite_math-interest.ads, ada/src/ricemath_finite_math-numeric.ads, ada/tests/finance_checks.adb, docs/worker-notes/demand-f65bbc5a5fa64a108727ccedda59d701.md.
