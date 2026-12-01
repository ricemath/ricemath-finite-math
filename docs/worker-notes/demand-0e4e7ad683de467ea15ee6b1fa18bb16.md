# Worker notes demand-0e4e7ad683de467ea15ee6b1fa18bb16
- Goal: resolve review finding: tools/gate.sh exits 1 (clang-tidy on capi/ C files).
- Plan: find the tidy step and config, check whether base is also red, fix narrowly, run gate.
- Red cause: clang-tidy findings in capi/examples/example.c and capi/tests/smoke.c, files this branch had not changed.
- Fix: split smoke.c into small functions (same checks), isolate declarations, add braces. No NOLINT, no tools/ change.
- Done: tools/gate.sh exit 0, GATE GREEN, smoke test 289 checks. Nothing remains.
