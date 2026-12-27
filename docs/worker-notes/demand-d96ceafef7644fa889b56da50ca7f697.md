Plan: edit .github/workflows/ci.yml to run gate in pinned image with fetch-depth 0 and safe.directory; trim gate-setup.sh to cargo fetch only; update gate-prerequisites.mjs cases; then run node --test and tools/gate.sh.
ci.yml and gate-setup.sh rewritten; next: release-ci gate job, gate-prerequisites.mjs cases
node tests run
- 2026-12-27T19:39:53Z launcher: no commit for 60 s; 125 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release-ci.yml, docs/worker-notes/demand-d96ceafef7644fa889b56da50ca7f697.md.
- 2026-12-27T19:40:54Z launcher: no commit for 60 s; 186 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release-ci.yml, docs/worker-notes/demand-d96ceafef7644fa889b56da50ca7f697.md.
- 2026-12-27T19:41:57Z launcher: no commit for 61 s; 249 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release-ci.yml, docs/worker-notes/demand-d96ceafef7644fa889b56da50ca7f697.md.
