//! Benchmark harness for the batch API: standard library only, no timing crate.
//!
//! Three ways per row: the scalar function in a loop, the batch API with the scalar kernel and the
//! batch API with the SIMD kernel. The kernel is chosen once per process, so the two kernel ways run
//! in a child process of this binary.
#![expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "the problem sets are small and the f32 sets round on purpose"
)]
use ricemath_finite_math::batch::{batch_kernel, simple_interest_batch, straight_line_batch};
use ricemath_finite_math::{Error, multiply, simple_interest, straight_line};
use core::error::Error as StdError;
use core::fmt::Write as _;
use core::hint::black_box;
use std::io::Write as _;
use std::process::Command;
use std::time::Instant;

type Res<T> = Result<T, Box<dyn StdError>>;

const KERNEL_VAR: &str = "RICEMATH_FINITE_MATH_BATCH_KERNEL";

/// One measured row: function, type, size, scalar loop and batch ns per lane.
struct Row {
    function: String,
    ty: String,
    size: String,
    looped: f64,
    batch: f64,
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

/// Median of `runs` timings of `f`, in nanoseconds per unit.
fn time_it(runs: usize, units: usize, mut f: impl FnMut()) -> f64 {
    let mut v = Vec::new();
    for _ in 0..runs {
        let t = Instant::now();
        f();
        v.push(t.elapsed().as_secs_f64() * 1e9 / units as f64);
    }
    median(v)
}

fn mismatch(function: &str, ty: &str, lane: usize) -> Box<dyn StdError> {
    format!("{function} {ty}: batch differs from the scalar loop at lane {lane}").into()
}

macro_rules! bench_type {
    ($ty:ident, $name:expr, $sizes:expr, $mats:expr, $runs:expr, $rows:expr) => {{
        for &lanes in $sizes {
            let principal: Vec<$ty> = (0..lanes).map(|k| (1000 + k) as $ty).collect();
            let rate: Vec<$ty> = (0..lanes)
                .map(|k| <$ty as ToBits>::from_f64(0.01 + 0.0001 * k as f64 / lanes as f64))
                .collect();
            let time: Vec<$ty> = (0..lanes).map(|k| (1 + k % 30) as $ty).collect();
            let mut want: Vec<Result<$ty, Error>> = vec![Ok(0.0); lanes];
            let mut got: Vec<Result<$ty, Error>> = vec![Ok(0.0); lanes];
            let run_loop = |out: &mut Vec<Result<$ty, Error>>| {
                for k in 0..lanes {
                    if let (Some(o), Some(&p), Some(&r), Some(&t)) =
                        (out.get_mut(k), principal.get(k), rate.get(k), time.get(k))
                    {
                        *o = simple_interest(black_box(p), black_box(r), black_box(t));
                    }
                }
            };
            run_loop(&mut want);
            simple_interest_batch(&principal, &rate, &time, &mut got)?;
            for (k, (w, g)) in want.iter().zip(&got).enumerate() {
                if !same(w, g) {
                    return Err(mismatch("simple_interest_batch", $name, k));
                }
            }
            let looped = time_it($runs, lanes, || run_loop(&mut want));
            let batch = time_it($runs, lanes, || {
                let _ = simple_interest_batch(
                    black_box(&principal),
                    black_box(&rate),
                    black_box(&time),
                    &mut got,
                );
            });
            $rows.push(row(
                "simple_interest_batch",
                $name,
                lanes.to_string(),
                looped,
                batch,
            ));

            let cost: Vec<$ty> = (0..lanes).map(|k| (10000 + k) as $ty).collect();
            let salvage: Vec<$ty> = (0..lanes).map(|k| (k % 1000) as $ty).collect();
            let life: Vec<u32> = (0..lanes).map(|k| 1 + (k % 40) as u32).collect();
            let run_loop = |out: &mut Vec<Result<$ty, Error>>| {
                for k in 0..lanes {
                    if let (Some(o), Some(&c), Some(&s), Some(&l)) =
                        (out.get_mut(k), cost.get(k), salvage.get(k), life.get(k))
                    {
                        *o = straight_line(black_box(c), black_box(s), black_box(l));
                    }
                }
            };
            run_loop(&mut want);
            straight_line_batch(&cost, &salvage, &life, &mut got)?;
            for (k, (w, g)) in want.iter().zip(&got).enumerate() {
                if !same(w, g) {
                    return Err(mismatch("straight_line_batch", $name, k));
                }
            }
            let looped = time_it($runs, lanes, || run_loop(&mut want));
            let batch = time_it($runs, lanes, || {
                let _ = straight_line_batch(
                    black_box(&cost),
                    black_box(&salvage),
                    black_box(&life),
                    &mut got,
                );
            });
            $rows.push(row(
                "straight_line_batch",
                $name,
                lanes.to_string(),
                looped,
                batch,
            ));
        }
        for &n in $mats {
            let a: Vec<$ty> = (0..n * n)
                .map(|x| <$ty as ToBits>::from_f64(1.0 / (1.0 + (x / n) as f64 + (x % n) as f64)))
                .collect();
            let mut want: Vec<$ty> = vec![0.0; n * n];
            let mut got: Vec<$ty> = vec![0.0; n * n];
            let naive = |out: &mut Vec<$ty>| {
                for i in 0..n {
                    for j in 0..n {
                        let mut s: $ty = 0.0;
                        for l in 0..n {
                            s += a.get(i * n + l).copied().unwrap_or(0.0)
                                * a.get(l * n + j).copied().unwrap_or(0.0);
                        }
                        if let Some(o) = out.get_mut(i * n + j) {
                            *o = s;
                        }
                    }
                }
            };
            naive(&mut want);
            multiply(n, n, n, &a, &a, &mut got)?;
            for (k, (w, g)) in want.iter().zip(&got).enumerate() {
                if w.to_bits() != g.to_bits() {
                    return Err(mismatch("multiply", $name, k));
                }
            }
            let looped = time_it($runs, n * n, || naive(black_box(&mut want)));
            let batch = time_it($runs, n * n, || {
                let _ = multiply(n, n, n, black_box(&a), black_box(&a), &mut got);
            });
            $rows.push(row("multiply", $name, format!("{n}x{n}"), looped, batch));
        }
    }};
}

fn same<T: Copy + ToBits>(a: &Result<T, Error>, b: &Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.bits() == y.bits(),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

trait ToBits {
    fn bits(&self) -> u64;
    fn from_f64(v: f64) -> Self;
}
impl ToBits for f64 {
    fn bits(&self) -> u64 {
        self.to_bits()
    }
    fn from_f64(v: f64) -> Self {
        v
    }
}
impl ToBits for f32 {
    fn bits(&self) -> u64 {
        u64::from(self.to_bits())
    }
    fn from_f64(v: f64) -> Self {
        v as f32
    }
}

fn row(function: &str, ty: &str, size: String, looped: f64, batch: f64) -> Row {
    Row {
        function: function.to_string(),
        ty: ty.to_string(),
        size,
        looped,
        batch,
    }
}

/// Measures every row in this process.
fn measure(quick: bool) -> Res<Vec<Row>> {
    let (sizes, mats, runs): (&[usize], &[usize], usize) = if quick {
        (&[1_000, 10_000], &[16, 32], 3)
    } else {
        (&[1_000, 100_000], &[16, 128], 7)
    };
    let mut rows = Vec::new();
    bench_type!(f64, "f64", sizes, mats, runs, rows);
    bench_type!(f32, "f32", sizes, mats, runs, rows);
    Ok(rows)
}

/// Child mode: print `kernel` and one `row` line per measurement.
fn child(quick: bool) -> Res<()> {
    let rows = measure(quick)?;
    let mut out = std::io::stdout().lock();
    writeln!(out, "kernel\t{}", batch_kernel())?;
    for r in rows {
        writeln!(
            out,
            "row\t{}\t{}\t{}\t{}\t{}",
            r.function, r.ty, r.size, r.looped, r.batch
        )?;
    }
    Ok(())
}

/// Runs the child with the scalar kernel (`scalar` true) or the default one.
fn run_child(quick: bool, scalar: bool) -> Res<(String, Vec<Row>)> {
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg("--child");
    if quick {
        cmd.arg("--quick");
    }
    if scalar {
        cmd.env(KERNEL_VAR, "scalar");
    } else {
        cmd.env_remove(KERNEL_VAR);
    }
    let output = cmd.output()?;
    if !output.status.success() {
        let mut err = std::io::stderr().lock();
        err.write_all(&output.stderr)?;
        return Err("a child run failed".into());
    }
    let text = String::from_utf8(output.stdout)?;
    let mut kernel = String::new();
    let mut rows = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            ["kernel", k] => kernel = (*k).to_string(),
            ["row", func, ty, size, l, b] => {
                rows.push(row(func, ty, (*size).to_string(), l.parse()?, b.parse()?));
            }
            _ => return Err("unreadable child line".into()),
        }
    }
    Ok((kernel, rows))
}

