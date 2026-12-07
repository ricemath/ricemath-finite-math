//! Exact cash-flow and boundary regressions for mutation testing.
use ricemath_finite_math::{Error, When};
use ricemath_finite_math::{amortization::*, annuity::sinking_fund_payment};
use ricemath_finite_math::{cash_flows::*, depreciation::*, linsys::*, matrix::power};
use ricemath_finite_math::{payment_parts::*, tvm};

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 8.0 * f64::EPSILON * expected.abs(),
        "{actual:?} != {expected:?}"
    );
}

#[test]
fn negative_rate_loan_closes_with_exact_payments() {
    // A balance of 14 halves to 7, pays 1, halves to 3, pays 1,
    // then halves to 1 and pays the final 1.
    let rows: Vec<_> = schedule(-0.5_f64, 3, 14.0).unwrap().collect();
    for (row, expected) in rows.iter().zip([6.0, 2.0, 0.0]) {
        close(row.payment, 1.0);
        if expected == 0.0 {
            assert_eq!(row.balance.to_bits(), 0.0_f64.to_bits());
        } else {
            close(row.balance, expected);
        }
    }
    close(balance_after(-0.5, 3, 14.0, 1).unwrap(), 6.0);
    close(balance_after(-0.5, 3, 14.0, 2).unwrap(), 2.0);
    close(total_paid(-0.5, 3, 14.0).unwrap(), 3.0);
    close(total_interest(-0.5, 3, 14.0).unwrap(), -11.0);
    assert_eq!(balance_after(-0.5, 3, 14.0, 0), Ok(14.0));
    assert_eq!(schedule(0.0, 2, 8.0).unwrap().last().unwrap().payment, 4.0);
}

