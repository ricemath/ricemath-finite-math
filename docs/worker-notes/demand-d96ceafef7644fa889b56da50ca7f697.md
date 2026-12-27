Plan: edit .github/workflows/ci.yml to run gate in pinned image with fetch-depth 0 and safe.directory; trim gate-setup.sh to cargo fetch only; update gate-prerequisites.mjs cases; then run node --test and tools/gate.sh.
ci.yml and gate-setup.sh rewritten; next: release-ci gate job, gate-prerequisites.mjs cases
node tests run
