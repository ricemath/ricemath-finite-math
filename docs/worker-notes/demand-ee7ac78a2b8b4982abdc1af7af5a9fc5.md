I will inspect the repository rules and the existing MATLAB implementation before changing it.
I will finish the header generator, MEX gateway, wrappers, and MATLAB gate checks within the task scope.
I will run focused checks and the declared gate, and record any unavailable host tools or remaining failures.
Existing generator drift checks, ruff, and all three miss_hit tools pass; Octave and mkoctfile are absent. Added the incompatible-shape regression before fixing its error identifier.
Shape validation now rejects incompatible dimensions with invalid_input; miss_hit still passes. GCC, clang-tidy and cppcheck pass against a temporary declaration-only MEX API surrogate, which cannot replace an Octave build. Generator probes passed for modified, stale and missing files in a temporary output tree.
Measured MATLAB checks: generated files 0.130 s, mh_style 0.405 s, mh_lint 0.468 s, mh_metric 0.360 s. The full gate passed workspace tests and is checking no_std; C header has no changes from the pinned base.
Octave and mkoctfile became available during the run. The isolated MATLAB probe initially omitted J and stopped before build; corrected the harness, confirmed every optional-tool skip, and started the real MEX build/tests and C-header lint.
The real MATLAB gate section passed all generation, miss_hit, C lint, MEX build and Octave checks in 18.899 s. A temporary copy of the old helper reproduced the regression (bsxfun nonconformant dimensions); the corrected helper passes. Full gate continues through cross-platform checks.
