# demand-d9fdefa235314fba812f28d104873dca
Goal: make tools/gate.sh green again (review: a node test fails, "# fail 1").
Plan: run the gate, find the failing node test (likely gate-prerequisites.mjs SKIPPED count), fix it within owner rule (1), commit.
- gate failed at gate-prerequisites.mjs: 'SKIPPED: maturin is not installed' is not an allowed SKIPPED text. Fix: missing maturin now fails the gate (DoD: wheel step not SKIPPED). Re-running gate.
- 2026-12-07T21:33:28Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, tools/gate.sh.
- 2026-12-07T21:34:28Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, tools/gate.sh.
- 2026-12-07T21:35:29Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, tools/gate.sh.
- 2026-12-07T21:36:30Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, tools/gate.sh.
- 2026-12-07T21:37:30Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, tools/gate.sh.
- 2026-12-07T21:38:30Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, tools/gate.sh.
- 2026-12-07T21:39:32Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, tools/gate.sh.
- 2026-12-07T21:40:33Z launcher: no commit for 60 s; 545 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, tools/gate.sh.
- 2026-12-07T21:41:33Z launcher: no commit for 60 s; 605 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, tools/gate.sh.
- next failure: test_layer_parity used nonexistent pyrmfinitemath.payment; now checks annuity_pv and every compiled name. Re-running gate.
- 2026-12-07T21:43:04Z launcher: no commit for 60 s; 696 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, python/pyo3/tests/test_layer_parity.py, tools/gate.sh.
- 2026-12-07T21:44:04Z launcher: no commit for 60 s; 757 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, python/pyo3/tests/test_layer_parity.py, tools/gate.sh.
- 2026-12-07T21:45:05Z launcher: no commit for 60 s; 817 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, python/pyo3/tests/test_layer_parity.py, tools/gate.sh.
- 2026-12-07T21:46:05Z launcher: no commit for 60 s; 878 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, python/pyo3/tests/test_layer_parity.py, tools/gate.sh.
- 2026-12-07T21:47:05Z launcher: no commit for 60 s; 938 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, python/pyo3/tests/test_layer_parity.py, tools/gate.sh.
- 2026-12-07T21:48:06Z launcher: no commit for 60 s; 998 s elapsed. Files changed so far: docs/worker-notes/demand-d9fdefa235314fba812f28d104873dca.md, python/pyo3/tests/test_layer_parity.py, tools/gate.sh.
- done: tools/gate.sh exit 0, last line GATE GREEN; wheel step ran (compiled module in use, replay 7 passed), no SKIPPED.
