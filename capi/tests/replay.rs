//! Replay fixture inputs through the core and the exported C boundary.
use ricemath_finite_math::{self as core_math, Error, Float, When};
use ricemath_finite_math_capi as capi;
use std::{collections::BTreeMap, time::Instant};

// The C argument names of each function in header order, written here and not taken from the crate.
#[cfg(test)]
fn arg_list(function: &str) -> &'static [&'static str] {
    match function {
        "fv" => &["rate", "nper", "pmt", "pv", "when", "out"],
        "pv" => &["rate", "nper", "pmt", "fv", "when", "out"],
        "pmt" => &["rate", "nper", "pv", "fv", "when", "out"],
        "nper" => &["rate", "pmt", "pv", "fv", "when", "out"],
        "rate" => &["nper", "pmt", "pv", "fv", "when", "out"],
        "ipmt" | "ppmt" => &["rate", "per", "nper", "pv", "fv", "when", "out"],
        "npv" => &["rate", "values", "count", "out"],
        "irr" => &["values", "count", "out"],
        "mirr" => &["values", "count", "finance_rate", "reinvest_rate", "out"],
        "simple_interest" => &["principal", "rate", "time", "out"],
        "compound_amount" => &[
            "principal",
            "annual_rate",
            "periods_per_year",
            "years",
            "out",
        ],
        "continuous_amount" => &["principal", "annual_rate", "years", "out"],
        "effective_rate" => &["nominal_rate", "periods_per_year", "out"],
        "nominal_rate" => &["effective_rate", "periods_per_year", "out"],
        "time_to_multiple" => &["rate", "multiple", "out"],
        "annuity_pv" | "annuity_fv" => &["rate", "nper", "payment", "when", "out"],
        "growing_annuity_pv" => &["rate", "growth", "nper", "payment", "out"],
        "perpetuity" => &["rate", "payment", "when", "out"],
        "growing_perpetuity" => &["rate", "growth", "payment", "out"],
        "sinking_fund_payment" => &["rate", "nper", "future_value", "when", "out"],
        "straight_line" => &["cost", "salvage", "life", "out"],
        "declining_balance" | "double_declining_balance" | "sum_of_years_digits" => {
            &["cost", "salvage", "life", "period", "out"]
        }
        "balance_after" => &["rate", "nper", "principal", "k", "out"],
        "total_interest" | "total_paid" | "schedule" => &["rate", "nper", "principal", "out"],
        "add" => &["rows", "cols", "a", "b", "out"],
        "multiply" => &["m", "k", "p", "a", "b", "out"],
        "power" => &["n", "a", "e", "out", "work"],
        "determinant" => &["n", "a", "work", "out"],
        "solve" => &["n", "a", "b", "x", "work"],
        "inverse" => &["n", "a", "out", "work"],
        "is_row_stochastic" => &["n", "p", "tol", "out"],
        "distribution_after" => &["n", "p", "start", "steps", "out", "work"],
        "stationary_distribution" => &["n", "p", "out", "work"],
        "fundamental_matrix" | "expected_steps" => &["t", "q", "out", "work"],
        "absorption_probabilities" => &["t", "a", "q", "r", "out", "work"],
        other => panic!("no argument list for {other}"),
    }
}

// The expected code: kind + 256 * (position + 1), from the core error and the list above.
#[cfg(test)]
fn expected_code(function: &str, error: &Error) -> i32 {
    let (kind, name) = match error {
        Error::InvalidInput { name, .. } => (1, Some(*name)),
        Error::LengthMismatch { name, .. } => (2, Some(*name)),
        Error::Singular => (3, None),
        Error::NoValue { .. } => (4, None),
        Error::NoSolution { .. } => (5, None),
        _ => (8, None),
    };
    let position = name
        .and_then(|n| arg_list(function).iter().position(|a| *a == n))
        .map_or(0, |i| i32::try_from(i + 1).unwrap());
    kind + 256 * position
}

