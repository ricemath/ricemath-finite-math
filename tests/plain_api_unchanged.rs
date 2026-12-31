//! Plain API pins. Regenerate deliberately with:
//! `bash tools/oracle/gen_plain_api.sh`
//! The generator captures this test's stdout; tests never write the pin file.
use ricemath_finite_math::{self as fm, Error, Float, When};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap()
}

fn compact(text: &str) -> String {
    text.split_whitespace().collect()
}

// The source parser visits declarations, not rustdoc examples or private functions.
fn signatures() -> BTreeMap<String, String> {
    let mut pins = BTreeMap::new();
    for entry in fs::read_dir(Path::new(ROOT).join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let source = source.split("#[cfg(test)]").next().unwrap();
        let source = source
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        for declaration in source.split("pub fn ").skip(1) {
            let signature = declaration.split('{').next().unwrap();
            let name = signature.split(['<', '(']).next().unwrap();
            let module = path.file_stem().unwrap().to_str().unwrap();
            pins.insert(format!("rust:{module}::{name}"), compact(signature));
        }
        if path.ends_with("float.rs") {
            let public_trait = source.split("pub trait Float").nth(1).unwrap();
            let public_trait = public_trait.split("\n}").next().unwrap();
            for declaration in public_trait.split("fn ").skip(1) {
                let signature = declaration.split(';').next().unwrap();
                let name = signature.split('(').next().unwrap();
                pins.insert(format!("rust:Float::{name}"), compact(signature));
            }
        }
    }
    for declaration in read("src/lib.rs").split("pub ").skip(1) {
        if declaration.starts_with("use ") || declaration.starts_with("mod ") {
            let signature = compact(declaration.split(';').next().unwrap());
            if let Some((module, names)) = signature.split_once("::{") {
                for name in names
                    .trim_end_matches('}')
                    .split(',')
                    .filter(|name| !name.is_empty())
                {
                    let export = format!("{module}::{name}");
                    pins.insert(format!("export:{export}"), export);
                }
            } else {
                pins.insert(format!("export:{signature}"), signature);
            }
        }
    }
    let header = read("capi/include/ricemath_finite_math.h");
    for line in header
        .lines()
        .filter(|line| line.contains("rm_finite_") && line.ends_with(';') && line.contains('('))
    {
        let start = line.find("rm_finite_").unwrap();
        let name = line.get(start..).unwrap().split('(').next().unwrap();
        pins.insert(format!("c:{name}"), compact(line));
    }
    pins
}

fn scalar_cases<T: Float>(case: u32) -> Vec<(&'static str, Result<T, Error>)> {
    let v = T::from_f64;
    let shift = f64::from(case);
    let r = v(0.02 + shift * 0.01);
    let n = v(12.0 + shift);
    let principal = v(1000.0 + shift * 100.0);
    let payment = v(-100.0 - shift * 10.0);
    let when = if case == 1 { When::Begin } else { When::End };
    let flows = [-principal, v(400.0), v(500.0), v(600.0)];
    let matrix = [v(2.0 + shift), v(1.0), v(1.0), v(3.0)];
    let mut work = [T::ZERO; 4];
    vec![
        ("fv", fm::fv(r, n, payment, principal, when)),
        ("pv", fm::pv(r, n, payment, v(100.0), when)),
        ("pmt", fm::pmt(r, n, principal, v(100.0), when)),
        ("nper", fm::nper(r, payment, principal, v(100.0), when)),
        ("rate", fm::rate(n, payment, principal, v(100.0), when)),
        ("ipmt", fm::ipmt(r, 2 + case, n, principal, v(100.0), when)),
        ("ppmt", fm::ppmt(r, 2 + case, n, principal, v(100.0), when)),
        ("simple_interest", fm::simple_interest(principal, r, n)),
        ("compound_amount", fm::compound_amount(principal, r, 12, n)),
        ("continuous_amount", fm::continuous_amount(principal, r, n)),
        ("effective_rate", fm::effective_rate(r, 12)),
        ("nominal_rate", fm::nominal_rate(r, 12)),
        ("time_to_multiple", fm::time_to_multiple(r, v(2.0 + shift))),
        ("annuity_pv", fm::annuity_pv(r, n, -payment, when)),
        ("annuity_fv", fm::annuity_fv(r, n, -payment, when)),
        (
            "growing_annuity_pv",
            fm::growing_annuity_pv(r, v(0.01), n, -payment),
        ),
        ("perpetuity", fm::perpetuity(r, -payment, when)),
        (
            "growing_perpetuity",
            fm::growing_perpetuity(r, v(0.01), -payment),
        ),
        (
            "sinking_fund_payment",
            fm::sinking_fund_payment(r, n, principal, when),
        ),
        (
            "balance_after",
            fm::balance_after(r, 12, principal, 2 + case),
        ),
        ("total_interest", fm::total_interest(r, 12, principal)),
        ("total_paid", fm::total_paid(r, 12, principal)),
        ("straight_line", fm::straight_line(principal, v(100.0), 5)),
        (
            "declining_balance",
            fm::declining_balance(principal, v(100.0), 5, 1 + case),
        ),
        (
            "double_declining_balance",
            fm::double_declining_balance(principal, v(100.0), 5, 1 + case),
        ),
        (
            "sum_of_years_digits",
            fm::sum_of_years_digits(principal, v(100.0), 5, 1 + case),
        ),
        ("npv", fm::npv(r, &flows)),
        ("irr", fm::irr(&flows)),
        ("mirr", fm::mirr(&flows, r, v(0.01))),
        ("determinant", fm::determinant(2, &matrix, &mut work)),
    ]
}

