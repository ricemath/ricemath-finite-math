//! Replay scalar fixture inputs through the core and the exported C boundary.
use ricemath_finite_math::{self as core_math, When};
use ricemath_finite_math_capi::{self as capi, error_record, error_status, rm_finite_last_error};
use std::{collections::BTreeMap, time::Instant};

fn count(value: f64) -> u32 {
    assert!(value >= 0.0 && value.fract() == 0.0 && value <= f64::from(u32::MAX));
    value as u32
}

// Each argument pattern builds both calls, including the C pointer/length pair for slices.
macro_rules! scalar_replays {
    ($($module:ident::$name:ident, $c64:ident, $c32:ident => [$($args:tt)*];)+) => {
        scalar_replays!(@test scalar_f64, f64, "finite.tsv",
            include_str!("../../tests/fixtures/finite.tsv"), 2982;
            $($module::$name, $c64 => [$($args)*];)+);
        scalar_replays!(@test scalar_f32, f32, "finite_f32.tsv",
            include_str!("../../tests/fixtures/finite_f32.tsv"), 2958;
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
                let a: Vec<$ty> = raw.iter().map(|&v| v as $ty).collect();
                let marker: $ty = -12345.25;
                let mut out = marker;
                let (core, status) = match function {
                    $(stringify!($name) => scalar_replays!(@call
                        core_math::$module::$name, capi::$c, a, raw, when, out;
                        []; []; $($args)*),)+
                    _ => unreachable!(),
                };
                rows += 1;
                *counts.entry(function).or_insert(0usize) += 1;
                let at = format!("{}: {function} case {case}", $file);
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
                        if status != error_status(&error) {
                            failures.push(format!("{at}: status {status}, expected {}",
                                error_status(&error)));
                        }
                        if out.to_bits() != marker.to_bits() {
                            failures.push(format!("{at}: error overwrote output"));
                        }
                        let expected = error_record(&error);
                        let mut record = capi::RmFiniteError {
                            expected: u64::MAX, found: u64::MAX, status: -1,
                            name: [1; 28], reason: [1; 80],
                        };
                        // SAFETY: record is aligned, initialized, exclusive writable storage.
                        let read_status = unsafe { rm_finite_last_error(&mut record) };
                        if read_status != 0 || record != expected {
                            failures.push(format!("{at}: last_error status {read_status}, \
                                record {record:?}, expected {expected:?}"));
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
        // SAFETY: slices stay alive for the call; out is disjoint, aligned writable storage.
        let status = unsafe { $c($($cc,)* &mut $out) };
        (core, status)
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

#[test]
fn arrays_replay_coverage() {
    assert_eq!(0, 13, "array fixture replay is not implemented yet");
}
