I will inspect the repository rules and the existing MATLAB implementation before changing it.
I will finish the header generator, MEX gateway, wrappers, and MATLAB gate checks within the task scope.
I will run focused checks and the declared gate, and record any unavailable host tools or remaining failures.
Existing generator drift checks, ruff, and all three miss_hit tools pass; Octave and mkoctfile are absent. Added the incompatible-shape regression before fixing its error identifier.
Shape validation now rejects incompatible dimensions with invalid_input; miss_hit still passes. GCC, clang-tidy and cppcheck pass against a temporary declaration-only MEX API surrogate, which cannot replace an Octave build. Generator probes passed for modified, stale and missing files in a temporary output tree.
