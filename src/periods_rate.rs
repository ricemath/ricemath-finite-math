//! The number of periods and the rate per period of the time-value equation.
//!
//! Status: planned. Row `NPER-AND-RATE` writes this module, its test file `tests/periods_rate.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn nper<T: Float>(rate: T, pmt: T, pv: T, fv: T, when: When) -> Result<T, Error>
//! pub fn rate<T: Float>(nper: T, pmt: T, pv: T, fv: T, when: When) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `nper` | `spec/nper.yaml` | `nper` |
//! | `rate` | `spec/rate.yaml` | `rate` |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
//! `rate` and `irr` find their root with `crate::solver::nearest_root` (seed; do not edit it).
