//! Absorbing Markov chains in canonical form: the fundamental matrix, the expected steps to absorption and the absorption probabilities.
//!
//! Status: planned. Row `MARKOV-ABSORBING-CHAINS` writes this module, its test file `tests/absorbing.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn fundamental_matrix<T: Float>(t: usize, q: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn expected_steps<T: Float>(t: usize, q: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn absorption_probabilities<T: Float>(t: usize, a: usize, q: &[T], r: &[T], out: &mut [T], work: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `fundamental_matrix` | `spec/fundamental_matrix.yaml` | none |
//! | `expected_steps` | `spec/expected_steps.yaml` | none |
//! | `absorption_probabilities` | `spec/absorption_probabilities.yaml` | none |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
//! The functions may call `crate::linsys` and `crate::matrix` (written by their rows).