// Initialize every field with repeated bytes without inspecting raw struct storage.
fn filled_detail(byte: u8) -> capi::RmFiniteErrorDetail {
    capi::RmFiniteErrorDetail {
        code: i32::from_ne_bytes([byte; 4]),
        set: u32::from_ne_bytes([byte; 4]),
        expected: u64::from_ne_bytes([byte; 8]),
        found: u64::from_ne_bytes([byte; 8]),
        index: u64::from_ne_bytes([byte; 8]),
        expected_value: f64::from_ne_bytes([byte; 8]),
        found_value: f64::from_ne_bytes([byte; 8]),
        field: [core::ffi::c_char::from_ne_bytes([byte]); 32],
        reason: [core::ffi::c_char::from_ne_bytes([byte]); 128],
    }
}

fn check_detail(function: &str, error: Option<&Error>, detail: &capi::RmFiniteErrorDetail) {
    let expected = error.map_or_else(
        || filled_detail(0),
        |e| capi::fault_of(e, arg_list(function)).detail(),
    );
    assert_eq!(*detail, expected, "{function}: detail");
    assert_eq!(
        detail.expected_value.to_bits(),
        expected.expected_value.to_bits()
    );
    assert_eq!(detail.found_value.to_bits(), expected.found_value.to_bits());
}

fn count(value: f64) -> u32 {
    assert!(value >= 0.0 && value.fract() == 0.0 && value <= f64::from(u32::MAX));
    if value == 0.0 {
        return 0;
    }
    let parsed = value.to_string().parse();
    assert!(parsed.is_ok(), "integer fixture argument");
    parsed.unwrap_or_default()
}

