//! Fixture replays (O and generator S) and route P properties for both float types.
mod common;
use ricemath_finite_math::{Float, amortization::*};

fn replay_schedule<T: Float>() -> common::Report {
    common::replay::<T, _>("schedule", |a, _| {
        schedule(a[0], common::int(a[1].to_f64()), a[2]).map(|s| {
            let p = s.into_iter().nth(common::size(a[3].to_f64()) - 1).unwrap();
            vec![p.payment, p.interest, p.principal, p.balance]
        })
    })
}
fn replay_balance_after<T: Float>() -> common::Report {
    common::replay::<T, _>("balance_after", |a, _| {
        balance_after(
            a[0],
            common::int(a[1].to_f64()),
            a[2],
            common::int(a[3].to_f64()),
        )
        .map(|v| vec![v])
    })
}
fn replay_total_interest<T: Float>() -> common::Report {
    common::replay::<T, _>("total_interest", |a, _| {
        total_interest(a[0], common::int(a[1].to_f64()), a[2]).map(|v| vec![v])
    })
}
fn replay_total_paid<T: Float>() -> common::Report {
    common::replay::<T, _>("total_paid", |a, _| {
        total_paid(a[0], common::int(a[1].to_f64()), a[2]).map(|v| vec![v])
    })
}

#[test]
fn schedule_f64() {
    let r = replay_schedule::<f64>();
    assert_eq!((r.rows, r.errors), (43, 3));
}
#[test]
fn schedule_f32() {
    let r = replay_schedule::<f32>();
    assert_eq!((r.rows, r.errors), (43, 3));
}
#[test]
fn balance_after_f64() {
    let r = replay_balance_after::<f64>();
    assert_eq!((r.rows, r.errors), (48, 2));
}
#[test]
fn balance_after_f32() {
    let r = replay_balance_after::<f32>();
    assert_eq!((r.rows, r.errors), (48, 2));
}
#[test]
fn total_interest_f64() {
    let r = replay_total_interest::<f64>();
    assert_eq!((r.rows, r.errors), (31, 1));
}
#[test]
fn total_interest_f32() {
    let r = replay_total_interest::<f32>();
    assert_eq!((r.rows, r.errors), (31, 1));
}
#[test]
fn total_paid_f64() {
    let r = replay_total_paid::<f64>();
    assert_eq!((r.rows, r.errors), (31, 1));
}
#[test]
fn total_paid_f32() {
    let r = replay_total_paid::<f32>();
    assert_eq!((r.rows, r.errors), (31, 1));
}

fn schedule_property<T: Float>() {
    for (row, _) in replay_schedule::<T>().values {
        let n = common::int(row.args[1]);
        let mut s = schedule(T::from_f64(row.args[0]), n, T::from_f64(row.args[2])).unwrap();
        let mut sum = T::ZERO;
        for number in 1..=n {
            assert_eq!(
                s.size_hint(),
                ((n - number + 1) as usize, Some((n - number + 1) as usize))
            );
            let p = s.next().unwrap();
            assert_eq!(p.number, number);
            let tol = 4.0 * row.k * T::EPSILON.to_f64();
            assert!((p.interest + p.principal - p.payment).abs().to_f64() <= tol * row.scale_at(0));
            sum = sum + p.principal;
            if number == n {
                assert_eq!(p.balance, T::ZERO);
            }
        }
        assert!(
            (sum.to_f64() - row.args[2]).abs()
                <= 4.0 * row.k * T::EPSILON.to_f64() * f64::from(n) * row.scale_at(2)
        );
        assert_eq!(s.size_hint(), (0, Some(0)));
        assert!(s.next().is_none());
        assert!(s.next().is_none());
    }
}
fn balance_property<T: Float>() {
    for (row, y) in replay_balance_after::<T>().values {
        let n = common::int(row.args[1]);
        let k = common::int(row.args[3]);
        let balance = if k == 0 {
            T::from_f64(row.args[2])
        } else {
            schedule(T::from_f64(row.args[0]), n, T::from_f64(row.args[2]))
                .unwrap()
                .nth(k as usize - 1)
                .unwrap()
                .balance
        };
        assert!(
            (balance.to_f64() - y[0]).abs() <= 2.0 * row.k * T::EPSILON.to_f64() * row.scale_at(0)
        );
    }
}
fn interest_property<T: Float>() {
    for (row, y) in replay_total_interest::<T>().values {
        let paid = total_paid(
            T::from_f64(row.args[0]),
            common::int(row.args[1]),
            T::from_f64(row.args[2]),
        )
        .unwrap();
        let sum = T::from_f64(y[0]) + T::from_f64(row.args[2]);
        assert!((sum - paid).abs().to_f64() <= 4.0 * row.k * T::EPSILON.to_f64() * row.scale_at(0));
    }
}
fn paid_property<T: Float>() {
    for (row, y) in replay_total_paid::<T>().values {
        let n = T::from_f64(row.args[1]);
        let p = ricemath_finite_math::tvm::pmt(
            T::from_f64(row.args[0]),
            n,
            T::from_f64(row.args[2]),
            T::ZERO,
            ricemath_finite_math::When::End,
        )
        .unwrap();
        assert!(
            (y[0] - (-n * p).to_f64()).abs() <= 4.0 * row.k * T::EPSILON.to_f64() * row.scale_at(0)
        );
    }
}
#[test]
fn schedule_route_p() {
    schedule_property::<f64>();
    schedule_property::<f32>();
}
#[test]
fn balance_route_p() {
    balance_property::<f64>();
    balance_property::<f32>();
}
#[test]
fn interest_route_p() {
    interest_property::<f64>();
    interest_property::<f32>();
}
#[test]
fn paid_route_p() {
    paid_property::<f64>();
    paid_property::<f32>();
}

#[test]
#[should_panic(expected = "the row has no when value")]
fn untimed_fixture_rejects_timing_access() {
    // Given an untimed fixture, requesting payment timing must report its absence.
    let row = common::rows::<f64>("schedule").remove(0);
    common::when(&row);
}
