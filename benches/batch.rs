//! Benchmark harness for the batch API: standard library only, no timing crate.
//!
//! Three ways per row: scalar loop, batch with the scalar kernel, batch with the SIMD kernel. The
//! kernel is chosen once per process, so the kernel ways run in a child process of this binary.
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
type Row = (String, String, String, f64, f64);

fn row(function: &str, ty: &str, size: String, looped: f64, batch: f64) -> Row {
    (function.to_string(), ty.to_string(), size, looped, batch)
}

/// Median of `runs` timings of `f`, in nanoseconds per unit.
fn time_it(runs: usize, units: usize, mut f: impl FnMut()) -> f64 {
    let mut v = Vec::new();
    for _ in 0..runs {
        let t = Instant::now();
        f();
        v.push(t.elapsed().as_secs_f64() * 1e9 / f64::from(u32::try_from(units).unwrap_or(1)));
    }
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

fn mismatch(function: &str, ty: &str, lane: usize) -> Box<dyn StdError> {
    format!("{function} {ty}: batch differs from the scalar loop at lane {lane}").into()
}

trait Float: Copy {
    fn bits(self) -> u64;
    fn from_usize(v: usize) -> Self;
}
impl Float for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
    fn from_usize(v: usize) -> Self {
        Self::from(u32::try_from(v).unwrap_or(0))
    }
}
impl Float for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
    fn from_usize(v: usize) -> Self {
        // Split the bounded input into exactly representable integer halves.
        let high = u16::try_from(v >> 16).unwrap_or(0);
        let low = u16::try_from(v & 0xffff).unwrap_or(0);
        Self::from(high) * 65536.0 + Self::from(low)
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
    let zero = vec![Ok(T::from_usize(0)); lanes];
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
            let mut s = T::from_usize(0);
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
            let mk = |f: &dyn Fn(usize) -> $ty| -> Vec<$ty> { (0..lanes).map(f).collect() };
            let principal = mk(&|k| <$ty>::from_usize(1000 + k));
            let rate = mk(&|k| 0.01 + 0.0001 * <$ty>::from_usize(k) / <$ty>::from_usize(lanes));
            let time = mk(&|k| <$ty>::from_usize(1 + k % 30));
            case::<$ty>(
                &mut $rows,
                ("simple_interest_batch", $name, lanes, $runs),
                |o| {
                    for (o, ((&p, &r), &t)) in
                        o.iter_mut().zip(principal.iter().zip(&rate).zip(&time))
                    {
                        *o = simple_interest(black_box(p), black_box(r), black_box(t));
                    }
                },
                |o| Ok(simple_interest_batch(&principal, &rate, &time, o)?),
            )?;
            let cost = mk(&|k| <$ty>::from_usize(10000 + k));
            let salvage = mk(&|k| <$ty>::from_usize(k % 1000));
            let life: Vec<u32> = (0..lanes)
                .map(|k| 1 + u32::try_from(k % 40).unwrap_or(0))
                .collect();
            case::<$ty>(
                &mut $rows,
                ("straight_line_batch", $name, lanes, $runs),
                |o| {
                    for (o, ((&c, &s), &l)) in
                        o.iter_mut().zip(cost.iter().zip(&salvage).zip(&life))
                    {
                        *o = straight_line(black_box(c), black_box(s), black_box(l));
                    }
                },
                |o| Ok(straight_line_batch(&cost, &salvage, &life, o)?),
            )?;
        }
        for &n in $mats {
            let a: Vec<$ty> = (0..n * n)
                .map(|x| 1.0 / <$ty>::from_usize(1 + x / n + x % n))
                .collect();
            let (mut want, mut got) = (vec![0.0; n * n], vec![0.0; n * n]);
            naive(n, &a, &mut want);
            multiply(n, n, n, &a, &a, &mut got)?;
            if let Some(k) = want
                .iter()
                .zip(&got)
                .position(|(w, g)| w.bits() != g.bits())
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
    for (f, t, s, l, b) in rows {
        writeln!(out, "row\t{f}\t{t}\t{s}\t{l}\t{b}")?;
    }
    Ok(())
}

/// Runs the child with the scalar kernel (`scalar` true) or the default one.
fn run_child(quick: bool, scalar: bool) -> Res<(String, Vec<Row>)> {
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg("--child").args(quick.then_some("--quick"));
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
        f.extend(std::is_x86_feature_detected!("avx2").then_some("avx2"));
        f.extend(std::is_x86_feature_detected!("fma").then_some("fma"));
    }
    #[cfg(target_arch = "aarch64")]
    f.extend(std::arch::is_aarch64_feature_detected!("neon").then_some("neon"));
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
    writeln!(
        s,
        "# Benchmarks of the batch API\n\nRerun with:\n\n```\n# SIMD comparison\ncargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"\n# Scalar only (default features)\ncargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"\n```\n\n\
         Each row is the median of {} runs, in nanoseconds per lane (per output element for `multiply`). \
         `scalar loop` calls the scalar function per lane (a naive triple loop for `multiply`). \
         `batch scalar kernel` runs the batch API with {KERNEL_VAR}=scalar. \
         `batch SIMD kernel` runs it with the kernel chosen at run time. The two kernel ways run in a child \
         process, because the kernel is read once per process. Sizes are 1 000 and 100 000 lanes, and square \
         matrices of 16 and 128 (the `--quick` run uses smaller sizes). Before timing, each way is checked \
         to equal the scalar loop bit for bit.\n\n\
         For lane `k`, simple interest uses `principal = 1000 + k`, \
         `rate = 0.01 + 0.0001 * k / lanes`, and `time = 1 + k % 30`. \
         Straight-line depreciation uses `cost = 10000 + k`, `salvage = k % 1000`, \
         and `life = 1 + k % 40`. Both dense input matrices have entries `1 / (1 + i + j)`.\n\n\
         Machine: {}, {cpus} logical CPUs, features: {}, kernel: {kernel}, {note}\n\n\
         | function | type | size | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |\n|---|---|---|---|---|---|---|",
        if quick { 3 } else { 7 },
        std::env::consts::ARCH,
        features()
    )?;
    let mut slower = Vec::new();
    for ((f, t, z, l, sc), (.., si)) in scalar.iter().zip(&simd) {
        let up = sc / si;
        if up < 1.0 {
            slower.push(format!("{f} {t} {z}"));
        }
        writeln!(
            s,
            "| {f} | {t} | {z} | {l:.3} | {sc:.3} | {si:.3} | {up:.2}x |"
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
    let val = |k: &str| {
        args.iter()
            .position(|a| a == k)
            .and_then(|i| args.get(i + 1))
    };
    let text = report(quick, val("--note").map_or("", String::as_str))?;
    match val("--write") {
        Some(p) => std::fs::write(p, &text)?,
        None => std::io::stdout().lock().write_all(text.as_bytes())?,
    }
    Ok(())
}
