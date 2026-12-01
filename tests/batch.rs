//! Bitwise scalar parity for batch lanes and shared product kernels.
#[expect(dead_code, reason = "only the fixture reader is needed here")]
mod common;
use ricemath_finite_math::batch::{
    BatchError, batch_kernel, simple_interest_batch as interest,
    straight_line_batch as depreciation,
};
use ricemath_finite_math::{
    Error, Float, distribution_after, multiply, power, simple_interest, straight_line,
};

fn same<T: Float>(x: Result<T, Error>, y: Result<T, Error>) {
    assert_eq!(
        x.map(|v| v.to_f64().to_bits()),
        y.map(|v| v.to_f64().to_bits())
    );
}
fn same_slice<T: Float>(a: &[T], b: &[T]) {
    assert_eq!(a.len(), b.len());
    for (&x, &y) in a.iter().zip(b) {
        same(Ok(x), Ok(y));
    }
}
fn lanes<T: Float>(asset: bool) {
    let (mut a, mut b, mut c, mut life) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let name = if asset {
        "straight_line"
    } else {
        "simple_interest"
    };
    for row in common::rows::<T>(name) {
        assert_eq!(row.args.len(), 3);
        if let [x, y, z] = row.args.as_slice() {
            a.push(T::from_f64(*x));
            b.push(T::from_f64(*y));
            c.push(T::from_f64(*z));
            life.push(if asset { common::int(*z) } else { 1 });
        }
    }
    let edges = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -1.0,
        -0.0,
        0.0,
        f64::from_bits(1),
        f64::from(f32::from_bits(1)),
        T::MAX.to_f64(),
    ];
    for x in edges {
        for position in 0..3 {
            a.push(T::from_f64(if position == 0 { x } else { 1.0 }));
            b.push(T::from_f64(if position == 1 { x } else { 2.0 }));
            c.push(T::from_f64(if position == 2 { x } else { 2.0 }));
            life.push(if position == 2 { 0 } else { u32::MAX });
        }
    }
    check_lanes(&a, &b, &c, &life, asset);
}
fn check_lanes<T: Float>(a: &[T], b: &[T], c: &[T], life: &[u32], asset: bool) {
    let mut out = vec![Ok(T::ZERO); a.len()];
    let result = if asset {
        depreciation(a, b, life, &mut out)
    } else {
        interest(a, b, c, &mut out)
    };
    assert_eq!(result, Ok(()));
    for ((((got, &x), &y), &z), &n) in out.into_iter().zip(a).zip(b).zip(c).zip(life) {
        let want = if asset {
            straight_line(x, y, n)
        } else {
            simple_interest(x, y, z)
        };
        same(got, want);
    }
}
macro_rules! lane_test {
    ($name:ident, $t:ty, $asset:expr) => {
        #[test]
        fn $name() {
            lanes::<$t>($asset);
        }
    };
}
lane_test!(simple_interest_lanes_equal_scalar_f64, f64, false);
lane_test!(simple_interest_lanes_equal_scalar_f32, f32, false);
lane_test!(straight_line_lanes_equal_scalar_f64, f64, true);
lane_test!(straight_line_lanes_equal_scalar_f32, f32, true);
fn chunks<T: Float>() {
    for n in [0, 1, 63, 64, 65, 200] {
        let (a, b, c) = (vec![T::ONE; n], vec![-T::ZERO; n], vec![T::ONE; n]);
        let life = vec![2; n];
        for asset in [false, true] {
            check_lanes(&a, &b, &c, &life, asset);
        }
    }
}
#[test]
fn chunk_edges() {
    chunks::<f64>();
    chunks::<f32>();
}
#[test]
fn length_mismatch() {
    for (asset, names) in [
        (false, ["principal", "rate", "time"]),
        (true, ["cost", "salvage", "life"]),
    ] {
        for (i, name) in names.into_iter().enumerate() {
            let mut out = [Ok(42.0)];
            let a = [f64::NAN];
            let b = [1.0];
            let c = [1.0];
            let life = [1];
            let a = a.split_at(usize::from(i != 0)).0;
            let b = b.split_at(usize::from(i != 1)).0;
            let c = c.split_at(usize::from(i != 2)).0;
            let life = life.split_at(usize::from(i != 2)).0;
            let result = if asset {
                depreciation(a, b, life, &mut out)
            } else {
                interest(a, b, c, &mut out)
            };
            let error = BatchError::LengthMismatch {
                name,
                expected: 1,
                found: 0,
            };
            assert_eq!(result, Err(error));
            assert_eq!(out, [Ok(42.0)]);
        }
    }
    let error = BatchError::LengthMismatch {
        name: "principal",
        expected: 0,
        found: 1,
    };
    assert_eq!(interest(&[1.0], &[], &[], &mut []), Err(error));
    assert_eq!(
        error.to_string(),
        "slice principal has length 1, expected 0"
    );
    assert!(core::error::Error::source(&error).is_none());
}
fn naive<T: Float>(k: usize, p: usize, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error> {
    for (row, dst) in a.chunks_exact(k).zip(out.chunks_exact_mut(p)) {
        for (j, cell) in dst.iter_mut().enumerate() {
            let mut sum = T::ZERO;
            for (&x, brow) in row.iter().zip(b.chunks_exact(p)) {
                if let Some(&y) = brow.get(j) {
                    sum = sum + x * y;
                }
            }
            if !sum.is_finite() {
                return Err(Error::NoValue {
                    reason: "the formula gives no finite value for these inputs",
                });
            }
            *cell = sum;
        }
    }
    Ok(())
}
fn products<T: Float>() {
    let mut seed = 0x1234_5678_u32;
    for case in 0..202 {
        let n = case % 70 + 1;
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            T::from_f64((f64::from(seed) / f64::from(u32::MAX) - 0.5) / 8.0)
        };
        let mut a: Vec<T> = (0..n * n).map(|_| random()).collect();
        let b: Vec<T> = (0..n * n).map(|_| random()).collect();
        if case >= 200 {
            a.fill(T::MAX);
        }
        let mut got = vec![T::ONE; n * n];
        let mut want = got.clone();
        assert_eq!(
            multiply(n, n, n, &a, &b, &mut got),
            naive(n, n, &a, &b, &mut want)
        );
        same_slice(&got, &want);
        let mut base = a.clone();
        let mut expected = vec![T::ZERO; n * n];
        for (i, row) in expected.chunks_exact_mut(n).enumerate() {
            if let Some(x) = row.get_mut(i) {
                *x = T::ONE;
            }
        }
        let mut buffer = vec![T::ZERO; n * n];
        let reference = (|| {
            naive(n, n, &expected, &base, &mut buffer)?;
            expected.copy_from_slice(&buffer);
            naive(n, n, &base, &base, &mut buffer)?;
            base.copy_from_slice(&buffer);
            naive(n, n, &expected, &base, &mut buffer)?;
            expected.copy_from_slice(&buffer);
            Ok(())
        })();
        assert_eq!(
            power(n, &a, 3, &mut got, &mut vec![T::ZERO; 2 * n * n]),
            reference
        );
        same_slice(&got, &expected);
        let start = vec![T::ONE; n];
        let mut got = start.clone();
        let mut expected = start.clone();
        let mut scratch = vec![T::ZERO; n];
        let reference = (|| {
            for _ in 0..3 {
                naive(n, n, &expected, &a, &mut scratch)?;
                expected.copy_from_slice(&scratch);
            }
            Ok(())
        })();
        assert_eq!(
            distribution_after(n, &a, &start, 3, &mut got, &mut vec![T::ZERO; n]),
            reference
        );
        same_slice(&got, &expected);
    }
}
#[test]
fn products_unchanged() {
    products::<f64>();
    products::<f32>();
}
#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
