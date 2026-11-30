//! Depreciation for teaching: straight line, declining balance, double declining balance and sum of the years' digits.
//!
//! Status: planned. Row `DEPRECIATION` writes this module, its test file `tests/depreciation.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn straight_line<T: Float>(cost: T, salvage: T, life: u32) -> Result<T, Error>
//! pub fn declining_balance<T: Float>(cost: T, salvage: T, life: u32, period: u32) -> Result<T, Error>
//! pub fn double_declining_balance<T: Float>(cost: T, salvage: T, life: u32, period: u32) -> Result<T, Error>
//! pub fn sum_of_years_digits<T: Float>(cost: T, salvage: T, life: u32, period: u32) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `straight_line` | `spec/straight_line.yaml` | none |
//! | `declining_balance` | `spec/declining_balance.yaml` | none |
//! | `double_declining_balance` | `spec/double_declining_balance.yaml` | none |
//! | `sum_of_years_digits` | `spec/sum_of_years_digits.yaml` | none |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
