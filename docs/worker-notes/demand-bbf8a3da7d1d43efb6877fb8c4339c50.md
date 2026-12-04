Implement the XLL user guide and checked harness example within the named task files.
Write the document check first and prove that the missing guide fails.
Check example drift, registered function coverage, and the full project gate.
Added the C document check before the guide; preparing the missing-document failure test.
Cross-build command needs explicit flags: the extracted gate variable was not usable; retrying with the declared flags.
Used explicit gate compiler flags and linked synchronization support required by the installed Rust target; the missing-document check is running.
- 2026-12-04T15:32:39Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: docs/worker-notes/demand-bbf8a3da7d1d43efb6877fb8c4339c50.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Guide and README bullet written. Wine cannot create its server directory under read-only /run/user/1001; full gate started.
Gate reached lint policy: avoided adding a lint exception and reduced main complexity. Wine now starts in a temporary filesystem namespace.
The first full gate passes shared lint and proceeds through existing tests; XLL clang-tidy requires including both C checks without increasing the harness exception baseline.
Wine example matches after supplying the compiler runtime DLL in ignored build output. Inlined unchanged replay definitions into harness to preserve the fixed single-exception baseline.
Shared gate tests are running. Focused mutation checks cover missing guide, changed example output and a missing registered function; the original guide is restored after each failure case.
Focused Wine checks pass in about two seconds each, including the expected failures and first-difference diagnostic. Clang-tidy, cppcheck and the unchanged 78-exception lint baseline pass.
- 2026-12-04T15:38:16Z launcher: no commit for 60 s; 580 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-bbf8a3da7d1d43efb6877fb8c4339c50.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
All focused document mutations pass under Wine. Gate stops at staticcheck cache outside the writable checkout; rerunning with build-local caches and a private Wine runtime mount. Raw git confirms README has exactly one added bullet.
Gate rerun uses local Go lint caches. A broad Wine runtime mount hid a process-launch socket, so the next namespace check mounts only the Wine directory.
A full-gate namespace prevents rustfmt spawning cargo metadata. Kept the gate unchanged and prepared an ignored build-output Wine launcher that mounts the runtime only for Wine.
Final scope check passes: only the four named files and required notes changed; C additions remain below 400 lines. Waiting for the complete gate with local caches.
Go lint now reports zero issues with local caches; the gate proceeds to race tests and benchmarks. No source changes remain.
- 2026-12-04T15:42:20Z launcher: no commit for 60 s; 824 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-bbf8a3da7d1d43efb6877fb8c4339c50.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Go race tests and benchmark smoke runs pass; the gate is cross-compiling the Go port. The source tree remains within scope.
Python ctypes tests (38) and Perl tests (2147) pass; the gate is building the existing PyO3 binding before the final language and XLL checks.
Full gate passes all source checks, language tests, XLL cross-build and XLL lint, then stops only at Wine runtime directory permissions. Final rerun uses the ignored Wine launcher and local caches.
The complete XLL harness passes under the local Wine launcher: 42 registrations, 42 UDFs, 3129 f64 replay rows, zero differences and zero failures. Final whole gate is running.
Final gate has reached XLL cross-build again after all language checks pass; corrected the guide wording to match the final harness inclusion.
Complete: tools/gate.sh exits 0 and ends GATE GREEN with build-local Go caches and the ignored Wine runtime launcher. All 3129 XLL replay rows match; document mutations fail as required; only the named files and required notes changed.