fn helper_cases<T: Float>(case: u32) -> Vec<(&'static str, T)> {
    let v = T::from_f64(0.5 + f64::from(case) * 0.5);
    vec![
        ("Float::from_f64", v),
        ("Float::from_u32", T::from_u32(case + 1)),
        ("Float::abs", (-v).abs()),
        ("Float::sqrt", v.sqrt()),
        ("Float::ln", v.ln()),
        ("Float::ln_1p", v.ln_1p()),
        ("Float::exp", v.exp()),
        ("Float::exp_m1", v.exp_m1()),
        ("Float::powf", v.powf(T::from_f64(1.5))),
        (
            "When::factor",
            if case == 1 { When::Begin } else { When::End }.factor(),
        ),
    ]
}

fn snapshot() -> BTreeMap<String, String> {
    let mut pins = signatures();
    for case in 0..3 {
        for (name, result) in scalar_cases::<f64>(case) {
            pins.insert(
                format!("bits:{name}:f64:{case}"),
                format!(
                    "{:016x}",
                    result
                        .unwrap_or_else(|error| panic!("{name} f64 case {case}: {error}"))
                        .to_bits()
                ),
            );
        }
        for (name, result) in helper_cases::<f64>(case) {
            pins.insert(
                format!("bits:{name}:f64:{case}"),
                format!("{:016x}", result.to_bits()),
            );
        }
        for (name, result) in helper_cases::<f32>(case) {
            pins.insert(
                format!("bits:{name}:f32:{case}"),
                format!("{:08x}", result.to_bits()),
            );
        }
        for (name, result) in scalar_cases::<f32>(case) {
            pins.insert(
                format!("bits:{name}:f32:{case}"),
                format!(
                    "{:08x}",
                    result
                        .unwrap_or_else(|error| panic!("{name} f32 case {case}: {error}"))
                        .to_bits()
                ),
            );
        }
    }
    for case in 0..3 {
        let v64 = 0.5 + f64::from(case) * 0.5;
        let v32 = <f32 as Float>::from_f64(v64);
        pins.insert(
            format!("bits:Float::to_f64:f64:{case}"),
            format!("{:016x}", Float::to_f64(v64).to_bits()),
        );
        pins.insert(
            format!("bits:Float::to_f64:f32:{case}"),
            format!("{:016x}", Float::to_f64(v32).to_bits()),
        );
        for (ty, is_nan, is_finite, stochastic) in [
            (
                "f64",
                Float::is_nan(v64),
                Float::is_finite(v64),
                fm::is_row_stochastic(1, &[1.0_f64], v64).unwrap(),
            ),
            (
                "f32",
                Float::is_nan(v32),
                Float::is_finite(v32),
                fm::is_row_stochastic(1, &[1.0_f32], v32).unwrap(),
            ),
        ] {
            pins.insert(
                format!("bits:Float::is_nan:{ty}:{case}"),
                u8::from(is_nan).to_string(),
            );
            pins.insert(
                format!("bits:Float::is_finite:{ty}:{case}"),
                u8::from(is_finite).to_string(),
            );
            pins.insert(
                format!("bits:is_row_stochastic:{ty}:{case}"),
                u8::from(stochastic).to_string(),
            );
        }
    }
    pins
}

fn differences(
    pinned: &BTreeMap<String, String>,
    current: &BTreeMap<String, String>,
) -> Vec<String> {
    pinned
        .iter()
        .filter(|(name, value)| current.get(*name) != Some(*value))
        .map(|(name, _)| name.clone())
        .collect()
}

#[test]
fn plain_signatures_and_results_are_unchanged() {
    let pinned: BTreeMap<_, _> = read("tests/data/plain_api.txt")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let (name, value) = line.split_once('\t').unwrap();
            (name.to_owned(), value.to_owned())
        })
        .collect();
    assert!(!pinned.is_empty(), "plain API pins are missing");
    let changed = differences(&pinned, &snapshot());
    assert!(
        changed.is_empty(),
        "changed or missing plain functions: {changed:?}"
    );
}

#[test]
fn changed_missing_and_added_functions() {
    let pinned: BTreeMap<String, String> = BTreeMap::from([
        ("rust:fv".into(), "signature".into()),
        ("bits:pv:f64:0".into(), "1234".into()),
    ]);
    for name in pinned.keys() {
        let mut current = pinned.clone();
        current.insert(name.clone(), "changed".into());
        assert_eq!(differences(&pinned, &current), core::slice::from_ref(name));
        current.remove(name);
        assert_eq!(differences(&pinned, &current), core::slice::from_ref(name));
    }
    let mut current = pinned.clone();
    current.insert("rust:new_function".into(), "new".into());
    assert_eq!(differences(&pinned, &current), Vec::<String>::new());
}

#[test]
fn scope_covers_every_public_function() {
    let document = read("docs/uncertainty-scope.md");
    for name in signatures().keys().filter(|name| name.starts_with("rust:")) {
        let entry = format!("| `{}` |", name.trim_start_matches("rust:"));
        let row = document.lines().find(|line| line.starts_with(&entry));
        assert!(
            row.is_some_and(|row| row.contains("in scope") || row.contains("out of scope:")),
            "missing scope or reason: {name}"
        );
    }
}

#[test]
#[ignore = "stdout for the explicit pin generator only"]
fn emit_snapshot() {
    for (name, value) in snapshot() {
        println!("PIN\t{name}\t{value}");
    }
}

// Given Cargo.toml names libm, when it is read, then the version is exactly `=0.2.16`,
// so that the plain calls above give the same bits in every build.
#[test]
fn libm_pin_is_exact_in_manifest() {
    let text = read("Cargo.toml");
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("libm") && l.contains('='))
        .expect("Cargo.toml names libm");
    assert!(
        line.starts_with("libm = \"=0.2.16\""),
        "libm must be pinned exactly as =0.2.16, found: {line}"
    );
}