// Each argument pattern builds both calls, including the C pointer/length pair for slices.
macro_rules! scalar_replays {
    ($($module:ident::$name:ident, $c64:ident, $c32:ident => [$($args:tt)*];)+) => {
        scalar_replays!(@test scalar_f64, f64, "finite.tsv",
            include_str!("../../tests/fixtures/finite.tsv"), 2993;
            $($module::$name, $c64 => [$($args)*];)+);
        scalar_replays!(@test scalar_f32, f32, "finite_f32.tsv",
            include_str!("../../tests/fixtures/finite_f32.tsv"), 2969;
            $($module::$name, $c32 => [$($args)*];)+);
    };
    (@test $test:ident, $ty:ident, $file:literal, $text:expr, $expected:literal;
        $($module:ident::$name:ident, $c:ident => [$($args:tt)*];)+) => {
        #[test]
        fn $test() {
            let started = Instant::now();
            let mut rows = 0;
            let mut errors = 0;
            let mut counts = BTreeMap::new();
            let mut failures = Vec::new();
            for line in $text.lines() {
                if line.starts_with('#') || line.starts_with("function\t") || line.is_empty() {
                    continue;
                }
                let fields: Vec<_> = line.split('\t').take(4).collect();
                assert_eq!(fields.len(), 4, "{}: malformed row", $file);
                let function = fields[0];
                // Other fixture functions belong to the schedule and matrix replay.
                if !matches!(function, $(stringify!($name))|+) {
                    continue;
                }
                let case = fields[1].parse::<u32>().expect("fixture case");
                let when = match fields[2] {
                    "end" | "-" => When::End,
                    "begin" => When::Begin,
                    other => panic!("unknown fixture timing: {other}"),
                };
                let raw: Vec<f64> = fields[3].split(',')
                    .map(|v| v.parse::<f64>().expect("fixture argument")).collect();
                let a: Vec<$ty> = raw.iter().map(|&v| <$ty>::from_f64(v)).collect();
                let marker: $ty = -12345.25;
                let mut out = marker;
                let (core, status, detail) = match function {
                    $(stringify!($name) => scalar_replays!(@call
                        core_math::$module::$name, capi::$c, a, raw, when, out;
                        []; []; $($args)*),)+
                    _ => unreachable!(),
                };
                rows += 1;
                *counts.entry(function).or_insert(0usize) += 1;
                let at = format!("{}: {function} case {case}", $file);
                check_detail(function, core.as_ref().err(), &detail);
                match core {
                    Ok(value) => {
                        if status != 0 {
                            failures.push(format!("{at}: status {status}, expected 0"));
                        }
                        if out.to_bits() != value.to_bits() {
                            failures.push(format!("{at}: output bits {:?}, expected {:?}",
                                out.to_bits(), value.to_bits()));
                        }
                    }
                    Err(error) => {
                        errors += 1;
                        let want = expected_code(function, &error);
                        if status != want {
                            failures.push(format!("{at}: code {status}, expected {want}"));
                        }
                        if out.to_bits() != marker.to_bits() {
                            failures.push(format!("{at}: error overwrote output"));
                        }
                    }
                }
            }
            eprintln!("{}: {rows} rows, {errors} error rows, {:.6} seconds",
                $file, started.elapsed().as_secs_f64());
            if rows != $expected {
                failures.push(format!("{}: {rows} rows, expected {}", $file, $expected));
            }
            if errors < 300 {
                failures.push(format!("{}: only {errors} error rows, expected >= 300", $file));
            }
            $(if counts.get(stringify!($name)).copied().unwrap_or(0) == 0 {
                failures.push(format!("{}: no rows for {}", $file, stringify!($name)));
            })+
            assert_eq!(counts.len(), 29, "{}: scalar function coverage", $file);
            assert!(failures.is_empty(), "{} differences:\n{}",
                failures.len(), failures.join("\n"));
        }
    };
    (@call $core:path, $c:path, $a:ident, $raw:ident, $when:ident, $out:ident;
        [$($ca:expr,)*]; [$($cc:expr,)*]; float($i:literal) $($rest:tt)*) => {
        scalar_replays!(@call $core, $c, $a, $raw, $when, $out;
            [$($ca,)* $a[$i],]; [$($cc,)* $a[$i],]; $($rest)*)
    };
    (@call $core:path, $c:path, $a:ident, $raw:ident, $when:ident, $out:ident;
        [$($ca:expr,)*]; [$($cc:expr,)*]; count($i:literal) $($rest:tt)*) => {
        scalar_replays!(@call $core, $c, $a, $raw, $when, $out;
            [$($ca,)* count($raw[$i]),]; [$($cc,)* count($raw[$i]),]; $($rest)*)
    };
    (@call $core:path, $c:path, $a:ident, $raw:ident, $when:ident, $out:ident;
        [$($ca:expr,)*]; [$($cc:expr,)*]; when $($rest:tt)*) => {
        scalar_replays!(@call $core, $c, $a, $raw, $when, $out;
            [$($ca,)* $when,];
            [$($cc,)* match $when { When::End => 0, When::Begin => 1 },]; $($rest)*)
    };
    (@call $core:path, $c:path, $a:ident, $raw:ident, $when:ident, $out:ident;
        [$($ca:expr,)*]; [$($cc:expr,)*]; values($i:literal) $($rest:tt)*) => {
        scalar_replays!(@call $core, $c, $a, $raw, $when, $out;
            [$($ca,)* &$a[$i..],];
            [$($cc,)* $a[$i..].as_ptr(), $a.len() - $i,]; $($rest)*)
    };
    (@call $core:path, $c:path, $a:ident, $raw:ident, $when:ident, $out:ident;
        [$($ca:expr,)*]; [$($cc:expr,)*];) => {{
        let core = $core($($ca),*);
        let mut detail = filled_detail(0x5a);
        // SAFETY: slices stay alive; out and detail are disjoint, aligned writable storage.
        let status = unsafe { $c($($cc,)* &mut $out, &raw mut detail) };
        if core.is_err() {
            // SAFETY: the same inputs and output remain valid; null detail is allowed.
            let without_detail = unsafe { $c($($cc,)* &mut $out, core::ptr::null_mut()) };
            assert_eq!(status, without_detail);
        }
        (core, status, detail)
    }};
}

