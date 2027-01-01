//! Regression tests for overflow in uncertainty variance accumulation.

use ricemath_finite_math::interest::simple_interest_propagate;

#[test]
fn overflowed_zero_deviation_term_does_not_erase_finite_uncertainty() {
    let p = simple_interest_propagate([1e200_f64, 1e-200, 1.0], [0.0, 0.0, 1.0], None).unwrap();
    assert_eq!(p.output.std_dev, 1.0);
}

#[test]
fn overflowed_correlated_terms_are_scaled_before_cancellation() {
    let corr = [[1.0, 0.0, 0.0], [0.0, 1.0, -0.5], [0.0, -0.5, 1.0]];
    let p = simple_interest_propagate([1e200_f64, 1.0, 1.0], [0.0, 1.0, 1.0], Some(&corr)).unwrap();
    assert!((p.output.std_dev / 1e200 - 1.0).abs() < 1e-15);
}

#[test]
fn ordinary_uncertainty_keeps_its_result() {
    let p = simple_interest_propagate([100.0_f64, 0.05, 2.0], [1.0, 0.01, 0.0], None).unwrap();
    let expected = libm::sqrt(4.01);
    assert_eq!(p.output.std_dev.to_bits(), expected.to_bits());
}
