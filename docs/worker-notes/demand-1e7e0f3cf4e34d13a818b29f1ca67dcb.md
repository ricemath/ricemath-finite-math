I will inspect the Perl API and language coverage rules for the eight assigned names.
I will reuse existing Perl names where they already implement the C API operations.
I will add any missing implementation and replay checks within the assigned paths.
I will regenerate the Perl gap report and run focused checks; the factory runs the full gate.
The existing Perl coverage test and docs already exclude the four combined records and floating LP; errors use exception classes. I will register those reasons centrally and add a consistency test before updating the gap list.
The new consistency checks first failed for all eight absent coverage rows. The rows now preserve existing Perl exclusions, all 12 coverage checks pass, and the generated gap report removes exactly the eight assigned names. Next I will run the Perl suite and distribution checks.
All 18 Perl test files passed (8,853 tests, 25 seconds), including exact LP replay. Syntax, severity-3 perlcritic, perltidy and diff checks passed; base comparison confirms 168 to 160 gaps with exactly eight removals and no additions. Next is standalone tarball test execution.
Finished: standalone Perl tarball distcheck, dist and unpacked make -j 2 test passed (8,451 tests); repository-only coverage safely skips outside the checkout. All eight differences are documented and checked, no implementation is duplicated, and the full gate remains for the factory as instructed.
