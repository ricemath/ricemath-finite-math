//! Ada uncertain overloads, part 2: each remaining function with an uncertainty form in the C
//! header has a same-name overload with `Measured` inputs in `ada/src`, and the Ada check
//! program (`ada/tests/measured_checks.adb`, run by `tools/gate.sh`) runs it.
//! Every function of the C header with a `_propagate` form now has an Ada overload, except the
//! ones in `NO_FORM`, which have a stated reason.
use std::fs;

/// (C name, Ada package file, Ada name) of the second half of the missing list.
const PART2: [(&str, &str, &str); 5] = [
    (
        "double_declining_balance",
        "depreciation",
        "Double_Declining_Balance",
    ),
    ("sum_of_years_digits", "depreciation", "Sum_Of_Years_Digits"),
    ("balance_after", "amortization", "Balance_After"),
    ("total_interest", "amortization", "Total_Interest"),
    ("total_paid", "amortization", "Total_Paid"),
];

/// Some functions that had an Ada overload before part 2 (a sample; all must stay in the header).
/// No function lacks an uncertain form: every `_propagate` function now has an Ada overload.
const ALREADY: [(&str, &str); 14] = [
    ("fv", "tvm"),
    ("pv", "tvm"),
    ("pmt", "tvm"),
    ("nper", "periods_rate"),
    ("rate", "periods_rate"),
    ("ipmt", "payment_parts"),
    ("ppmt", "payment_parts"),
    ("annuity_pv", "annuity"),
    ("annuity_fv", "annuity"),
    ("growing_annuity_pv", "annuity"),
    ("simple_interest", "interest"),
    ("compound_amount", "interest"),
    ("continuous_amount", "interest"),
    ("time_to_multiple", "interest"),
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn measured_count(ads: &str, ada_name: &str) -> usize {
    ads.split(&format!("function {ada_name}\n"))
        .skip(1)
        .filter(|tail| {
            let decl = tail.split(';').next().unwrap_or("");
            decl.contains("Measured")
        })
        .count()
}

#[test]
fn remaining_functions_have_measured_overloads_run_by_checks() {
    let header = read("capi/include/ricemath_finite_math_uncertain.h");
    let checks = read("ada/tests/measured_checks.adb");
    for (c_name, module, ada_name) in PART2 {
        assert!(
            header.contains(&format!("rm_finite_{c_name}_propagate")),
            "{c_name}"
        );
        let ads = read(&format!("ada/src/ricemath_finite_math-{module}.ads"));
        assert_eq!(
            measured_count(&ads, ada_name),
            1,
            "{ada_name} Measured declaration"
        );
        assert!(
            checks.contains(&format!(".{ada_name} (")),
            "{ada_name} is not run in measured_checks.adb"
        );
    }
    for (c_name, _) in ALREADY {
        assert!(
            header.contains(&format!("rm_finite_{c_name}_propagate")),
            "{c_name}"
        );
    }
}

#[test]
fn checks_cover_bits_slopes_correlation_and_notes() {
    let checks = read("ada/tests/measured_checks.adb");
    for key in [
        "ddb bits",
        "total_paid bits",
        "balance slope rate",
        "paid correlated variance",
        "syd near_limit",
        "interest near_limit",
        "plain error kept",
    ] {
        assert!(checks.contains(key), "{key}");
    }
}
