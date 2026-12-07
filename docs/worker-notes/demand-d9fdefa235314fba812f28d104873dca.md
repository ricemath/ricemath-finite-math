# demand-d9fdefa235314fba812f28d104873dca
Goal: make tools/gate.sh green again (review: a node test fails, "# fail 1").
Plan: run the gate, find the failing node test (likely gate-prerequisites.mjs SKIPPED count), fix it within owner rule (1), commit.
