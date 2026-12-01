//! Dispatch regression coverage for batches, vector tails, and matrix products.
use ricemath_finite_math::batch::{batch_kernel, simple_interest_batch, straight_line_batch};
use ricemath_finite_math::{Float, multiply, simple_interest, straight_line};
fn lanes<T: Float>(a: &[T], b: &[T], c: &[T], life: &[u32]) {
    let mut out = vec![Ok(T::ZERO); a.len()];
    simple_interest_batch(a, b, c, &mut out).unwrap();
    for (((got, &a), &b), &c) in out.iter().zip(a).zip(b).zip(c) {
        assert_eq!(
            got.map(|x| x.to_f64().to_bits()),
            simple_interest(a, b, c).map(|x| x.to_f64().to_bits())
        );
    }
    straight_line_batch(a, b, life, &mut out).unwrap();
    for (((got, &a), &b), &n) in out.iter().zip(a).zip(b).zip(life) {
        assert_eq!(
            got.map(|x| x.to_f64().to_bits()),
            straight_line(a, b, n).map(|x| x.to_f64().to_bits())
        );
    }
}
fn fixtures<T: Float>(text: &str) {
    for name in ["simple_interest", "straight_line"] {
        let rows: Vec<Vec<f64>> = text
            .lines()
            .filter_map(|line| {
                let fields: Vec<_> = line.split('\t').collect();
                (fields.first() == Some(&name))
                    .then(|| fields[3].split(',').map(|v| v.parse().unwrap()).collect())
            })
            .collect();
        assert!(!rows.is_empty());
        let a: Vec<_> = rows.iter().map(|r| T::from_f64(r[0])).collect();
        let b: Vec<_> = rows.iter().map(|r| T::from_f64(r[1])).collect();
        let c: Vec<_> = rows.iter().map(|r| T::from_f64(r[2])).collect();
        let life: Vec<_> = rows
            .iter()
            .map(|r| {
                if name == "straight_line" {
                    r[2].to_string().parse().unwrap()
                } else {
                    1
                }
            })
            .collect();
        lanes(&a, &b, &c, &life);
    }
}
fn matrices<T: Float>() {
    let mut seed = 0x1234_5678_u32;
    for p in 1..=17 {
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            T::from_f64(f64::from(seed) / f64::from(u32::MAX) - 0.5)
        };
        let a: Vec<_> = (0..21).map(|_| random()).collect();
        let b: Vec<_> = (0..7 * p).map(|_| random()).collect();
        let mut out = vec![T::ZERO; 3 * p];
        multiply(3, 7, p, &a, &b, &mut out).unwrap();
        for i in 0..3 {
            for j in 0..p {
                let mut sum = T::ZERO;
                for k in 0..7 {
                    sum = sum + a[i * 7 + k] * b[k * p + j];
                }
                assert_eq!(out[i * p + j].to_f64().to_bits(), sum.to_f64().to_bits());
            }
        }
    }
}
#[test]
fn dispatch_matches_scalar() {
    println!("{}", batch_kernel());
    fixtures::<f64>(include_str!("fixtures/finite.tsv"));
    fixtures::<f32>(include_str!("fixtures/finite_f32.tsv"));
    matrices::<f64>();
    matrices::<f32>();
}
fn tails<T: Float>() {
    for n in 1..=17 {
        lanes(
            &vec![T::from_f64(10.25); n],
            &vec![T::from_f64(0.125); n],
            &vec![T::from_f64(3.5); n],
            &vec![7; n],
        );
    }
    matrices::<T>();
}
#[test]
fn odd_lane_counts() {
    tails::<f64>();
    tails::<f32>();
}
fn edges<T: Float>() {
    let a = [
        -T::ZERO,
        T::from_f64(f64::from_bits(1)),
        T::from_f64(f64::from(f32::from_bits(1))),
        T::MAX,
        T::MAX,
        T::from_f64(f64::from(f32::MIN_POSITIVE)),
        T::ONE,
        T::ONE,
    ];
    let b = [T::from_f64(2.0); 8];
    for life in [1, u32::MAX] {
        lanes(&a, &b, &b, &[life; 8]);
    }
}
#[test]
fn special_values() {
    edges::<f64>();
    edges::<f32>();
}
