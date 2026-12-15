I will port depreciation and interest to the existing generic Ada library.
I will read the project plan and existing error and fixture helpers first.
I will write replay and behavior tests before implementing the packages.
I will keep edits within Ada plus this required note and run the project gate.
Tests were written first; the initial build failed for missing target packages. Added named bounds and count helpers, and both generic module ports; now checking compilation and fixture replay.
All 350 target fixture rows pass in both precisions, with Rust route P properties. Added boundary tests; checking the 400-line budget and the full gate next.
Boundary tests and all 17 AUnit tests pass. gnatformat and diff checks pass; all subprograms remain below 80 lines. The full gate is running.
