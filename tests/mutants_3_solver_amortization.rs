//! Boundary regressions for solver, amortization and linear-system mutation checks.
use ricemath_finite_math::{Error, When, balance_after, determinant, ipmt, ppmt, schedule};

#[test]
fn zero_rate_loan_preserves_exact_balances_and_parts() {
    // Given a zero-rate loan of eight units over two payments, when inspected,
    // then each payment is four units and no interest is charged.
    for rate in [0.0_f64, -0.0] {
        let mut rows = schedule(rate, 2, 8.0).unwrap();
        let first = rows.next().unwrap();
        assert_eq!(first.payment.to_bits(), 4.0_f64.to_bits());
        assert_eq!(first.balance.to_bits(), 4.0_f64.to_bits());
        assert_eq!(balance_after(rate, 2, 8.0, 1), Ok(4.0));
        assert_eq!(ipmt(rate, 2, 2.0, 8.0, 0.0, When::End), Ok(0.0));
        assert_eq!(ppmt(rate, 2, 2.0, 8.0, 0.0, When::End), Ok(-4.0));
        let last = rows.next().unwrap();
        assert_eq!(last.payment.to_bits(), 4.0_f64.to_bits());
        assert_eq!(last.balance.to_bits(), 0.0_f64.to_bits());
        assert!(rows.next().is_none());
    }
}

#[test]
fn pivot_search_starting_at_the_current_row_keeps_the_diagonal() {
    // Given this upper triangular matrix, when elimination chooses later pivots,
    // then it leaves the rows in place and returns the exact diagonal product.
    // Including row k itself cannot win the strict magnitude comparison.
    let a = [4.0_f64, 0.0, 0.0, 0.0, 1.0, 3.0, 0.0, 0.0, 2.0];
    let mut work = [0.0; 9];
    assert_eq!(determinant(3, &a, &mut work), Ok(8.0));
    assert_eq!(work, a);
}

#[test]
fn finite_large_loan_and_overflowing_initial_interest() {
    // Given a one-period doubling loan, when the principal is half MAX,
    // then the final payment is MAX; a full MAX principal has no finite payment.
    let half = f64::MAX / 2.0;
    let row = schedule(1.0, 1, half).unwrap().next().unwrap();
    assert_eq!(row.payment.to_bits(), f64::MAX.to_bits());
    assert!(matches!(
        schedule(2.0, 1, f64::MAX),
        Err(Error::NoValue { .. })
    ));
}
