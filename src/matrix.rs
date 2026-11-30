//! Small matrices in row order in caller slices: add, multiply, power by repeated squaring.
//!
//! Status: planned. Row `MATRIX-ADD-MULTIPLY-POWER` writes this module, its test file `tests/matrix.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn add<T: Float>(rows: usize, cols: usize, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn multiply<T: Float>(m: usize, k: usize, p: usize, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn power<T: Float>(n: usize, a: &[T], e: u32, out: &mut [T], work: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `add` | `spec/add.yaml` | none |
//! | `multiply` | `spec/multiply.yaml` | none |
//! | `power` | `spec/power.yaml` | none |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
