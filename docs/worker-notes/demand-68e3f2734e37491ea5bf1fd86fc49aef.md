Add C error-detail checks in smoke, fixture replay, and concurrent replay.
Update the example and document the ABI and caller rules.
Keep core, header, fixtures, dependencies, and gate unchanged.
Run focused checks, then the declared gate; launcher handles commits.
Added smoke layout/clearing checks and shared replay detail comparisons; next run focused C/Rust checks.
Focused replay/thread tests passed (6 tests, under 0.1 seconds); extended rectangular replay and drafted ABI docs and example.
C smoke passed; example compiled and ran, and its exact output was copied into docs/c-api.md. Running the full gate next.
Gate caught an unfulfilled existing unsafe-block lint expectation after splitting calls; removed that expectation and reran the gate.
Gate requires exact baseline exception counts, so retained the existing thread unsafe-block structure and expectation; no baseline or production code changed.
C lint flagged struct memcmp; made the required whole-record byte comparison explicit with unsigned-char pointers, without suppressions.
- 2026-12-02T20:03:16Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: AGENTS.md, capi/examples/example.c, capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/c-api.md, docs/worker-notes/demand-68e3f2734e37491ea5bf1fd86fc49aef.md.
C lint and workspace tests passed; verified the append-only eight-line AGENTS diff and line limits directly, baseline unchanged. Gate continues in no_std mode.
Workspace tests, no_std tests, rustdoc and microcontroller build passed; waiting for remaining gate platform and language steps.
ARM tests, C smoke (328 checks), static/shared example output checks, and WebAssembly replay passed; gate reached Go checks.
Gate reached Go staticcheck but its default cache is read-only in this sandbox; rerunning unchanged gate with XDG_CACHE_HOME under target/.
- 2026-12-02T20:05:47Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: AGENTS.md, capi/examples/example.c, capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, docs/c-api.md, docs/worker-notes/demand-68e3f2734e37491ea5bf1fd86fc49aef.md.
Full rerun passed C/ARM/WebAssembly again; writable cache resolved Go staticcheck (0 issues), now running Go race tests and benchmarks.
Completed: unchanged tools/gate.sh exited 0 with final line GATE GREEN using XDG_CACHE_HOME under target/; all requested checks and docs are written, baseline unchanged. Launcher handles commits.
