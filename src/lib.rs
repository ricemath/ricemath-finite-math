//! Finite mathematics for business and teaching, for `f32` and `f64`: the time value of money
//! with the sign rule and the `when` rule of numpy-financial, interest and annuities,
//! amortization, depreciation, small matrices and Markov chains.
//!
//! This is a floating-point library. It has no decimal money type: a result is a binary float,
//! and the rounding of an amount to a currency unit (a cent) is the work of the caller.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`tvm`] ([`fv()`], [`pv()`], [`pmt()`]) is written. Each other module
//! holds the description of the functions that a row writes; the functions are called by
//! their module path, for example `ricemath_finite_math::tvm::fv`.
//!
//! All functions and the amortization types are available at the crate root.
//!
//! ```
//! use ricemath_finite_math::{fv, rate, ipmt, irr, effective_rate, annuity_pv,
//!     schedule, Period, declining_balance, solve, stationary_distribution,
//!     absorption_probabilities};
//! ```
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a matrix
//! function writes into caller slices. All transcendental math goes through `libm`, so
//! results are the same bits on every platform.
//!
//! ```
//! use ricemath_finite_math::{When, fv, pmt};
//! // Save 100 now and 100 a month for 10 years at 5 % a year (numpy-financial example).
//! let v = fv(0.05_f64 / 12.0, 120.0, -100.0, -100.0, When::End).unwrap();
//! assert!((v - 15692.92889433575).abs() < 1e-9);
//! // A loan of that amount (received: positive) is paid back with negative payments.
//! let p = pmt(0.05_f64 / 12.0, 120.0, v, 0.0, When::End).unwrap();
//! assert!(p < 0.0);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod float;
mod input;
mod solver;

pub mod absorbing;
pub mod amortization;
pub mod annuity;
pub mod cash_flows;
pub mod depreciation;
pub mod interest;
pub mod linsys;
pub mod markov;
pub mod matrix;
pub mod payment_parts;
pub mod periods_rate;
pub mod tvm;

pub use float::Float;
pub use input::{Error, When};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use tvm::{fv, pmt, pv};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
