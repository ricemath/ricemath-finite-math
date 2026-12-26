# Worker notes demand-923eca6ef2fc4a29acee232aea322803
Plan: replace the 'on: [push, pull_request]' line in .github/workflows/ci.yml with the exact text from the task.
Find any present test/script that reads the old line; update it (no new test).
Add one CHANGELOG.md line below Unreleased. Run only focused checks, not the full gate.
Edited ci.yml, gate-prerequisites.mjs assertion, CHANGELOG; node test 64/64 pass. Committing.
