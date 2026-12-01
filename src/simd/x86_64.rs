//! AVX2 arithmetic with separate, ordered operations (no contraction).
use crate::batch::kernel;
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};
macro_rules! kernels {
    ($t:ty, $n:expr, $axpy:ident, $mul3:ident, $sub_div:ident,
     $load:ident, $store:ident, $splat:ident, $add:ident, $mul:ident, $sub:ident, $div:ident) => {
        /// # Safety
        /// The caller must ensure the processor supports AVX2.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $axpy(acc: &mut [$t], s: $t, x: &[$t]) {
            let n = acc.len().min(x.len()) / $n * $n;
            let (head, tail) = acc.split_at_mut(n);
            let (x, xtail) = x.split_at(n);
            let scale = $splat(s);
            for (dst, x) in head.chunks_exact_mut($n).zip(x.chunks_exact($n)) {
                // SAFETY: x contains exactly one vector of valid elements.
                let x = unsafe { $load(x.as_ptr()) };
                // SAFETY: dst contains exactly one vector of initialized elements.
                let old = unsafe { $load(dst.as_ptr()) };
                let result = $add(old, $mul(scale, x));
                // SAFETY: dst contains one writable vector, exclusively borrowed.
                unsafe {
                    $store(dst.as_mut_ptr(), result);
                }
            }
            kernel::axpy(tail, s, xtail);
        }
        ternary!($t, $n, $mul3, mul3, $load, $store, $mul, $mul);
        ternary!($t, $n, $sub_div, sub_div, $load, $store, $sub, $div);
    };
}
macro_rules! ternary {
    ($t:ty, $n:expr, $name:ident, $scalar:ident, $load:ident, $store:ident, $first:ident, $second:ident) => {
        /// # Safety
        /// The caller must ensure the processor supports AVX2.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $name(a: &[$t], b: &[$t], c: &[$t], out: &mut [$t]) {
            let n = a.len().min(b.len()).min(c.len()).min(out.len()) / $n * $n;
            let (a, atail) = a.split_at(n);
            let (b, btail) = b.split_at(n);
            let (c, ctail) = c.split_at(n);
            let (out, tail) = out.split_at_mut(n);
            for (((dst, a), b), c) in out
                .chunks_exact_mut($n)
                .zip(a.chunks_exact($n))
                .zip(b.chunks_exact($n))
                .zip(c.chunks_exact($n))
            {
                // SAFETY: a contains exactly one readable vector.
                let a = unsafe { $load(a.as_ptr()) };
                // SAFETY: b contains exactly one readable vector.
                let b = unsafe { $load(b.as_ptr()) };
                // SAFETY: c contains exactly one readable vector.
                let c = unsafe { $load(c.as_ptr()) };
                let result = $second($first(a, b), c);
                // SAFETY: dst contains one writable vector, exclusively borrowed.
                unsafe {
                    $store(dst.as_mut_ptr(), result);
                }
            }
            kernel::$scalar(atail, btail, ctail, tail);
        }
    };
}
kernels!(
    f64,
    4,
    axpy_f64,
    mul3_f64,
    sub_div_f64,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_mul_pd,
    _mm256_sub_pd,
    _mm256_div_pd
);
kernels!(
    f32,
    8,
    axpy_f32,
    mul3_f32,
    sub_div_f32,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_mul_ps,
    _mm256_sub_ps,
    _mm256_div_ps
);

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    macro_rules! parity {
        ($name:ident, $t:ty, $bits:expr, $axpy:ident, $mul3:ident, $sub_div:ident) => {
            #[test]
            fn $name() {
                type Vector = unsafe fn(&[$t], &[$t], &[$t], &mut [$t]);
                type Scalar = fn(&[$t], &[$t], &[$t], &mut [$t]);

                if !std::is_x86_feature_detected!("avx2") {
                    println!("SKIPPED: no avx2");
                    return;
                }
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
                for n in 1..=17 {
                    for a in data.chunks(n) {
                        let b: Vec<_> = a.iter().copied().rev().collect();
                        let c: Vec<_> = (0..a.len())
                            .map(|i| {
                                if i % 2 == 0 {
                                    1.0
                                } else {
                                    <$t as crate::Float>::from_u32(u32::MAX)
                                }
                            })
                            .collect();
                        let mut got = vec![0.0; a.len()];
                        let mut want = got.clone();
                        for ((&x, &y), dst) in a.iter().zip(&b).zip(&mut want) {
                            *dst = y;
                            kernel::axpy(
                                core::slice::from_mut(dst),
                                1.25,
                                core::slice::from_ref(&x),
                            );
                        }
                        got.copy_from_slice(&b);
                        // SAFETY: the test checked AVX2 support above.
                        unsafe {
                            $axpy(&mut got, 1.25, a);
                        }
                        assert_eq!(
                            got.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                            want.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
                        );
                        let pairs: [(Vector, Scalar); 2] =
                            [($mul3, kernel::mul3), ($sub_div, kernel::sub_div)];
                        for (vector, scalar) in pairs {
                            for (((x, y), z), dst) in a.iter().zip(&b).zip(&c).zip(&mut want) {
                                scalar(
                                    core::slice::from_ref(x),
                                    core::slice::from_ref(y),
                                    core::slice::from_ref(z),
                                    core::slice::from_mut(dst),
                                );
                            }
                            // SAFETY: the test checked AVX2 support above.
                            unsafe {
                                vector(a, &b, &c, &mut got);
                            }
                            assert_eq!(
                                got.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                                want.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
                            );
                        }
                    }
                }
            }
        };
    }
    parity!(
        f64_parity,
        f64,
        |s| f64::from_bits(s & 0xffef_ffff_ffff_ffff),
        axpy_f64,
        mul3_f64,
        sub_div_f64
    );
    parity!(
        f32_parity,
        f32,
        |s: u64| f32::from_bits(u32::try_from(s >> 32).unwrap() & 0xff7f_ffff),
        axpy_f32,
        mul3_f32,
        sub_div_f32
    );
}
