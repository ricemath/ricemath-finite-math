//! Plain time-value calls, using only the standard library.
use core::hint::black_box;
use ricemath_finite_math::{Float, When, fv, pmt, pv};
use std::io::{self, Write};
use std::time::Instant;

fn measure(mut call: impl FnMut()) -> f64 {
    const CALLS: u32 = 100_000;
    for _ in 0..1000 {
        call();
    }
    let mut samples = [0.0; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..CALLS {
            call();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS);
    }
    samples.sort_by(f64::total_cmp);
    samples.get(3).copied().unwrap_or_default()
}

fn main() -> io::Result<()> {
    let mut output = io::stdout().lock();
    writeln!(output, "function,type,ns/call")?;
    macro_rules! bench {
        ($ty:ty, $function:ident) => {{
            let elapsed = measure(|| {
                let _ = black_box($function(
                    black_box(<$ty>::from_f64(0.01)),
                    black_box(<$ty>::from_f64(120.0)),
                    black_box(<$ty>::from_f64(-100.0)),
                    black_box(<$ty>::from_f64(1000.0)),
                    black_box(When::End),
                ));
            });
            writeln!(
                output,
                "{},{},{elapsed:.3}",
                stringify!($function),
                stringify!($ty)
            )?;
        }};
    }
    bench!(f64, fv);
    bench!(f64, pv);
    bench!(f64, pmt);
    bench!(f32, fv);
    bench!(f32, pv);
    bench!(f32, pmt);
    Ok(())
}
