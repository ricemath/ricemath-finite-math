//! Bitwise scalar parity for batch lanes and shared product kernels.
#[expect(
    dead_code,
    reason = "fixture helpers are shared with other integration tests"
)]
mod common;
use ricemath_finite_math::batch::{
    BatchError, batch_kernel, simple_interest_batch, straight_line_batch,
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
fn lanes<T: Float>(asset: bool) {
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut c = Vec::new();
    let mut life = Vec::new();
    for row in common::rows::<T>(if asset {
        "straight_line"
    } else {
        "simple_interest"
    }) {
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
        straight_line_batch(a, b, life, &mut out)
    } else {
        simple_interest_batch(a, b, c, &mut out)
    };
    assert_eq!(result, Ok(()));
    for ((((got, &x), &y), &z), &n) in out.into_iter().zip(a).zip(b).zip(c).zip(life) {
        same(
            got,
            if asset {
                straight_line(x, y, n)
            } else {
                simple_interest(x, y, z)
            },
        );
    }
}
#[test]
fn simple_interest_lanes_equal_scalar_f64() {
    lanes::<f64>(false);
}
#[test]
fn simple_interest_lanes_equal_scalar_f32() {
    lanes::<f32>(false);
}
#[test]
fn straight_line_lanes_equal_scalar_f64() {
    lanes::<f64>(true);
}
#[test]
fn straight_line_lanes_equal_scalar_f32() {
    lanes::<f32>(true);
}
#[test]
fn chunk_edges() {
    for n in [0, 1, 63, 64, 65, 200] {
        check_lanes(
            &vec![3.0_f64; n],
            &vec![-0.0; n],
            &vec![2.0; n],
            &vec![2; n],
            false,
        );
        check_lanes(
            &vec![3.0_f32; n],
            &vec![1.0; n],
            &vec![2.0; n],
            &vec![2; n],
            true,
        );
    }
}
#[test]
fn length_mismatch() {
    for (index, name) in ["principal", "rate", "time", "cost", "salvage", "life"]
        .into_iter()
        .enumerate()
    {
        let mut out = [Ok(42.0)];
        let a = if index == 0 || index == 3 {
            &[][..]
        } else {
            &[f64::NAN][..]
        };
        let b = if index == 1 || index == 4 {
            &[][..]
        } else {
            &[1.0][..]
        };
        let c = if index == 2 { &[][..] } else { &[1.0][..] };
        let life = if index == 5 { &[][..] } else { &[1][..] };
        let result = if index < 3 {
            simple_interest_batch(a, b, c, &mut out)
        } else {
            straight_line_batch(a, b, life, &mut out)
        };
        let error = BatchError::LengthMismatch {
            name,
            expected: 1,
            found: 0,
        };
        assert_eq!(result, Err(error));
        assert_eq!(out, [Ok(42.0)]);
        assert!(!error.to_string().is_empty());
        assert!(core::error::Error::source(&error).is_none());
    }
    assert_eq!(
        simple_interest_batch(&[1.0], &[], &[], &mut []),
        Err(BatchError::LengthMismatch {
            name: "principal",
            expected: 0,
            found: 1
        })
    );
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
                return simple_interest(T::MAX, T::MAX, T::ONE).map(|_| ());
            }
            *cell = sum;
        }
    }
    Ok(())
}
fn products<T: Float>() {
    let mut seed = 0x1234_5678_u32;
    for case in 0..200 {
        let n = case % 70 + 1;
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            T::from_f64((f64::from(seed) / f64::from(u32::MAX) - 0.5) / 8.0)
        };
        let mut a: Vec<T> = (0..n * n).map(|_| random()).collect();
        let b: Vec<T> = (0..n * n).map(|_| random()).collect();
        if case >= 198 {
            a.fill(T::MAX);
        }
        let mut got = vec![T::ONE; n * n];
        let mut want = got.clone();
        assert_eq!(
            multiply(n, n, n, &a, &b, &mut got),
            naive(n, n, &a, &b, &mut want)
        );
        for (&x, &y) in got.iter().zip(&want) {
            same(Ok(x), Ok(y));
        }
        let mut base = a.clone();
        let mut expected = vec![T::ZERO; n * n];
        for (i, row) in expected.chunks_exact_mut(n).enumerate() {
            if let Some(x) = row.get_mut(i) {
                *x = T::ONE;
            }
        }
        let mut buffer = vec![T::ZERO; n * n];
        let mut exponent = 3;
        let reference = (|| {
            while exponent != 0 {
                if exponent & 1 != 0 {
                    naive(n, n, &expected, &base, &mut buffer)?;
                    expected.copy_from_slice(&buffer);
                }
                exponent >>= 1;
                if exponent != 0 {
                    naive(n, n, &base, &base, &mut buffer)?;
                    base.copy_from_slice(&buffer);
                }
            }
            Ok(())
        })();
        assert_eq!(
            power(n, &a, 3, &mut got, &mut vec![T::ZERO; 2 * n * n]),
            reference
        );
        for (&x, &y) in got.iter().zip(&expected) {
            same(Ok(x), Ok(y));
        }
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
        for (&x, &y) in got.iter().zip(&expected) {
            same(Ok(x), Ok(y));
        }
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
