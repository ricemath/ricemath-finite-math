//! Check fixture oracles and emit native result bits for the WebAssembly replay.
use ricemath_finite_math::{Error, Float};
use std::io::{self, Write};
type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;
use ricemath_finite_math_capi::error_status;
use ricemath_finite_math_wasm::{FUNCTION_NAMES, Fault, call};

fn list(text: &str) -> Result<Vec<f64>> {
    text.split(',').map(|v| Ok(v.parse::<f64>()?)).collect()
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
fn details(result: &core::result::Result<(), Fault>, name: &str) -> Result<String> {
    if !std::env::args().any(|a| a == "--matlab") {
        return Ok(String::new());
    }
    let Err(Fault::Core(error)) = result else {
        return Ok("\t-".into());
    };
    let header = include_str!("../../capi/include/ricemath_finite_math.h");
    let prefix = format!("int32_t rm_finite_{name}(");
    let signature = header.split(&prefix).nth(1).ok_or("C signature missing")?;
    let args: Vec<_> = signature
        .split(')')
        .next()
        .ok_or("C arguments missing")?
        .split(',')
        .map(|p| {
            Ok(p.split_whitespace()
                .last()
                .ok_or("C argument missing")?
                .trim_start_matches('*'))
        })
        .collect::<Result<_>>()?;
    let d = ricemath_finite_math_capi::fault_of(error, &args).detail();
    let text = |v: &[core::ffi::c_char]| -> String {
        v.iter()
            .take_while(|&&c| c != 0)
            .map(|&c| char::from(c.to_ne_bytes()[0]))
            .collect()
    };
    Ok(format!(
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
    ))
}
fn valid_result<T: Float>(
    result: &core::result::Result<(), Fault>,
    out: &[f64],
    expected_value: &str,
    scales: &str,
    tolerance: &str,
) -> Result<bool> {
    Ok(match (result, expected_value.strip_prefix("err:")) {
        (Err(Fault::Core(e)), Some(tag)) => error_tag(e) == tag,
        (Ok(()), None) => {
            let oracle = list(expected_value)?;
            let scale = list(scales)?;
            let k: f64 = tolerance.parse()?;
            out.len() == oracle.len()
                && out.iter().zip(oracle).enumerate().all(|(i, (&y, o))| {
                    scale
                        .get(if scale.len() == 1 { 0 } else { i })
                        .is_some_and(|s| {
                            y.is_finite() && (y - o).abs() <= k * T::EPSILON.to_f64() * s
                        })
                })
        }
        _ => false,
    })
}
fn replay<T: Float>(text: &str, kind: &str, expected: usize) -> Result<(usize, usize)> {
    let mut count = 0;
    let mut failed = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let [
            function_name,
            case,
            timing,
            arguments,
            expected_value,
            scales,
            tolerance,
            _,
            _,
        ] = f.as_slice()
        else {
            return Err("fixture needs nine columns".into());
        };
        let function = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == function_name.as_bytes())
            .ok_or("unknown fixture function")?;
        let when = match *timing {
            "begin" => 1,
            "end" | "-" => 0,
            _ => return Err("unknown fixture timing".into()),
        };
        let args = list(arguments)?;
        let mut out = Vec::new();
        let result = call::<T>(u32::try_from(function)?, when, &args, &mut out);
        let valid = valid_result::<T>(&result, &out, expected_value, scales, tolerance)?;
        if !valid {
            writeln!(
                io::stderr(),
                "{kind} {function_name} case {case}: expected {expected_value}, got {result:?} {out:?}"
            )?;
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
        writeln!(
            io::stdout(),
            "R\t{kind}\t{}\t{}\t{when}\t{}\t{status}\t{values}\t{name}{}",
            function_name,
            case,
            bits(&args),
            details(&result, function_name)?
        )?;
        count += 1;
    }
    assert_eq!(count, expected, "{kind} row count");
    Ok((count, failed))
}
fn main() -> Result<()> {
    let (a, af) = replay::<f64>(include_str!("../../tests/fixtures/finite.tsv"), "f64", 3532)?;
    let (b, bf) = replay::<f32>(
        include_str!("../../tests/fixtures/finite_f32.tsv"),
        "f32",
        3508,
    )?;
    writeln!(io::stdout(), "END {}", a + b)?;
    if af + bf != 0 {
        return Err("fixture replay failed".into());
    }
    Ok(())
}
