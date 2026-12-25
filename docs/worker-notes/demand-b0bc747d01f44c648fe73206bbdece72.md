Start: fix check_lints exception count in wasm/src/lib.rs (2 != baseline 0).
Removed 2 lint exceptions in wasm/src/lib.rs (bit-based int read, split-half f64). clippy, wasm tests, check_lints ok.
