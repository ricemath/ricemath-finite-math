# demand-d9fdefa235314fba812f28d104873dca
Goal: make tools/gate.sh green again (review: a node test fails, "# fail 1").
Plan: run the gate, find the failing node test (likely gate-prerequisites.mjs SKIPPED count), fix it within owner rule (1), commit.
- gate failed at gate-prerequisites.mjs: 'SKIPPED: maturin is not installed' is not an allowed SKIPPED text. Fix: missing maturin now fails the gate (DoD: wheel step not SKIPPED). Re-running gate.
