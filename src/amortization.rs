//! A loan amortization schedule as an iterator with no allocation, and its totals.
//!
//! Status: planned. Row `AMORTIZATION-SCHEDULE` writes this module, its test file `tests/amortization.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub struct Period<T> { pub number: u32, pub payment: T, pub interest: T, pub principal: T, pub balance: T }
//! pub struct Schedule<T> { /* private fields */ }
//! impl<T: Float> Iterator for Schedule<T> { type Item = Period<T>; /* next */ }
//! pub fn schedule<T: Float>(rate: T, nper: u32, principal: T) -> Result<Schedule<T>, Error>
//! pub fn balance_after<T: Float>(rate: T, nper: u32, principal: T, k: u32) -> Result<T, Error>
//! pub fn total_interest<T: Float>(rate: T, nper: u32, principal: T) -> Result<T, Error>
//! pub fn total_paid<T: Float>(rate: T, nper: u32, principal: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `schedule` | `spec/schedule.yaml` | none |
//! | `balance_after` | `spec/balance_after.yaml` | none |
//! | `total_interest` | `spec/total_interest.yaml` | none |
//! | `total_paid` | `spec/total_paid.yaml` | none |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
