//! Markov chains: the row-stochastic check, the distribution after n steps and the stationary distribution.
//!
//! Status: planned. Row `MARKOV-REGULAR-CHAINS` writes this module, its test file `tests/markov.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn is_row_stochastic<T: Float>(n: usize, p: &[T], tol: T) -> Result<bool, Error>
//! pub fn distribution_after<T: Float>(n: usize, p: &[T], start: &[T], steps: u32, out: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn stationary_distribution<T: Float>(n: usize, p: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `is_row_stochastic` | `spec/is_row_stochastic.yaml` | none |
//! | `distribution_after` | `spec/distribution_after.yaml` | none |
//! | `stationary_distribution` | `spec/stationary_distribution.yaml` | none |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
//! The functions may call `crate::linsys` and `crate::matrix` (written by their rows).
