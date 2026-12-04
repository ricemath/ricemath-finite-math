#![expect(
    clippy::cast_possible_truncation,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Check fixture oracles and emit native result bits for the WebAssembly replay.
use ricemath_finite_math::{Error, Float};
use ricemath_finite_math_capi::error_status;
use ricemath_finite_math_wasm::{FUNCTION_NAMES, Fault, call};

fn list(text: &str) -> Vec<f64> {
    text.split(',')
        .map(|v| v.parse::<f64>().expect("fixture number"))
        .collect()
}
fn bits(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn error_tag(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::LengthMismatch { name, .. } => format!("LengthMismatch:{name}"),
        Error::Singular => "Singular".into(),
        Error::NoValue { .. } => "NoValue".into(),
        Error::NoSolution { .. } => "NoSolution".into(),
        _ => format!("{e:?}"),
    }
}
fn details(result: &Result<(), Fault>, name: &str) -> String {
    if !std::env::args().any(|a| a == "--matlab") {
        return String::new();
    }
    let Err(Fault::Core(error)) = result else {
        return "\t-".into();
    };
    let header = include_str!("../../capi/include/ricemath_finite_math.h");
    let prefix = format!("int32_t rm_finite_{name}(");
    let signature = header.split(&prefix).nth(1).expect("C signature");
    let args: Vec<_> = signature
        .split(')')
        .next()
        .expect("arguments")
        .split(',')
        .map(|p| {
            p.split_whitespace()
                .last()
                .expect("argument")
                .trim_start_matches('*')
        })
        .collect();
    let d = ricemath_finite_math_capi::fault_of(error, &args).detail();
    let text = |v: &[core::ffi::c_char]| -> String {
        v.iter()
            .take_while(|&&c| c != 0)
            .map(|&c| char::from(c.to_ne_bytes()[0]))
            .collect()
    };
    format!(
        "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:016x}\t{:016x}\t{}",
        d.code,
        text(&d.field),
        text(&d.reason),
        d.set,
        d.expected,
        d.found,
        d.index,
        d.expected_value.to_bits(),
        d.found_value.to_bits(),
        error
    )
}
fn replay<T: Float>(text: &str, kind: &str, expected: usize) -> (usize, usize) {
    let mut count = 0;
    let mut failed = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9, "fixture columns");
        let function = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == f[0].as_bytes())
            .expect("function");
        let when = match f[2] {
            "begin" => 1,
            "end" | "-" => 0,
            _ => panic!("fixture timing"),
        };
        let args = list(f[3]);
        let mut out = Vec::new();
        let result = call::<T>(function as u32, when, &args, &mut out);
        let valid = match (&result, f[4].strip_prefix("err:")) {
            (Err(Fault::Core(e)), Some(tag)) => error_tag(e) == tag,
            (Ok(()), None) => {
                let oracle = list(f[4]);
                let scale = list(f[5]);
                let k: f64 = f[6].parse().expect("k");
                out.len() == oracle.len()
                    && out.iter().zip(oracle).enumerate().all(|(i, (&y, o))| {
                        let s = scale[if scale.len() == 1 { 0 } else { i }];
                        y.is_finite() && (y - o).abs() <= k * T::EPSILON.to_f64() * s
                    })
            }
            _ => false,
        };
        if !valid {
            eprintln!(
                "{kind} {} case {}: expected {}, got {result:?} {out:?}",
                f[0], f[1], f[4]
            );
            failed += 1;
        }
        let (status, name) = match &result {
            Ok(()) => (0, "-"),
            Err(Fault::Core(e)) => (
                error_status(e),
                match e {
                    Error::InvalidInput { name, .. } | Error::LengthMismatch { name, .. } => *name,
                    _ => "-",
                },
            ),
            Err(Fault::BadCall(_)) => (100, "-"),
        };
        let values = if result.is_ok() {
            bits(&out)
        } else {
            "-".into()
        };
        println!(
            "R\t{kind}\t{}\t{}\t{when}\t{}\t{status}\t{values}\t{name}{}",
            f[0],
            f[1],
            bits(&args),
            details(&result, f[0])
        );
        count += 1;
    }
    assert_eq!(count, expected, "{kind} row count");
    (count, failed)
}
fn main() {
    let (a, af) = replay::<f64>(include_str!("../../tests/fixtures/finite.tsv"), "f64", 3129);
    let (b, bf) = replay::<f32>(
        include_str!("../../tests/fixtures/finite_f32.tsv"),
        "f32",
        3105,
    );
    println!("END {}", a + b);
    if af + bf != 0 {
        std::process::exit(1);
    }
}