scalar_replays! {
    tvm::fv, rm_finite_fv, rm_finite_fv_f32 => [float(0) float(1) float(2) float(3) when];
    tvm::pv, rm_finite_pv, rm_finite_pv_f32 => [float(0) float(1) float(2) float(3) when];
    tvm::pmt, rm_finite_pmt, rm_finite_pmt_f32 => [float(0) float(1) float(2) float(3) when];
    periods_rate::nper, rm_finite_nper, rm_finite_nper_f32 => [float(0) float(1) float(2) float(3) when];
    periods_rate::rate, rm_finite_rate, rm_finite_rate_f32 => [float(0) float(1) float(2) float(3) when];
    payment_parts::ipmt, rm_finite_ipmt, rm_finite_ipmt_f32 => [float(0) count(1) float(2) float(3) float(4) when];
    payment_parts::ppmt, rm_finite_ppmt, rm_finite_ppmt_f32 => [float(0) count(1) float(2) float(3) float(4) when];
    cash_flows::npv, rm_finite_npv, rm_finite_npv_f32 => [float(0) values(1)];
    cash_flows::irr, rm_finite_irr, rm_finite_irr_f32 => [values(0)];
    cash_flows::mirr, rm_finite_mirr, rm_finite_mirr_f32 => [values(2) float(0) float(1)];
    interest::simple_interest, rm_finite_simple_interest, rm_finite_simple_interest_f32 => [float(0) float(1) float(2)];
    interest::compound_amount, rm_finite_compound_amount, rm_finite_compound_amount_f32 => [float(0) float(1) count(2) float(3)];
    interest::continuous_amount, rm_finite_continuous_amount, rm_finite_continuous_amount_f32 => [float(0) float(1) float(2)];
    interest::effective_rate, rm_finite_effective_rate, rm_finite_effective_rate_f32 => [float(0) count(1)];
    interest::nominal_rate, rm_finite_nominal_rate, rm_finite_nominal_rate_f32 => [float(0) count(1)];
    interest::time_to_multiple, rm_finite_time_to_multiple, rm_finite_time_to_multiple_f32 => [float(0) float(1)];
    annuity::annuity_pv, rm_finite_annuity_pv, rm_finite_annuity_pv_f32 => [float(0) float(1) float(2) when];
    annuity::annuity_fv, rm_finite_annuity_fv, rm_finite_annuity_fv_f32 => [float(0) float(1) float(2) when];
    annuity::growing_annuity_pv, rm_finite_growing_annuity_pv, rm_finite_growing_annuity_pv_f32 => [float(0) float(1) float(2) float(3)];
    annuity::perpetuity, rm_finite_perpetuity, rm_finite_perpetuity_f32 => [float(0) float(1) when];
    annuity::growing_perpetuity, rm_finite_growing_perpetuity, rm_finite_growing_perpetuity_f32 => [float(0) float(1) float(2)];
    annuity::sinking_fund_payment, rm_finite_sinking_fund_payment, rm_finite_sinking_fund_payment_f32 => [float(0) float(1) float(2) when];
    amortization::balance_after, rm_finite_balance_after, rm_finite_balance_after_f32 => [float(0) count(1) float(2) count(3)];
    amortization::total_interest, rm_finite_total_interest, rm_finite_total_interest_f32 => [float(0) count(1) float(2)];
    amortization::total_paid, rm_finite_total_paid, rm_finite_total_paid_f32 => [float(0) count(1) float(2)];
    depreciation::straight_line, rm_finite_straight_line, rm_finite_straight_line_f32 => [float(0) float(1) count(2)];
    depreciation::declining_balance, rm_finite_declining_balance, rm_finite_declining_balance_f32 => [float(0) float(1) count(2) count(3)];
    depreciation::double_declining_balance, rm_finite_double_declining_balance, rm_finite_double_declining_balance_f32 => [float(0) float(1) count(2) count(3)];
    depreciation::sum_of_years_digits, rm_finite_sum_of_years_digits, rm_finite_sum_of_years_digits_f32 => [float(0) float(1) count(2) count(3)];
}