fn features() -> String {
    let mut f: Vec<&str> = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            f.push("avx2");
        }
        if std::is_x86_feature_detected!("fma") {
            f.push("fma");
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        if std::arch::is_aarch64_feature_detected!("neon") {
            f.push("neon");
        }
    }
    if f.is_empty() {
        "none".to_string()
    } else {
        f.join(", ")
    }
}

fn report(quick: bool, note: &str) -> Res<String> {
    let (_, scalar) = run_child(quick, true)?;
    let (kernel, simd) = run_child(quick, false)?;
    let cpus = std::thread::available_parallelism().map_or(1, usize::from);
    let mut s = String::new();
    writeln!(s, "# Benchmarks of the batch API\n")?;
    writeln!(s, "Rerun with:\n")?;
    writeln!(
        s,
        "```\ncargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"\n```\n"
    )?;
    writeln!(
        s,
        "Each row is the median of {} runs, in nanoseconds per lane (per output element for `multiply`). \
         `scalar loop` calls the scalar function per lane (a naive triple loop for `multiply`). \
         `batch scalar kernel` runs the batch API with {KERNEL_VAR}=scalar. \
         `batch SIMD kernel` runs it with the kernel chosen at run time. The two kernel ways run in a child \
         process, because the kernel is read once per process. Sizes are 1 000 and 100 000 lanes, and square \
         matrices of 16 and 128 (the `--quick` run uses smaller sizes). Before timing, each way is checked \
         to equal the scalar loop bit for bit.\n",
        if quick { 3 } else { 7 }
    )?;
    writeln!(
        s,
        "Machine: {}, {cpus} logical CPUs, features: {}, kernel: {kernel}, {note}\n",
        std::env::consts::ARCH,
        features()
    )?;
    writeln!(
        s,
        "| function | type | size | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |"
    )?;
    writeln!(s, "|---|---|---|---|---|---|---|")?;
    let mut slower = Vec::new();
    for (a, b) in scalar.iter().zip(&simd) {
        let up = b.batch.recip() * a.batch;
        if up < 1.0 {
            slower.push(format!("{} {} {}", a.function, a.ty, a.size));
        }
        writeln!(
            s,
            "| {} | {} | {} | {:.3} | {:.3} | {:.3} | {up:.2}x |",
            a.function, a.ty, a.size, a.looped, a.batch, b.batch
        )?;
    }
    writeln!(s)?;
    if !slower.is_empty() {
        writeln!(
            s,
            "The SIMD kernel is slower than the scalar kernel for: {}.\n",
            slower.join("; ")
        )?;
    }
    writeln!(
        s,
        "The numbers vary per machine. The gate does not compare them. Every result equals the scalar code bit for bit on every target."
    )?;
    Ok(s)
}

fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let quick = args.iter().any(|a| a == "--quick");
    if args.iter().any(|a| a == "--child") {
        return child(quick);
    }
    let mut path = None;
    let mut note = String::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--write" => path = it.next().cloned(),
            "--note" => note = it.next().cloned().unwrap_or_default(),
            _ => {}
        }
    }
    let text = match report(quick, &note) {
        Ok(t) => t,
        Err(e) => {
            let mut err = std::io::stderr().lock();
            writeln!(err, "benchmark failed: {e}")?;
            std::process::exit(1);
        }
    };
    match path {
        Some(p) => std::fs::write(p, &text)?,
        None => std::io::stdout().lock().write_all(text.as_bytes())?,
    }
    Ok(())
}
