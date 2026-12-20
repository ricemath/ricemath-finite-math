Release metadata is still at 0.1.1 on the assigned base; the task is not already done.
Apply only the listed 0.1.2 metadata, release notes and matching test/gate expectations.
Remove the root publishing guard while preserving guards in binding manifests.
First run the requested README assertion as a failing test, then run focused checks and the repository gate.
The new README release assertion failed on 0.1.1 as expected; all listed source texts matched and the exact release edits are now applied. Running the focused README suite and declared gate next.
