//! AVX2 arithmetic with separate, ordered operations (no contraction).
use core::arch::x86_64::*;
use crate::batch::kernel;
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
                unsafe { $store(dst.as_mut_ptr(), result); }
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
            for (((dst, a), b), c) in out.chunks_exact_mut($n)
                .zip(a.chunks_exact($n)).zip(b.chunks_exact($n)).zip(c.chunks_exact($n)) {
                // SAFETY: a contains exactly one readable vector.
                let a = unsafe { $load(a.as_ptr()) };
                // SAFETY: b contains exactly one readable vector.
                let b = unsafe { $load(b.as_ptr()) };
                // SAFETY: c contains exactly one readable vector.
                let c = unsafe { $load(c.as_ptr()) };
                let result = $second($first(a, b), c);
                // SAFETY: dst contains one writable vector, exclusively borrowed.
                unsafe { $store(dst.as_mut_ptr(), result); }
            }
            kernel::$scalar(atail, btail, ctail, tail);
        }
    };
}
kernels!(f64, 4, axpy_f64, mul3_f64, sub_div_f64, _mm256_loadu_pd, _mm256_storeu_pd,
    _mm256_set1_pd, _mm256_add_pd, _mm256_mul_pd, _mm256_sub_pd, _mm256_div_pd);
kernels!(f32, 8, axpy_f32, mul3_f32, sub_div_f32, _mm256_loadu_ps, _mm256_storeu_ps,
    _mm256_set1_ps, _mm256_add_ps, _mm256_mul_ps, _mm256_sub_ps, _mm256_div_ps);
