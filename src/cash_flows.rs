//! Net present value, internal rate of return and modified internal rate of return of a cash flow series.
//!
//! Status: planned. Row `NPV-IRR-AND-MIRR` writes this module, its test file `tests/cash_flows.rs`,
//! and sets `status: implemented` in the spec files named below. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn npv<T: Float>(rate: T, values: &[T]) -> Result<T, Error>
//! pub fn irr<T: Float>(values: &[T]) -> Result<T, Error>
//! pub fn mirr<T: Float>(values: &[T], finance_rate: T, reinvest_rate: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | numpy-financial |
//! |---|---|---|
//! | `npv` | `spec/npv.yaml` | `npv` |
//! | `irr` | `spec/irr.yaml` | `irr` |
//! | `mirr` | `spec/mirr.yaml` | `mirr` |
//!
//! Each function checks its inputs first with the helpers of `crate::input` (input rules
//! I1 to I7 of `PLAN.md`), computes the formula of its spec with the operations of
//! `crate::Float` (libm; the stable forms `ln_1p` and `exp_m1` where the spec names them),
//! allocates nothing, and returns `crate::input::value(v)` for a float result.
//! `rate` and `irr` find their root with `crate::solver::nearest_root` (seed; do not edit it).
