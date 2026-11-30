# WebAssembly module

The unpublished `wasm/` workspace member provides a plain C ABI without wasm-bindgen or host imports.
One instance is for one thread. A Rust panic traps the instance and JavaScript receives a
`WebAssembly.RuntimeError`. The module allocates its argument and result lists; the core allocates nothing.

| Part | Work | Status |
|---|---|---|
| 1 | Crate, numbered calls, 29 scalar functions | done |
| 2 | 13 array functions | pending |
| 3 | JavaScript wrapper | pending |
| 4 | Gate types check and fixture replay with equal bits | pending |
| 5 | Extended documentation and example | pending |

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-finite-math-wasm`.
Output: `target/wasm32-unknown-unknown/release/ricemath_finite_math_wasm.wasm`.
Check imports: `node -e 'const fs=require("fs"); console.log(WebAssembly.Module.imports(new WebAssembly.Module(fs.readFileSync("target/wasm32-unknown-unknown/release/ricemath_finite_math_wasm.wasm"))))'` prints `[]`.

All exports start with `rm_finite_wasm_`. Call `args(count)` and write `count` little-endian f64 values
at its returned byte offset in exported `memory`; this address lasts until the next `args` call.
Call `call(function, when)` for f64 or `call_f32(function, when)` to round float inputs and compute in f32.
Read f64 results with `result_ptr()` and `result_len()`; they last until the next computation call.
Recreate JavaScript memory views after any export that may grow memory. A widened f32 result is exact.
`function_count()` returns 42; `function_name(id)` returns a nul-terminated name or zero for an unknown ID.
The order is `FUNCTION_NAMES` in `wasm/src/lib.rs`, matching `FUNCTIONS` in `tests/fixtures.rs`.
IDs 0–21 and 23–29 work; 22 and 30–41 return bad_call until part 2. Fixed arities and argument order
match the fixture replay closures. npv takes rate then values; irr takes all values; mirr takes finance rate,
reinvestment rate, then values. Integer arguments must be whole f64 values in 0..=4294967295, even in f32 mode.
Timing is 0 (end) or 1 (begin) where used, and ignored otherwise. Malformed calls return 100 (`bad_call`).
Core statuses 0–8 retain the C ABI meanings; `status_name(code)` and `version()` return static C strings.
`error_ptr()` addresses the last call record: 128 bytes, expected u64 at 0, found u64 at 8, status i32 at 16,
name[28] at 20, reason[80] at 48. Strings are nul-terminated. Errors clear results; success zeroes the record.
