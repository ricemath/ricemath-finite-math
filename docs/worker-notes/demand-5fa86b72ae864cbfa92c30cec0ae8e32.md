Implement lint standard v1 and its gate checks without changing numeric behavior.
Inspect current workspace configuration and gate before edits.
Add checker self-tests, strict configurations, and counted exception baselines.
Run focused lint checks, fixture integrity, then the declared project gate.
- 2026-12-01T05:59:24Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-5fa86b72ae864cbfa92c30cec0ae8e32.md.
Strict configurations and gate steps added; C conversion warnings fixed explicitly. Fixture generator restored to preserve its MANIFEST hash; collecting remaining Rust and Python baseline exceptions.
Checker self-test passes with 79 counted exceptions and 64 Ruff pairs. Workspace tests running; strict Clippy is blocked by the protected edge-input test file, awaiting owner scope decision.
