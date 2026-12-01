//! Safe dispatch boundary; vector tails use the scalar reference kernels.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;
fn enabled() -> bool {
    #[cfg(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| {
            std::env::var("RICEMATH_FINITE_MATH_BATCH_KERNEL").as_deref() != Ok("scalar") && {
                #[cfg(target_arch = "x86_64")]
                {
                    std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
                }
                #[cfg(target_arch = "aarch64")]
                {
                    cfg!(target_feature = "neon")
                }
            }
        })
    }
    #[cfg(not(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64"))))]
    {
        cfg!(any(
            all(target_arch = "x86_64", target_feature = "avx2"),
            all(target_arch = "aarch64", target_feature = "neon")
        ))
    }
}
pub(crate) fn kernel_name() -> &'static str {
    if enabled() {
        if cfg!(target_arch = "aarch64") {
            "aarch64 neon"
        } else {
            "x86-64-v3 avx2"
        }
    } else {
        "scalar"
    }
}
macro_rules! dispatch {
    ($name:ident, $t:ty, $lanes:expr, ($($arg:ident: $ty:ty),*), $length:expr) => {
        pub(crate) fn $name($($arg: $ty),*) -> bool {
            let lanes = if cfg!(target_arch = "aarch64") { $lanes / 2 } else { $lanes };
            if !enabled() || $length < lanes { return false; }
            #[cfg(target_arch = "x86_64")]
            // SAFETY: dispatch verified AVX2 support; the kernel bounds every memory access.
            unsafe { x86_64::$name($($arg),*); }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            // SAFETY: NEON is enabled for this target; the kernel bounds every memory access.
            unsafe { aarch64::$name($($arg),*); }
            #[cfg(not(any(target_arch = "x86_64", all(target_arch = "aarch64", target_feature = "neon"))))]
            let _ = ($($arg),*);
            true
        }
    };
}
dispatch!(axpy_f64, f64, 4, (acc: &mut [f64], s: f64, x: &[f64]), acc.len().min(x.len()));
dispatch!(axpy_f32, f32, 8, (acc: &mut [f32], s: f32, x: &[f32]), acc.len().min(x.len()));
dispatch!(mul3_f64, f64, 4, (a: &[f64], b: &[f64], c: &[f64], out: &mut [f64]), a.len().min(b.len()).min(c.len()).min(out.len()));
dispatch!(mul3_f32, f32, 8, (a: &[f32], b: &[f32], c: &[f32], out: &mut [f32]), a.len().min(b.len()).min(c.len()).min(out.len()));
dispatch!(sub_div_f64, f64, 4, (a: &[f64], b: &[f64], d: &[f64], out: &mut [f64]), a.len().min(b.len()).min(d.len()).min(out.len()));
dispatch!(sub_div_f32, f32, 8, (a: &[f32], b: &[f32], d: &[f32], out: &mut [f32]), a.len().min(b.len()).min(d.len()).min(out.len()));
