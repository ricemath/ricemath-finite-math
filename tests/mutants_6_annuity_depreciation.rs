//! Observable behavior at the three surviving comparison boundaries.
//!
//! The payment comparisons differ only when the exponent rounds to zero:
//! both branches then have a zero denominator, so neither has a finite value.
//! The depreciation comparison differs only at a tie between positive amounts,
//! where selecting either operand preserves the result and subsequent book value.
//! These equivalent mutations cannot be killed by an observable regression test.

use ricemath_finite_math::{Error, When, double_declining_balance, pmt, sinking_fund_payment};

#[test]
fn underflowed_payment_exponents_return_finite_or_no_value() {
    // Given nonzero rates and positive periods whose product rounds to signed
    // zero, when either payment is requested, then a finite payment succeeds
    // and a genuinely nonfinite one is NoValue.
    // The least subnormal times one quarter rounds to zero in either format.
    macro_rules! check {
        ($float:ty) => {{
            let tiny = <$float>::from_bits(1);
            let expected = Err(Error::NoValue {
                reason: "the formula gives no finite value for these inputs",
            });
            for rate in [tiny, -tiny] {
                for nper in [tiny, 0.25] {
                    for amount in [0.0, -0.0, tiny, -tiny, 1.0, -1.0, <$float>::MAX] {
                        for when in [When::End, When::Begin] {
                            // The limit of rate / expm1(nper * rate) is 1 / nper
                            // and 1 + rate * w rounds to one, so a finite
                            // quotient succeeds and an overflow keeps NoValue.
                            let want = amount / nper;
                            let got = sinking_fund_payment(rate, nper, amount, when);
                            if want.is_finite() {
                                assert_eq!(got.unwrap().to_bits(), want.to_bits());
                            } else {
                                assert_eq!(got, expected);
                            }
                            for future in [0.0, -amount, amount] {
                                let want = -(future + amount) / nper;
                                let got = pmt(rate, nper, amount, future, when);
                                if want.is_finite() {
                                    assert_eq!(got.unwrap().to_bits(), want.to_bits());
                                } else {
                                    assert_eq!(got, expected);
                                }
                            }
                        }
                    }
                }
            }
        }};
    }
    check!(f64);
    check!(f32);
}

#[test]
fn nonzero_subnormal_exponents_keep_exact_payment_bits() {
    // Given one period and a least-subnormal rate, when a unit
    // target is funded, then one deposit has exactly that amount and sign.
    // With no future value a unit loan requires its negation.
    macro_rules! check {
        ($float:ty) => {{
            let tiny = <$float>::from_bits(1);
            for rate in [tiny, -tiny] {
                for amount in [1.0, -1.0] {
                    for when in [When::End, When::Begin] {
                        assert_eq!(
                            sinking_fund_payment(rate, 1.0, amount, when)
                                .unwrap()
                                .to_bits(),
                            amount.to_bits()
                        );
                        assert_eq!(
                            pmt(rate, 1.0, amount, 0.0, when).unwrap().to_bits(),
                            (-amount).to_bits()
                        );
                    }
                }
            }
        }};
    }
    check!(f64);
    check!(f32);
}

#[test]
fn equal_depreciation_candidate_and_cap_preserve_exact_bits() {
    // Given cost eight, salvage four and life four, when period one is
    // depreciated, then the expense is exactly four; later expenses are zero.
    // Include a subnormal tie: four least units at half rate lose two units.
    macro_rules! check {
        ($float:ty) => {{
            for (cost, salvage, expense) in [
                (8.0, 4.0, 4.0),
                (
                    <$float>::from_bits(4),
                    <$float>::from_bits(2),
                    <$float>::from_bits(2),
                ),
            ] {
                assert_eq!(
                    double_declining_balance(cost, salvage, 4, 1)
                        .unwrap()
                        .to_bits(),
                    expense.to_bits()
                );
                for period in 2..=4 {
                    assert_eq!(
                        double_declining_balance(cost, salvage, 4, period)
                            .unwrap()
                            .to_bits(),
                        <$float>::from_bits(0).to_bits()
                    );
                }
            }
        }};
    }
    check!(f64);
    check!(f32);
}
