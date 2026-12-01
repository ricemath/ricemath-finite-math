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
use core::error::Error as StdError;
use core::fmt::Write as _;
use core::hint::black_box;
use ricemath_finite_math::batch::{batch_kernel, simple_interest_batch, straight_line_batch};
use ricemath_finite_math::{Error, multiply, simple_interest, straight_line};
use std::io::Write as _;
use std::process::Command;
use std::time::Instant;

type Res<T> = Result<T, Box<dyn StdError>>;
type Out<T> = [Result<T, Error>];

const KERNEL_VAR: &str = "RICEMATH_FINITE_MATH_BATCH_KERNEL";

/// One measured row: function, type, size, scalar loop and batch ns per lane.
struct Row {
    function: String,
    ty: String,
    size: String,
    looped: f64,
    batch: f64,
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

/// Median of `runs` timings of `f`, in nanoseconds per unit.
fn time_it(runs: usize, units: usize, mut f: impl FnMut()) -> f64 {
    let mut v = Vec::new();
    for _ in 0..runs {
        let t = Instant::now();
        f();
        v.push(t.elapsed().as_secs_f64() * 1e9 / units as f64);
    }
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

fn mismatch(function: &str, ty: &str, lane: usize) -> Box<dyn StdError> {
    format!("{function} {ty}: batch differs from the scalar loop at lane {lane}").into()
}

trait Float: Copy {
    fn bits(self) -> u64;
    fn from_f64(v: f64) -> Self;
}
impl Float for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
    fn from_f64(v: f64) -> Self {
        v
    }
}
impl Float for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
    fn from_f64(v: f64) -> Self {
        v as f32
    }
}

fn same<T: Float>(a: &Result<T, Error>, b: &Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.bits() == y.bits(),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

/// Checks `batch` against `looped` bit for bit, then times both.
fn case<T: Float>(
    rows: &mut Vec<Row>,
    (f, ty, lanes, runs): (&str, &str, usize, usize),
    looped: impl Fn(&mut Out<T>),
    batch: impl Fn(&mut Out<T>) -> Res<()>,
) -> Res<()> {
    let zero = vec![Ok(T::from_f64(0.0)); lanes];
    let (mut want, mut got) = (zero.clone(), zero);
    looped(&mut want);
    batch(&mut got)?;
    if let Some(k) = want.iter().zip(&got).position(|(w, g)| !same(w, g)) {
        return Err(mismatch(f, ty, k));
    }
    let l = time_it(runs, lanes, || looped(&mut want));
    let b = time_it(runs, lanes, || {
        let _ = batch(&mut got);
    });
    rows.push(row(f, ty, lanes.to_string(), l, b));
    Ok(())
}

/// Dense `n x n` product by the naive triple loop; the baseline for `multiply`.
fn naive<T: Float + core::ops::Mul<Output = T> + core::ops::AddAssign>(
    n: usize,
    a: &[T],
    out: &mut [T],
) {
    for i in 0..n {
        for j in 0..n {
            let mut s = T::from_f64(0.0);
            for l in 0..n {
                if let (Some(&x), Some(&y)) = (a.get(i * n + l), a.get(l * n + j)) {
                    s += x * y;
                }
            }
            if let Some(o) = out.get_mut(i * n + j) {
                *o = s;
            }
        }
    }
}

macro_rules! bench_type {
    ($ty:ident, $name:expr, $sizes:expr, $mats:expr, $runs:expr, $rows:expr) => {{
        for &lanes in $sizes {
            let c = ($name, lanes, $runs);
            let mk = |f: &dyn Fn(usize) -> f64| -> Vec<$ty> {
                (0..lanes).map(|k| <$ty>::from_f64(f(k))).collect()
            };
            let principal = mk(&|k| (1000 + k) as f64);
            let rate = mk(&|k| 0.01 + 0.0001 * k as f64 / lanes as f64);
            let time = mk(&|k| (1 + k % 30) as f64);
            case::<$ty>(
                &mut $rows,
                ("simple_interest_batch", c.0, c.1, c.2),
                |o| {
                    for (o, ((&p, &r), &t)) in
                        o.iter_mut().zip(principal.iter().zip(&rate).zip(&time))
                    {
                        *o = simple_interest(black_box(p), black_box(r), black_box(t));
                    }
                },
                |o| {
                    Ok(simple_interest_batch(
                        black_box(&principal),
                        black_box(&rate),
                        black_box(&time),
                        o,
                    )?)
                },
            )?;
            let cost = mk(&|k| (10000 + k) as f64);
            let salvage = mk(&|k| (k % 1000) as f64);
            let life: Vec<u32> = (0..lanes).map(|k| 1 + (k % 40) as u32).collect();
            case::<$ty>(
                &mut $rows,
                ("straight_line_batch", c.0, c.1, c.2),
                |o| {
                    for (o, ((&c, &s), &l)) in
                        o.iter_mut().zip(cost.iter().zip(&salvage).zip(&life))
                    {
                        *o = straight_line(black_box(c), black_box(s), black_box(l));
                    }
                },
                |o| {
                    Ok(straight_line_batch(
                        black_box(&cost),
                        black_box(&salvage),
                        black_box(&life),
                        o,
                    )?)
                },
            )?;
        }
        for &n in $mats {
            let a: Vec<$ty> = (0..n * n)
                .map(|x| <$ty>::from_f64(1.0 / (1.0 + (x / n) as f64 + (x % n) as f64)))
                .collect();
            let (mut want, mut got) = (vec![0.0; n * n], vec![0.0; n * n]);
            naive(n, &a, &mut want);
            multiply(n, n, n, &a, &a, &mut got)?;
            if let Some(k) = want
                .iter()
                .zip(&got)
                .position(|(w, g)| w.to_bits() != g.to_bits())
            {
                return Err(mismatch("multiply", $name, k));
            }
            let looped = time_it($runs, n * n, || naive(n, black_box(&a), &mut want));
            let batch = time_it($runs, n * n, || {
                let _ = multiply(n, n, n, black_box(&a), black_box(&a), &mut got);
            });
            $rows.push(row("multiply", $name, format!("{n}x{n}"), looped, batch));
        }
    }};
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
        std::io::stderr().lock().write_all(&output.stderr)?;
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
    writeln!(
        s,
        "Rerun with:\n\n```\ncargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"\n```\n"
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
        "| function | type | size | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |\n|---|---|---|---|---|---|---|"
    )?;
    let mut slower = Vec::new();
    for (a, b) in scalar.iter().zip(&simd) {
        let up = a.batch / b.batch;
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
    let (mut path, mut note) = (None, String::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--write" => path = it.next().cloned(),
            "--note" => note = it.next().cloned().unwrap_or_default(),
            _ => {}
        }
    }
    let text = report(quick, &note).unwrap_or_else(|e| {
        let _ = writeln!(std::io::stderr().lock(), "benchmark failed: {e}");
        std::process::exit(1)
    });
    match path {
        Some(p) => std::fs::write(p, &text)?,
        None => std::io::stdout().lock().write_all(text.as_bytes())?,
    }
    Ok(())
}
