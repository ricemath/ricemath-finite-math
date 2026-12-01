//! NEON arithmetic with separate, ordered operations.
use crate::batch::kernel;
#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    macro_rules! parity {
        ($name:ident, $t:ty, $bits:expr; $axpy:ident, $mul3:ident, $sub_div:ident) => {
            #[test]
            fn $name() {
                type Vector = unsafe fn(&[$t], &[$t], &[$t], &mut [$t]);
                type Scalar = fn(&[$t], &[$t], &[$t], &mut [$t]);
                let bits = |v: &[$t]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                let mut seed = 0x1234_5678_9abc_def0_u64;
                let mut data: Vec<$t> = (0..100_000)
                    .map(|_| {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        ($bits)(seed)
                    })
                    .collect();
                data.extend([
                    -0.0,
                    0.0,
                    <$t>::from_bits(1),
                    <$t>::MAX,
                    -<$t>::MAX,
                    <$t>::MIN_POSITIVE,
                    1.0,
                    <$t as crate::Float>::from_u32(u32::MAX),
                ]);
                for n in (1..=9).chain(100_000..=100_009) {
                    for a in data.chunks(n) {
                        let b: Vec<_> = a.iter().copied().rev().collect();
                        let c: Vec<_> = [1.0, <$t as crate::Float>::from_u32(u32::MAX)]
                            .into_iter()
                            .cycle()
                            .take(a.len())
                            .collect();
                        let mut got = vec![0.0; a.len()];
                        let mut want = got.clone();
                        want.copy_from_slice(&b);
                        for (dst, x) in want.chunks_mut(1).zip(a.chunks(1)) {
                            kernel::axpy(dst, 1.25, x);
                        }
                        got.copy_from_slice(&b);
                        // SAFETY: this module requires the aarch64 NEON target feature.
                        unsafe {
                            $axpy(&mut got, 1.25, a);
                        }
                        assert_eq!(bits(&got), bits(&want));
                        let pairs: [(Vector, Scalar); 2] =
                            [($mul3, kernel::mul3), ($sub_div, kernel::sub_div)];
                        for (vector, scalar) in pairs {
                            for (((x, y), z), dst) in a
                                .chunks(1)
                                .zip(b.chunks(1))
                                .zip(c.chunks(1))
                                .zip(want.chunks_mut(1))
                            {
                                scalar(x, y, z, dst);
                            }
                            // SAFETY: this module requires the aarch64 NEON target feature.
                            unsafe {
                                vector(a, &b, &c, &mut got);
                            }
                            assert_eq!(bits(&got), bits(&want));
                        }
                    }
                }
            }
        };
    }
    parity!(f64_parity, f64, |s| f64::from_bits(s & 0xffef_ffff_ffff_ffff);
        axpy_f64, mul3_f64, sub_div_f64);
    parity!(f32_parity, f32, |s: u64| f32::from_bits(u32::try_from(s >> 32).unwrap() & 0xff7f_ffff);
        axpy_f32, mul3_f32, sub_div_f32);
}