macro_rules! array_replays {
    (|$a:ident, $raw:ident, $n:ident, $x:ident, $y:ident, $out:ident, $work:ident,
      $actual:ident, $scratch:ident, $flag:ident|;
     $($module:ident::$name:ident, $c64:ident, $c32:ident =>
       ($offset:expr, $xl:expr, $yl:expr, $ol:expr, $wl:expr) [$core:expr] [$($args:expr),+];)+) => {
        array_replays!(@test arrays_f64, f64, "finite.tsv", rm_finite_schedule;
            |$a, $raw, $n, $x, $y, $out, $work, $actual, $scratch, $flag|;
            $($module::$name, $c64 => ($offset, $xl, $yl, $ol, $wl) [$core] [$($args),+];)+);
        array_replays!(@test arrays_f32, f32, "finite_f32.tsv", rm_finite_schedule_f32;
            |$a, $raw, $n, $x, $y, $out, $work, $actual, $scratch, $flag|;
            $($module::$name, $c32 => ($offset, $xl, $yl, $ol, $wl) [$core] [$($args),+];)+);
    };
    (@rectangular multiply, $c:ident, $ty:ident, $n:ident, $raw:ident, $x:ident, $y:ident,
        $failures:ident, $case:ident, $file:literal) => {
        if $n > 1 {
            // Reuse the first fixture row of A to exercise m != p as well as square outputs.
            let (k, p) = (count($raw[1]) as usize, count($raw[2]) as usize);
            let mut expected = vec![<$ty>::ZERO; p];
            let mut actual = vec![<$ty>::ZERO; p.max(1)];
            let core = core_math::matrix::multiply(1, k, p, &$x[..k], $y, &mut expected);
            let mut detail = filled_detail(0x5a);
            // SAFETY: A has k values, B has k*p; actual has p writable values, disjoint from detail.
            let status = unsafe { capi::$c(1, k, p, $x.as_ptr(), $y.as_ptr(), actual.as_mut_ptr(), &raw mut detail) };
            if core.is_err() {
                // SAFETY: the same storage remains valid; null detail is allowed.
                let without_detail = unsafe { capi::$c(1, k, p, $x.as_ptr(), $y.as_ptr(), actual.as_mut_ptr(), core::ptr::null_mut()) };
                assert_eq!(status, without_detail);
            }
            check_detail("multiply", core.as_ref().err(), &detail);
            let matches = match core {
                Ok(()) => status == 0 && expected.iter().zip(&actual).all(|(a, b)| a.to_bits() == b.to_bits()),
                Err(e) => status == expected_code("multiply", &e),
            };
            if !matches { $failures.push(format!("{}: multiply case {} first-row rectangle: status {status}", $file, $case)); }
        }
    };
    (@rectangular $name:ident, $($rest:tt)*) => {};

    (@test $test:ident, $ty:ident, $file:literal, $schedule:ident;
     |$a:ident, $raw:ident, $n:ident, $x:ident, $y:ident, $out:ident, $work:ident,
      $actual:ident, $scratch:ident, $flag:ident|;
     $($module:ident::$name:ident, $c:ident =>
       ($offset:expr, $xl:expr, $yl:expr, $ol:expr, $wl:expr) [$core:expr] [$($args:expr),+];)+) => {
        #[test]
        fn $test() {
            let started = Instant::now();
            let mut counts = BTreeMap::new();
            let (mut replayed, mut skipped) = (0, 0);
            let mut failures = Vec::new();
            for line in include_str!(concat!("../../tests/fixtures/", $file)).lines() {
                if line.starts_with('#') || line.starts_with("function\t") || line.is_empty() { continue; }
                let fields: Vec<_> = line.split('\t').take(4).collect();
                assert_eq!(fields.len(), 4);
                let function = fields[0];
                if !matches!(function, "schedule" $(| stringify!($name))+) { continue; }
                let case = fields[1].parse::<u32>().expect("fixture case");
                assert!(matches!(fields[2], "end" | "begin" | "-"));
                let $raw: Vec<f64> = fields[3].split(',').map(|s| s.parse().expect("fixture argument")).collect();
                let $a: Vec<$ty> = $raw.iter().map(|&v| <$ty>::from_f64(v)).collect();
                let mut detail = filled_detail(0x5a);
                let (result, status, expected, actual) = if function == "schedule" {
                    let nper = count($raw[1]);
                    let mut periods = vec![capi::RmFinitePeriod::default(); (nper as usize).max(1)];
                    let core = core_math::amortization::schedule($a[0], nper, $a[2]);
                    // SAFETY: periods holds nper exclusive initialized records; detail is disjoint.
                    let status = unsafe { capi::$schedule($a[0], nper, $a[2], periods.as_mut_ptr(), &raw mut detail) };
                    if core.is_err() {
                        // SAFETY: the same storage remains valid; null detail is allowed.
                        let without_detail = unsafe { capi::$schedule($a[0], nper, $a[2], periods.as_mut_ptr(), core::ptr::null_mut()) };
                        assert_eq!(status, without_detail);
                    }
                    let mut expected = Vec::new();
                    let result = core.map(|iter| {
                        for p in iter {
                            expected.extend([u64::from(p.number), u64::from(p.payment.to_bits()),
                                u64::from(p.interest.to_bits()), u64::from(p.principal.to_bits()), u64::from(p.balance.to_bits())]);
                        }
                    });
                    let actual = periods.iter().take(nper as usize).flat_map(|p| [u64::from(p.number),
                        u64::from(p.payment.to_bits()), u64::from(p.interest.to_bits()),
                        u64::from(p.principal.to_bits()), u64::from(p.balance.to_bits())]).collect::<Vec<_>>();
                    (result, status, expected, actual)
                } else {
                    let $n = count($raw[0]) as usize;
                    match function {
                        $(stringify!($name) => {
                            let (offset, xl, yl, ol, wl) = ($offset, $xl, $yl, $ol, $wl);
                            let ($x, $y) = $a[offset..].split_at(xl.min($a.len() - offset));
                            if $x.len() != xl || $y.len() != yl { skipped += 1; continue; }
                            let mut $out = vec![<$ty>::ZERO; ol];
                            let mut $work = vec![<$ty>::ZERO; wl];
                            let mut $actual = vec![<$ty>::ZERO; ol.max(1)];
                            let mut $scratch = vec![<$ty>::ZERO; wl.max(1)];
                            let mut $flag = -1;
                            array_replays!(@rectangular $name, $c, $ty, $n, $raw, $x, $y, failures, case, $file);
                            let result: Result<(), core_math::Error> = $core;
                            // SAFETY: input lengths equal dimension-derived lengths; outputs and
                            // scratch and detail are initialized, non-null, disjoint and large enough.
                            let status = unsafe { capi::$c($($args),+, &raw mut detail) };
                            if result.is_err() {
                                // SAFETY: the same storage remains valid; null detail is allowed.
                                let without_detail = unsafe { capi::$c($($args),+, core::ptr::null_mut()) };
                                assert_eq!(status, without_detail);
                            }
                            let _ = (&$x, &$y, &mut $work, &mut $actual, &mut $scratch, &mut $flag);
                            let expected = $out.iter().map(|v| u64::from(v.to_bits())).collect::<Vec<_>>();
                            let actual = if function == "is_row_stochastic" { vec![u64::from(<$ty>::from_f64(f64::from($flag)).to_bits())] }
                                else { $actual[..ol].iter().map(|v| u64::from(v.to_bits())).collect() };
                            (result, status, expected, actual)
                        },)+
                        _ => unreachable!(),
                    }
                };
                check_detail(function, result.as_ref().err(), &detail);
                replayed += 1;
                *counts.entry(function).or_insert(0usize) += 1;
                let matches = match result {
                    Ok(()) => status == 0 && expected == actual,
                    Err(e) => status == expected_code(function, &e),
                };
                if !matches { failures.push(format!("{}: {function} case {case}: status {status}, expected {expected:?}, actual {actual:?}", $file)); }
            }
            eprintln!("{}: {replayed} array rows replayed, {skipped} skipped, {:.6} seconds", $file, started.elapsed().as_secs_f64());
            for name in ["schedule", $(stringify!($name)),+] {
                if counts.get(name).copied().unwrap_or(0) == 0 { failures.push(format!("{}: no replayed {name} rows", $file)); }
            }
            assert_eq!(replayed + skipped, 375, "{}: array row coverage", $file);
            assert!(replayed >= 100, "{}: only {replayed} replayed rows", $file);
            assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
        }
    };
}

