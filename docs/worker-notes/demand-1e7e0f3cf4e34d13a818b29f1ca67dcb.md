I will inspect the Perl API and language coverage rules for the eight assigned names.
I will reuse existing Perl names where they already implement the C API operations.
I will add any missing implementation and replay checks within the assigned paths.
I will regenerate the Perl gap report and run focused checks; the factory runs the full gate.
The existing Perl coverage test and docs already exclude the four combined records and floating LP; errors use exception classes. I will register those reasons centrally and add a consistency test before updating the gap list.
The new consistency checks first failed for all eight absent coverage rows. The rows now preserve existing Perl exclusions, all 12 coverage checks pass, and the generated gap report removes exactly the eight assigned names. Next I will run the Perl suite and distribution checks.
