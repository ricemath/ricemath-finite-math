# FINITEMATH-OWNER-FIX-CI-RUNS-THE-GATE-SCRIPT

Make CI run tools/gate.sh with hard failures for missing tools and Rust targets (no SKIPPED), and pin workflow actions by full commit hash.

Plan: read tools/gate.sh and .github/workflows, add fail/require_tool/require_target plus the prerequisite block, drop skip paths in the named steps, add gate-prerequisites.mjs and gate-setup.sh, pin release-ci.yml, then run the prerequisite tests and the gate.
