Implement lint standard v1 and its gate checks without changing numeric behavior.
Inspect current workspace configuration and gate before edits.
Add checker self-tests, strict configurations, and counted exception baselines.
Run focused lint checks, fixture integrity, then the declared project gate.
- 2026-12-01T05:59:24Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-5fa86b72ae864cbfa92c30cec0ae8e32.md.
Strict configurations and gate steps added; C conversion warnings fixed explicitly. Fixture generator restored to preserve its MANIFEST hash; collecting remaining Rust and Python baseline exceptions.
Checker self-test passes with 79 counted exceptions and 64 Ruff pairs. Workspace tests running; strict Clippy is blocked by the protected edge-input test file, awaiting owner scope decision.
Self-tests now cover cfg_attr allows, missing reasons, suppression markers, baseline drift and extra Ruff keys. Shared dead-code expectations moved to 15 importing module declarations. Baseline total: 93 exceptions; Ruff: 64 file/code pairs.
Final verification: checker/self-tests, allowed-target strict Clippy, workspace/no_std tests, C sanitizers, documentation, validation report, microcontroller build and 6212 bit-equal WebAssembly fixture replays pass. Full gate fails only on 11 Clippy errors in protected tests/edge_inputs.rs; owner decision recorded in NEEDS_OWNER.json. Baseline total for commit message: 93 exceptions (64 Ruff file/code pairs separately). Cargo.lock, fixtures, generator and protected test file match the base.
