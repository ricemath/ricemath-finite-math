//! Determinant, the solution of a linear system and the inverse, by elimination with partial pivoting.
//!
//! Status: planned. Row `LINEAR-SYSTEMS-DETERMINANT-SOLVE-INVERSE` writes this module, its test file `tests/linsys.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn determinant<T: Float>(n: usize, a: &[T], work: &mut [T]) -> Result<T, Error>
//! pub fn solve<T: Float>(n: usize, a: &[T], b: &[T], x: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn inverse<T: Float>(n: usize, a: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `determinant` | `spec/determinant.yaml` | none |
//! | `solve` | `spec/solve.yaml` | none |
//! | `inverse` | `spec/inverse.yaml` | none |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
