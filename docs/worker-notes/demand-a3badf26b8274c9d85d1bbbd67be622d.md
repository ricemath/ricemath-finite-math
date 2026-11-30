Implement the C99 header and smoke program against the existing Rust C ABI.
Read repository rules and all C exports; preserve existing implementations and gate steps.
Exercise every export, layout, exact examples, and error records; add offline gate checks.
Verify the deliberate int64_t layout failure, restore the header, and run the full gate.
- 2026-11-30T08:05:38Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-a3badf26b8274c9d85d1bbbd67be622d.md.
Started with the smoke test: compilation failed as expected because the header did not exist; wrote the hand-authored ABI declarations next.
