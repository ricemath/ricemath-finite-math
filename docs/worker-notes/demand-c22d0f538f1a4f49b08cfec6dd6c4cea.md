I will inspect the release workflow and C test inventory check, then fix the reported Clippy issue and validate the focused C tests and lint.
The work is scoped to the C platform workflow audit and its test; the task run is offline, so the workflow itself cannot be launched here.
I will preserve the workflow test coverage intent and avoid running the full gate because the task budget explicitly excludes it.
The focused source review found the test inventory check and confirmed the release-ci workflow already has platform test steps. I changed the extension filter to `Path::extension`; next I will run the C package tests and Clippy with an isolated target directory.
The isolated release test suite passed all C API and workflow tests; Clippy passed with warnings denied. The remaining work is a final diff review and summary; the GitHub workflow could not be started because this task run is offline.
Final review: only the extension check and the required worker notes are changed; no workflow execution was attempted. Focused validation is complete.
