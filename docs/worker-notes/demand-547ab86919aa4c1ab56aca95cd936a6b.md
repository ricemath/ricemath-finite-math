# Notes: FINITEMATH-GO-8
Plan: add docs/go.md, go/example_test.go, go/docs_test.go, one README paragraph (task steps 1-6).
Why: user document for the pure Go package, kept equal to checked examples.
- start: reading go/*.go, the C and wasm docs, README, lib.rs crate doc.
- `go test` and `tools/gate.sh` both stopped at "requires approval": NOT run, not retried.
- wrote the four files; the example outputs were worked out by hand and are unverified.
- last: commit. Next person: run tools/gate.sh and fix any output line that differs.
