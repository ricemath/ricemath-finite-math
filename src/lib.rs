#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
//! Finite mathematics for business and teaching, for `f32` and `f64`: the time value of money
//! with the sign rule and the `when` rule of numpy-financial, interest and annuities,
//! amortization, depreciation, small matrices and Markov chains.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! This is a floating-point library. It has no decimal money type: a result is a binary float,
//! and the rounding of an amount to a currency unit (a cent) is the work of the caller.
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
mod number;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
mod solver;

pub mod absorbing;
pub mod amortization;
mod amortization_u;
pub mod annuity;
mod annuity_u;
pub mod batch;
pub mod bonds;
pub mod cash_flows;
pub mod dated;
pub mod daycount;
pub mod depreciation;
mod depreciation_u;
mod finance_u;
pub mod interest;
pub mod linsys;
pub mod markov;
pub mod matrix;
mod numeric_slope;
pub mod payment_parts;
pub mod periods_rate;
mod rest_u;
pub mod simplex;
pub mod tvm;
pub mod uncertain;
mod uncertain_core;
pub mod whole_task;

pub use float::Float;
pub use input::{Error, When};
pub use number::{ExactNumber, Fraction};

// Public functions and amortization types are also available at the crate root.
pub use absorbing::{absorption_probabilities, expected_steps, fundamental_matrix};
pub use amortization::{Period, Schedule, balance_after, schedule, total_interest, total_paid};
pub use annuity::{
    annuity_fv, annuity_pv, growing_annuity_pv, growing_perpetuity, perpetuity,
    sinking_fund_payment,
};
pub use cash_flows::{irr, mirr, npv};
pub use depreciation::{
    declining_balance, double_declining_balance, straight_line, sum_of_years_digits,
};
pub use interest::{
    compound_amount, continuous_amount, effective_rate, nominal_rate, simple_interest,
    time_to_multiple,
};
pub use linsys::{determinant, inverse, solve};
pub use markov::{distribution_after, is_row_stochastic, stationary_distribution};
pub use matrix::{add, multiply, power};
pub use payment_parts::{ipmt, ppmt};
pub use periods_rate::{nper, rate};
pub use tvm::{fv, pmt, pv};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
