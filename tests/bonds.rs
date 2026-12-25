//! Bond price, yield, duration and zero-coupon replays against `tests/fixtures/bonds.tsv`
//! (made by `tools/oracle/gen_bonds.py`), and checks of the properties and of the errors.

use ricemath_finite_math::bonds::{
    Bond, bond_duration, bond_price, bond_yield, zero_coupon_price, zero_coupon_yield,
};
use ricemath_finite_math::{Error, Float};

fn rows(kind: &str) -> Vec<Vec<f64>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bonds.tsv");
    let text = std::fs::read_to_string(path).expect("read fixture");
    text.lines()
        .filter(|l| l.starts_with(kind) && l[kind.len()..].starts_with('\t'))
        .map(|l| {
            l.split('\t')
                .skip(1)
                .map(|v| v.parse().expect("number"))
                .collect()
        })
        .collect()
}

fn count(v: f64) -> u32 {
    format!("{v}").parse().expect("whole number")
}

fn bond<T: Float>(r: &[f64]) -> Bond<T> {
    Bond {
        face: T::from_f64(r[0]),
        coupon_rate: T::from_f64(r[1]),
        frequency: count(r[2]),
        periods: count(r[3]),
        redemption: T::from_f64(r[4]),
        next_coupon_fraction: T::from_f64(r[5]),
    }
}

/// Relative error with an absolute floor of `floor`.
fn err(y: f64, o: f64, floor: f64) -> f64 {
    (y - o).abs() / o.abs().max(floor)
}

// Tolerances (in units of the f64 epsilon 2^-52) are stated in docs/expansion/bonds-and-day-counts.md.
const EPS: f64 = f64::EPSILON;

#[test]
fn price_replay_f64() {
    let (mut worst, mut n) = (0.0_f64, 0);
    for r in rows("price") {
        let b = bond::<f64>(&r);
        let p = bond_price(&b, r[6]).unwrap();
        for (y, o) in [(p.dirty, r[7]), (p.accrued, r[8]), (p.clean, r[9])] {
            worst = worst.max(err(y, o, 1e-300) / EPS);
        }
        n += 1;
    }
    assert!(n > 150);
    println!("worst price error in eps: {worst}");
    assert!(worst <= 16.0, "worst price error {worst} eps");
}

#[test]
fn duration_replay_f64() {
    let mut worst = [0.0_f64; 4];
    for r in rows("price") {
        let b = bond::<f64>(&r);
        let d = bond_duration(&b, r[6]).unwrap();
        for (k, (y, o)) in [
            (d.macaulay, r[10]),
            (d.modified, r[11]),
            (d.convexity, r[12]),
            (d.price_change_1bp, r[13]),
        ]
        .into_iter()
        .enumerate()
        {
            worst[k] = worst[k].max(err(y, o, 1e-300) / EPS);
        }
    }
    println!("worst duration errors in eps: {worst:?}");
    assert!(worst[0] <= 256.0 && worst[1] <= 256.0, "{worst:?}");
    assert!(worst[2] <= 256.0 && worst[3] <= 256.0, "{worst:?}");
}

#[test]
fn yield_replay_and_roundtrip_f64() {
    let mut worst = 0.0_f64;
    for r in rows("yield") {
        let b = bond::<f64>(&r);
        let y = bond_yield(r[6], &b).unwrap();
        // The price is known to a few eps, so y is known to eps / modified duration.
        let scale = r[7].abs() + 1.0 / bond_duration(&b, r[7]).unwrap().modified;
        worst = worst.max((y - r[7]).abs() / (EPS * scale));
    }
    println!("worst yield error in eps * scale: {worst}");
    assert!(worst <= 16.0, "{worst}");
    for r in rows("price") {
        let b = bond::<f64>(&r);
        if r[6] > -0.015 && r[3] < 100.0 {
            let p = bond_price(&b, r[6]).unwrap().dirty;
            let y = bond_yield(p, &b).unwrap();
            assert!((y - r[6]).abs() <= 1e-9 * (1.0 + r[6].abs()), "{r:?} {y}");
        }
    }
}

#[test]
fn zero_coupon_replay_f64() {
    let (mut worst_p, mut worst_y) = (0.0_f64, 0.0_f64);
    for r in rows("zero") {
        let f = count(r[1]);
        let p = zero_coupon_price(r[0], r[3], f, r[2]).unwrap();
        worst_p = worst_p.max(err(p, r[4], 1e-300) / EPS);
        let y = zero_coupon_yield(r[4], r[0], f, r[2]).unwrap();
        worst_y = worst_y.max((y - r[5]).abs() / (EPS * (r[5].abs() + 1.0 / r[2])));
    }
    println!("worst zero errors: price {worst_p} eps, yield {worst_y} eps * scale");
    assert!(worst_p <= 16.0 && worst_y <= 16.0, "{worst_p} {worst_y}");
}

