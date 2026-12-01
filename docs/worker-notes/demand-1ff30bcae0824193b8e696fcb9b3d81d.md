Implement the Go amortization API and fixture replays in the two assigned Go files.
Read the Rust formulas and existing Go validation/replay helpers before writing tests.
Run the tests without the implementation first, then implement the stable closed forms.
Run the focused race tests and project gate; leave changes on disk for the launcher.
Read Rust amortization and test requirements; the CodeGraph index has no symbols, so named files are read directly. Next: add fixture and iterator tests before implementation.
Tests written first. Initial run hit the read-only default Go cache; rerunning with GOCACHE under /tmp before implementing.
Implemented Schedule, closed-form balances and totals. Focused race tests are running; fixtures, iterator lifecycle, principal sums, examples and allocation checks are covered.
Focused race tests passed for both float types: all 210 fixture rows and iterator properties passed. Running formatting, lint and the full repository gate.
Split the fixture property helper and renamed a shadowed builtin after lint feedback. First gate run passed Rust tests but used an incompatible external Cargo target path; rerunning the unchanged gate with its normal target directory.
Lint now reports zero issues and the focused race tests pass again, including the explicit twelve-payment criterion. Full gate is progressing through Rust, C and Go checks.
Gate passed Rust, no_std, C, WebAssembly and Go formatting, then staticcheck hit its read-only default cache. Rerun with XDG_CACHE_HOME under /tmp as well as writable Go/lint caches.
Complete: full tools/gate.sh exited 0 with GATE GREEN; all Go race tests, lint, formatting and five cross builds passed. Only the two assigned Go files and required worker notes were added; launcher handles commits.
