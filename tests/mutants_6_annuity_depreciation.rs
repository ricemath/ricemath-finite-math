//! Observable behavior at the three surviving comparison boundaries.
//!
//! When a payment exponent rounds to zero, the implementation uses the ratio
//! limit: a representable payment succeeds and an overflowing one is `NoValue`.
//! The depreciation comparison differs only at a tie between positive amounts,
//! where selecting either operand preserves the result and subsequent book value.
//! These equivalent mutations cannot be killed by an observable regression test.

use ricemath_finite_math::{
    Error, When, declining_balance, double_declining_balance, pmt, sinking_fund_payment,
    straight_line,
};

fn agree<T: PartialEq + core::fmt::Debug + Copy>(
    got: Result<T, Error>,
    want: T,
    no_value: Result<T, Error>,
    finite: fn(T) -> bool,
) {
    let expected = if finite(want) { Ok(want) } else { no_value };
    assert_eq!(got, expected);
}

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
                            let got = sinking_fund_payment(rate, nper, amount, when);
                            agree(got, amount / nper, expected, <$float>::is_finite);
                            for future in [0.0, -amount, amount] {
                                let got = pmt(rate, nper, amount, future, when);
                                let want = -(future + amount) / nper;
                                agree(got, want, expected, <$float>::is_finite);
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

fn close<T: Into<f64> + Copy>(got: T, want: T, tol: f64) -> bool {
    let (g, w) = (got.into(), want.into());
    (g - w).abs() <= tol * w.abs()
}

#[test]
fn positive_exponent_sinking_fund_avoids_target_times_rate_overflow() {
    // Given one end-of-period deposit, rate three and half the largest target,
    // when the deposit is requested, then it equals the target. Kills the
    // `src/annuity.rs` `x > 0` to `==` and `<` mutants: the negative-exponent
    // formula multiplies the target by the rate first and overflows.
    macro_rules! check {
        ($float:ty) => {{
            let target = <$float>::MAX / 2.0;
            let rate: $float = 3.0;
            let got = sinking_fund_payment(rate, 1.0, target, When::End).unwrap();
            assert!(close(got, target, 1e-5), "{got} {target}");
        }};
    }
    check!(f64);
    check!(f32);
}

#[test]
fn salvage_equal_to_cost_is_valid() {
    // Given salvage equal to cost, when straight-line depreciation is asked,
    // then the expense is zero. Kills `salvage > cost` to `>=` in check_asset.
    macro_rules! check {
        ($float:ty) => {{
            let zero: $float = 0.0;
            for cost in [1.0, 3.0, <$float>::MAX] {
                assert_eq!(straight_line(cost, cost, 4), Ok(zero));
            }
        }};
    }
    check!(f64);
    check!(f32);
}

#[test]
fn one_period_declining_balance_equals_cost_minus_salvage() {
    // Given life one, when period one is depreciated, then the expense is
    // cost minus salvage. Salvage one unit below cost three needs the ln_1p
    // branch (kills `salvage > cost / 2` to `==` and `/` to `*`); salvage of
    // one least subnormal with the largest cost needs ln(salvage) - ln(cost)
    // (kills `-` to `/`).
    macro_rules! check {
        ($float:ty) => {{
            let three: $float = 3.0;
            let below = <$float>::from_bits(three.to_bits() - 1);
            let tiny = <$float>::from_bits(1);
            for (cost, salvage) in [(three, below), (<$float>::MAX, tiny)] {
                let got = declining_balance(cost, salvage, 1, 1).unwrap();
                assert!(close(got, cost - salvage, 1e-4), "{got} {cost} {salvage}");
            }
        }};
    }
    check!(f64);
    check!(f32);
}
