I will migrate the shared language gap list into one file per language without changing its pairs.
I will preserve strict validation and shrinking-only writes, and prove independent changes merge cleanly.
I will update conflict recovery guidance and run focused checks; the factory runs the full gate.
The new storage test failed against the old writer as expected. Implemented per-language reads and shrinking-only writes; migrated the current list with exact pair-set comparison. Next: focused tests and documentation.
Focused self-tests and the repository language check pass (229 header functions, 13 languages); the migration preserved 1,446 pairs in 12 files. Lint found formatting and test-helper issues, which I corrected without exceptions. Documentation now gives base-first conflict recovery.
All relevant gate steps pass: language checker and self-tests, parts consistency, lint standard, pages, user text, and Ruff. Rechecked migration against the pinned base: exactly 1,446 pairs. Added coverage that a source regression stays an error and documented exceptions still work.
The Git display shim truncated the old list during the final base comparison; a read-only system Git invocation returned the whole blob and confirmed exactly 1,446 matching pairs. Focused checks pass; the full gate and C exports step remain for the factory (no built shared library here).