#[test]
fn par_bond_has_face_price() {
    // Given c = y, w = 1 and R = F, when priced, then the dirty price is F (also near y = 0).
    for (f, c) in [(1_u32, 0.07), (2, 0.05), (12, 1e-9), (4, 0.3)] {
        let b = Bond {
            face: 250.0_f64,
            coupon_rate: c,
            frequency: f,
            periods: 40,
            redemption: 250.0,
            next_coupon_fraction: 1.0,
        };
        let p = bond_price(&b, c).unwrap();
        assert!(err(p.dirty, 250.0, 1.0) <= 64.0 * EPS, "{c} {}", p.dirty);
        assert_eq!(p.accrued, 0.0);
        assert_eq!(p.clean, p.dirty);
    }
}

#[test]
fn f32_agrees_with_f64() {
    for r in rows("price").iter().take(60) {
        let p64 = bond_price(&bond::<f64>(r), r[6]).unwrap().dirty;
        let p32 = bond_price(&bond::<f32>(r), <f32 as Float>::from_f64(r[6]))
            .unwrap()
            .dirty;
        assert!(err(f64::from(p32), p64, 1e-30) < 2e-4, "{r:?} {p32} {p64}");
        let d64 = bond_duration(&bond::<f64>(r), r[6]).unwrap().macaulay;
        let d32 = bond_duration(&bond::<f32>(r), <f32 as Float>::from_f64(r[6]))
            .unwrap()
            .macaulay;
        assert!(err(f64::from(d32), d64, 1e-30) < 2e-3, "{r:?} {d32} {d64}");
    }
}

fn sample() -> Bond<f64> {
    Bond {
        face: 100.0,
        coupon_rate: 0.05,
        frequency: 2,
        periods: 10,
        redemption: 100.0,
        next_coupon_fraction: 0.5,
    }
}

fn is_invalid<V: core::fmt::Debug>(r: Result<V, Error>, name: &str) {
    match r {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("expected InvalidInput {name}, got {other:?}"),
    }
}

#[test]
fn invalid_inputs_are_errors() {
    let ok = sample();
    is_invalid(bond_price(&Bond { face: 0.0, ..ok }, 0.05), "face");
    is_invalid(
        bond_price(
            &Bond {
                coupon_rate: -0.01,
                ..ok
            },
            0.05,
        ),
        "coupon_rate",
    );
    is_invalid(bond_price(&Bond { frequency: 0, ..ok }, 0.05), "frequency");
    is_invalid(bond_price(&Bond { periods: 0, ..ok }, 0.05), "periods");
    is_invalid(
        bond_price(
            &Bond {
                redemption: f64::NAN,
                ..ok
            },
            0.05,
        ),
        "redemption",
    );
    is_invalid(
        bond_price(
            &Bond {
                next_coupon_fraction: 0.0,
                ..ok
            },
            0.05,
        ),
        "next_coupon_fraction",
    );
    is_invalid(
        bond_price(
            &Bond {
                next_coupon_fraction: 1.5,
                ..ok
            },
            0.05,
        ),
        "next_coupon_fraction",
    );
    is_invalid(bond_price(&ok, -2.0), "yield");
    is_invalid(bond_price(&ok, f64::INFINITY), "yield");
    is_invalid(bond_duration(&ok, -2.5), "yield");
    is_invalid(bond_yield(0.0, &ok), "dirty_price");
    is_invalid(bond_yield(f64::NAN, &ok), "dirty_price");
    is_invalid(
        bond_yield(
            10.0,
            &Bond {
                coupon_rate: 0.0,
                redemption: 0.0,
                ..ok
            },
        ),
        "redemption",
    );
    is_invalid(zero_coupon_price(0.0, 0.05, 1, 1.0), "face");
    is_invalid(zero_coupon_price(1.0, -1.0, 1, 1.0), "yield_rate");
    is_invalid(zero_coupon_price(1.0, 0.05, 0, 1.0), "frequency");
    is_invalid(zero_coupon_price(1.0, 0.05, 1, -1.0), "years");
    is_invalid(zero_coupon_yield(0.0, 1.0, 1, 1.0), "price");
    is_invalid(zero_coupon_yield(1.0, 1.0, 1, 0.0), "years");
    is_invalid(zero_coupon_yield(1.0, 0.0, 1, 1.0), "face");
    is_invalid(zero_coupon_yield(1.0, 1.0, 0, 1.0), "frequency");
}

#[test]
fn unreachable_price_has_no_solution() {
    // A price above the value at the bracket end has no yield.
    let b = sample();
    assert!(matches!(
        bond_yield(f64::MAX, &b),
        Err(Error::NoSolution { .. } | Error::NoValue { .. })
    ));
}
