I will inspect the existing Perl periods/rate, TVM and payment-parts ports and their fixture replay tests.
I will preserve the repository formulas, error classes and task scope, and first establish a focused test baseline.
I will correct missing behavior, run the declared gate, and record the replay count and any remaining blocker.
The existing seven-function replay passes 4,788 rows (2,406 f64 and 2,382 f32), 5,173 assertions; the full gate is running.
Focused Perl lint passes. All seven C exports already exist in both precisions, and the POD gate already checks diagnostic markers correctly. Checking the full Perl suite and repository gate next.
The complete Perl suite passes 7,320 assertions in six seconds. Applied the task's exact-fix exception so the Python Ruff gate uses its configured ignores; the configured lint already passes.
