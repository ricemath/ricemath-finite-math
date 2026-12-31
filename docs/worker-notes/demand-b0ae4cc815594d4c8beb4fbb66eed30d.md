I will migrate the shared language gap list into one file per language without changing its pairs.
I will preserve strict validation and shrinking-only writes, and prove independent changes merge cleanly.
I will update conflict recovery guidance and run focused checks; the factory runs the full gate.
The new storage test failed against the old writer as expected. Implemented per-language reads and shrinking-only writes; migrated the current list with exact pair-set comparison. Next: focused tests and documentation.
