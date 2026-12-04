# FINITEMATH-OWNER-FIX-CI-RUNS-THE-GATE-SCRIPT

Make CI run tools/gate.sh with hard failures for missing tools and Rust targets (no SKIPPED), and pin workflow actions by full commit hash.

Plan: read tools/gate.sh and .github/workflows, add fail/require_tool/require_target plus the prerequisite block, drop skip paths in the named steps, add gate-prerequisites.mjs and gate-setup.sh, pin release-ci.yml, then run the prerequisite tests and the gate.
Read gate.sh (33 SKIPPED paths), release-ci.yml (unpinned uses:), and the uncertain pilot commit d0e581c8. miss_hit on this box is 0.9.44. Next: write the four files.
- 2026-12-04T17:43:41Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:44:42Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:45:43Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:46:43Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:47:43Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:48:45Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:49:45Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:50:46Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:51:47Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:52:47Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
- 2026-12-04T17:53:48Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: docs/worker-notes/demand-4a3aef6f7daa4cf6a63b1d92f6de9900.md.