#[test]
fn large_positive_rates_use_finite_scaled_balances() {
    // At a doubling rate over 2048 periods, the early balance and payment
    // round to the principal although the unscaled growth overflows.
    let mut loan = schedule(1.0_f64, 2048, 8.0).unwrap();
    let first = loan.next().unwrap();
    assert_eq!(first.payment, 8.0);
    assert_eq!(first.balance, 8.0);
    assert_eq!(balance_after(1.0, 2048, 8.0, 1), Ok(8.0));
    assert_eq!(ipmt(1.0, 2, 2048.0, 8.0, 0.0, When::End), Ok(-8.0));
    assert_eq!(ppmt(1.0, 2048, 2048.0, 8.0, 0.0, When::End), Ok(-4.0));
    assert_eq!(balance_after(-0.5, 2048, 8.0, 1), Ok(4.0));
    assert_eq!(ipmt(-0.5, 2, 2048.0, 8.0, 0.0, When::End), Ok(2.0));
    assert_eq!(ppmt(-0.5, 1, 2048.0, 8.0, 0.0, When::End), Ok(-4.0));
    assert_eq!(sinking_fund_payment(-0.5, 2048.0, 8.0, When::End), Ok(4.0));
    assert_eq!(
        sinking_fund_payment(2.0_f64, 2048.0, f64::MAX, When::End),
        Ok(0.0)
    );
    // Last principal payment: two thirds of a 3-unit, two-period loan.
    close(ppmt(1.0, 2, 2.0, 3.0, 0.0, When::End).unwrap(), -2.0);
    assert!(matches!(
        schedule(2.0, 1, f64::MAX),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn negative_rate_payment_parts_and_due_interest() {
    close(ipmt(-0.5_f64, 2, 3.0, 14.0, 0.0, When::End).unwrap(), 3.0);
    close(ppmt(-0.5_f64, 2, 3.0, 14.0, 0.0, When::End).unwrap(), -4.0);
    // Due payments of 1: 14 -> 13 -> 6.5 -> 5.5 -> 2.75 -> 1.75 -> 0.875.
    close(
        ipmt(-0.5_f64, 2, 3.0, 14.0, -0.875, When::Begin).unwrap(),
        6.5,
    );
    close(
        sinking_fund_payment(-0.5_f64, 3.0, 7.0, When::End).unwrap(),
        4.0,
    );
    assert_eq!(
        sinking_fund_payment(1.0_f64, 2048.0, 8.0, When::End),
        Ok(0.0)
    );
}

#[test]
fn compensated_cash_flows_retain_small_receipts() {
    let big = 2.0_f64.powi(54);
    for values in [[big, 1.0, -big], [1.0, big, -big], [big, -big, 1.0]] {
        assert_eq!(npv(0.0, &values), Ok(1.0));
    }
    assert_eq!(npv(0.0_f32, &[16_777_216.0, 1.0, -16_777_216.0]), Ok(1.0));
}

#[test]
fn zero_cash_flows_do_not_supply_either_sign() {
    for values in [[0.0_f64, 1.0], [-1.0, 0.0], [-0.0, 0.0]] {
        assert!(matches!(irr(&values), Err(Error::NoSolution { .. })));
        assert!(matches!(
            mirr(&values, 0.0, 0.0),
            Err(Error::NoSolution { .. })
        ));
    }
    assert_eq!(mirr(&[-1.0_f64, 0.0, 1.0], 0.0, 0.0), Ok(0.0));
}

#[test]
fn depreciation_at_equal_cost_and_half_cost() {
    assert_eq!(straight_line(8.0_f64, 8.0, 2), Ok(0.0));
    assert_eq!(declining_balance(8.0_f64, 8.0, 2, 1), Ok(-0.0));
    close(declining_balance(8.0_f64, 4.0, 1, 1).unwrap(), 4.0);
    close(declining_balance(8.0_f64, 6.0, 1, 1).unwrap(), 2.0);
    // One period must write off exactly the representable cost/salvage gap.
    let salvage = f64::from_bits(3.0_f64.to_bits() - 1);
    close(
        declining_balance(3.0, salvage, 1, 1).unwrap(),
        3.0 - salvage,
    );
    // Positive inputs whose quotient underflows still have finite logarithms.
    close(
        declining_balance(f64::MAX, f64::MIN_POSITIVE, 1, 1).unwrap(),
        f64::MAX,
    );
    assert_eq!(double_declining_balance(8.0_f64, 4.0, 4, 1), Ok(4.0));
}

#[test]
fn tied_pivot_preserves_first_row_and_singular_threshold() {
    let a = [1.0_f64, 2.0, -1.0, 3.0];
    let mut work = [0.0; 4];
    assert_eq!(determinant(2, &a, &mut work), Ok(5.0));
    assert_eq!(work, [1.0, 2.0, 0.0, 5.0]);
    let mut x = [0.0; 2];
    solve(2, &a, &[5.0, 5.0], &mut x, &mut work).unwrap();
    assert_eq!(x, [1.0, 2.0]);
    assert_eq!(
        solve(2, &[1.0, 2.0, 2.0, 4.0], &[1.0, 2.0], &mut x, &mut work),
        Err(Error::Singular)
    );
    assert_eq!(
        solve(
            2,
            &[1.0, 0.0, 0.0, 2.0 * f64::EPSILON],
            &[1.0, 0.0],
            &mut x,
            &mut work
        ),
        Err(Error::Singular)
    );
    assert!(matches!(
        solve(2, &a, &[1.0], &mut x, &mut work),
        Err(Error::LengthMismatch {
            name: "b",
            expected: 2,
            found: 1
        })
    ));
}

#[test]
fn zero_period_present_value_preserves_zero_sign() {
    assert_eq!(
        tvm::pv(0.5_f64, 0.0, -1.0, 0.0, When::End)
            .unwrap()
            .to_bits(),
        (-0.0_f64).to_bits()
    );
}

#[test]
fn matrix_power_zero_and_nonzero_exponents() {
    let mut out = [0.0_f64; 4];
    let mut work = [0.0; 8];
    power(2, &[1.0, 1.0, 0.0, 1.0], 0, &mut out, &mut work).unwrap();
    assert_eq!(out, [1.0, 0.0, 0.0, 1.0]);
    power(2, &[1.0, 1.0, 0.0, 1.0], 3, &mut out, &mut work).unwrap();
    assert_eq!(out, [1.0, 3.0, 0.0, 1.0]);
}

#[test]
fn mirr_skips_zero_before_discount_overflows() {
    let near_minus_one = f64::from_bits((-1.0_f64).to_bits() - 1);
    let mut values = [0.0; 24];
    values[0] = 1.0;
    values[1] = -1.0;
    assert_eq!(mirr(&values, 0.0, near_minus_one), Ok(near_minus_one));
    values[0] = -1.0;
    values[1] = 1.0;
    assert_eq!(mirr(&values, near_minus_one, 0.0), Ok(0.0));
}

#[test]
fn underflowed_exponents_report_nonfinite_payments() {
    // A positive period and rate can multiply to zero; the denominator then
    // vanishes. Check the public error rather than treating this as rate zero.
    let tiny = f64::from_bits(1);
    for rate in [tiny, -tiny] {
        for when in [When::End, When::Begin] {
            // A zero amount has the finite payment zero.
            assert_eq!(tvm::pmt(rate, tiny, 0.0, 0.0, when), Ok(0.0));
            assert_eq!(sinking_fund_payment(rate, tiny, 0.0, when), Ok(0.0));
        }
        for amount in [1.0, -1.0] {
            for when in [When::End, When::Begin] {
                assert!(matches!(
                    tvm::pmt(rate, tiny, amount, 0.0, when),
                    Err(Error::NoValue { .. })
                ));
                assert!(matches!(
                    sinking_fund_payment(rate, tiny, amount, when),
                    Err(Error::NoValue { .. })
                ));
            }
        }
    }
    let tiny = f32::from_bits(1);
    assert!(matches!(
        tvm::pmt(tiny, tiny, 1.0, 0.0, When::End),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        sinking_fund_payment(tiny, tiny, 1.0, When::End),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn zero_principal_schedule_is_a_finite_zero_loan() {
    for rate in [-0.5_f64, 0.0, 1.0] {
        let rows: Vec<_> = schedule(rate, 2, 0.0).unwrap().collect();
        assert_eq!(rows.len(), 2);
        for row in rows {
            assert_eq!(row.payment, 0.0);
            assert_eq!(row.interest, 0.0);
            assert_eq!(row.principal, 0.0);
            assert_eq!(row.balance, 0.0);
        }
    }
}

#[test]
fn half_cost_depreciation_at_subnormal_rounding_boundaries() {
    // One-period depreciation is exactly the representable cost/salvage gap,
    // including when computing half the cost rounds a subnormal input.
    for units in [3_u64, 5, 7, 9, 11, 15, 17] {
        let half = units / 2 + units % 2;
        assert_eq!(
            declining_balance(f64::from_bits(units), f64::from_bits(half), 1, 1)
                .unwrap()
                .to_bits(),
            units - half
        );
        assert_eq!(
            declining_balance(
                f32::from_bits(u32::try_from(units).unwrap()),
                f32::from_bits(u32::try_from(half).unwrap()),
                1,
                1
            )
            .unwrap()
            .to_bits(),
            u32::try_from(units - half).unwrap()
        );
    }
}

#[test]
fn second_column_pivot_uses_the_current_column() {
    // The first pivot stays in row zero; the next swaps rows one and two.
    // Substitution of [1, 2, 3] gives the three exact right-hand sides below.
    let a = [3.0_f64, 1.0, 0.0, 1.0, 0.0, 2.0, 2.0, 2.0, 1.0];
    // Check the chosen pivot even when a different pivot gives the same solution.
    for (matrix, det, pivot) in [
        ([4.0, 0.0, 0.0, 0.0, 1.0, 0.25, 0.0, 2.0, 1.0], 2.0, 2.0),
        ([4.0, 0.0, 0.0, 0.0, 3.0, 1.0, 0.0, 2.0, 1.0], 4.0, 3.0),
    ] {
        let mut scratch = [0.0; 9];
        close(determinant(3, &matrix, &mut scratch).unwrap(), det);
        assert_eq!(scratch[4], pivot);
    }
    let mut work = [0.0; 9];
    close(determinant(3, &a, &mut work).unwrap(), -9.0);
    let mut x = [0.0; 3];
    solve(3, &a, &[5.0, 7.0, 9.0], &mut x, &mut work).unwrap();
    for (actual, expected) in x.into_iter().zip([1.0, 2.0, 3.0]) {
        close(actual, expected);
    }
}

#[test]
fn two_period_subnormal_depreciation_uses_exact_integer_square_root() {
    // With two periods the first loss is cost - sqrt(cost * salvage).
    // Integer arithmetic determines rounding in subnormal units independently
    // of the logarithms and exponentials used by the implementation.
    for offset in 0..4 {
        let cost = (3_u64 << 50) + 1 - 4 * offset;
        let salvage = cost / 2;
        let product = u128::from(cost) * u128::from(salvage);
        let (mut lo, mut hi) = (0_u64, cost);
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if u128::from(mid) * u128::from(mid) <= product {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let rounded_root =
            lo + u64::from(product - u128::from(lo) * u128::from(lo) > u128::from(lo));
        let actual = declining_balance(f64::from_bits(cost), f64::from_bits(salvage), 2, 1)
            .unwrap()
            .to_bits();
        assert_eq!(actual, cost - rounded_root);
    }
}
