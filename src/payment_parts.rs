//! The interest part and the principal part of payment `per`.
//!
//! Status: planned. Row `INTEREST-AND-PRINCIPAL-PARTS` writes this module, its test file `tests/payment_parts.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn ipmt<T: Float>(rate: T, per: u32, nper: T, pv: T, fv: T, when: When) -> Result<T, Error>
//! pub fn ppmt<T: Float>(rate: T, per: u32, nper: T, pv: T, fv: T, when: When) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `ipmt` | `spec/ipmt.yaml` | `ipmt` |
//! | `ppmt` | `spec/ppmt.yaml` | `ppmt` |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
