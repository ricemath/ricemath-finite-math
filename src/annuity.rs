//! Annuities (ordinary and due), the growing annuity, perpetuities and the sinking fund payment (textbook sign convention: amounts are positive).
//!
//! Status: planned. Row `ANNUITIES-AND-PERPETUITIES` writes this module, its test file `tests/annuity.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn annuity_pv<T: Float>(rate: T, nper: T, payment: T, when: When) -> Result<T, Error>
//! pub fn annuity_fv<T: Float>(rate: T, nper: T, payment: T, when: When) -> Result<T, Error>
//! pub fn growing_annuity_pv<T: Float>(rate: T, growth: T, nper: T, payment: T) -> Result<T, Error>
//! pub fn perpetuity<T: Float>(rate: T, payment: T, when: When) -> Result<T, Error>
//! pub fn growing_perpetuity<T: Float>(rate: T, growth: T, payment: T) -> Result<T, Error>
//! pub fn sinking_fund_payment<T: Float>(rate: T, nper: T, future_value: T, when: When) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `annuity_pv` | `spec/annuity_pv.yaml` | none |
//! | `annuity_fv` | `spec/annuity_fv.yaml` | none |
//! | `growing_annuity_pv` | `spec/growing_annuity_pv.yaml` | none |
//! | `perpetuity` | `spec/perpetuity.yaml` | none |
//! | `growing_perpetuity` | `spec/growing_perpetuity.yaml` | none |
//! | `sinking_fund_payment` | `spec/sinking_fund_payment.yaml` | none |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