array_replays! {
    |a, raw, n, x, y, out, work, actual, scratch, flag|;
    matrix::add, rm_finite_add, rm_finite_add_f32 =>
        (2, n * count(raw[1]) as usize, n * count(raw[1]) as usize, n * count(raw[1]) as usize, 0)
        [core_math::matrix::add(n, count(raw[1]) as usize, x, y, &mut out)]
        [n, count(raw[1]) as usize, x.as_ptr(), y.as_ptr(), actual.as_mut_ptr()];
    matrix::multiply, rm_finite_multiply, rm_finite_multiply_f32 =>
        (3, n * count(raw[1]) as usize, count(raw[1]) as usize * count(raw[2]) as usize, n * count(raw[2]) as usize, 0)
        [core_math::matrix::multiply(n, count(raw[1]) as usize, count(raw[2]) as usize, x, y, &mut out)]
        [n, count(raw[1]) as usize, count(raw[2]) as usize, x.as_ptr(), y.as_ptr(), actual.as_mut_ptr()];
    matrix::power, rm_finite_power, rm_finite_power_f32 => (2, n*n, 0, n*n, 2*n*n)
        [core_math::matrix::power(n, x, count(raw[1]), &mut out, &mut work)]
        [n, x.as_ptr(), count(raw[1]), actual.as_mut_ptr(), scratch.as_mut_ptr()];
    linsys::determinant, rm_finite_determinant, rm_finite_determinant_f32 => (1, n*n, 0, 1, n*n)
        [core_math::linsys::determinant(n, x, &mut work).map(|v| { out[0] = v; })]
        [n, x.as_ptr(), scratch.as_mut_ptr(), actual.as_mut_ptr()];
    linsys::solve, rm_finite_solve, rm_finite_solve_f32 => (1, n*n, n, n, n*n)
        [core_math::linsys::solve(n, x, y, &mut out, &mut work)]
        [n, x.as_ptr(), y.as_ptr(), actual.as_mut_ptr(), scratch.as_mut_ptr()];
    linsys::inverse, rm_finite_inverse, rm_finite_inverse_f32 => (1, n*n, 0, n*n, n*n)
        [core_math::linsys::inverse(n, x, &mut out, &mut work)]
        [n, x.as_ptr(), actual.as_mut_ptr(), scratch.as_mut_ptr()];
    markov::is_row_stochastic, rm_finite_is_row_stochastic, rm_finite_is_row_stochastic_f32 => (2, n*n, 0, 1, 0)
        [core_math::markov::is_row_stochastic(n, x, a[1]).map(|v| { out[0] = if v { 1.0 } else { 0.0 }; })]
        [n, x.as_ptr(), a[1], &raw mut flag];
    markov::distribution_after, rm_finite_distribution_after, rm_finite_distribution_after_f32 => (2, n*n, n, n, n)
        [core_math::markov::distribution_after(n, x, y, count(raw[1]), &mut out, &mut work)]
        [n, x.as_ptr(), y.as_ptr(), count(raw[1]), actual.as_mut_ptr(), scratch.as_mut_ptr()];
    markov::stationary_distribution, rm_finite_stationary_distribution, rm_finite_stationary_distribution_f32 => (1, n*n, 0, n, 2*n*n+n)
        [core_math::markov::stationary_distribution(n, x, &mut out, &mut work)]
        [n, x.as_ptr(), actual.as_mut_ptr(), scratch.as_mut_ptr()];
    absorbing::fundamental_matrix, rm_finite_fundamental_matrix, rm_finite_fundamental_matrix_f32 => (1, n*n, 0, n*n, 2*n*n)
        [core_math::absorbing::fundamental_matrix(n, x, &mut out, &mut work)]
        [n, x.as_ptr(), actual.as_mut_ptr(), scratch.as_mut_ptr()];
    absorbing::expected_steps, rm_finite_expected_steps, rm_finite_expected_steps_f32 => (1, n*n, 0, n, 2*n*n+n)
        [core_math::absorbing::expected_steps(n, x, &mut out, &mut work)]
        [n, x.as_ptr(), actual.as_mut_ptr(), scratch.as_mut_ptr()];
    absorbing::absorption_probabilities, rm_finite_absorption_probabilities, rm_finite_absorption_probabilities_f32 =>
        (2, n*n, n * count(raw[1]) as usize, n * count(raw[1]) as usize, 3*n*n)
        [core_math::absorbing::absorption_probabilities(n, count(raw[1]) as usize, x, y, &mut out, &mut work)]
        [n, count(raw[1]) as usize, x.as_ptr(), y.as_ptr(), actual.as_mut_ptr(), scratch.as_mut_ptr()];
}

#[test]
fn fixture_count_preserves_integer_boundaries() {
    assert_eq!(count(-0.0), 0);
    assert_eq!(count(0.0), 0);
    assert_eq!(count(f64::from(u32::MAX)), u32::MAX);
}
