//! Simple, compound and continuous interest, effective and nominal annual rates, and the time to reach a multiple.
//!
//! Status: planned. Row `INTEREST-AND-RATE-CONVERSIONS` writes this module, its test file `tests/interest.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn simple_interest<T: Float>(principal: T, rate: T, time: T) -> Result<T, Error>
//! pub fn compound_amount<T: Float>(principal: T, annual_rate: T, periods_per_year: u32, years: T) -> Result<T, Error>
//! pub fn continuous_amount<T: Float>(principal: T, annual_rate: T, years: T) -> Result<T, Error>
//! pub fn effective_rate<T: Float>(nominal_rate: T, periods_per_year: u32) -> Result<T, Error>
//! pub fn nominal_rate<T: Float>(effective_rate: T, periods_per_year: u32) -> Result<T, Error>
//! pub fn time_to_multiple<T: Float>(rate: T, multiple: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `simple_interest` | `spec/simple_interest.yaml` | none |
//! | `compound_amount` | `spec/compound_amount.yaml` | none |
//! | `continuous_amount` | `spec/continuous_amount.yaml` | none |
//! | `effective_rate` | `spec/effective_rate.yaml` | none |
//! | `nominal_rate` | `spec/nominal_rate.yaml` | none |
//! | `time_to_multiple` | `spec/time_to_multiple.yaml` | none |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
