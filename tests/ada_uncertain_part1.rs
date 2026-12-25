//! Ada uncertain overloads, part 1: each function of the first half of the missing list has a
//! same-name overload with `Measured` inputs in `ada/src`, and the Ada check program covers it.
use std::fs;

/// The first half (rounded up) of the functions with an uncertainty form in the C header that
/// ada/ did not have before this task, in header order.
const PART1: [(&str, &str, &str); 5] = [
    ("perpetuity", "annuity", "Perpetuity"),
    ("growing_perpetuity", "annuity", "Growing_Perpetuity"),
    ("sinking_fund_payment", "annuity", "Sinking_Fund_Payment"),
    ("straight_line", "depreciation", "Straight_Line"),
    ("declining_balance", "depreciation", "Declining_Balance"),
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn first_half_has_measured_overloads_and_c_forms() {
    let header = read("capi/include/ricemath_finite_math_uncertain.h");
    let checks = read("ada/tests/measured_checks.adb");
    for (c_name, module, ada_name) in PART1 {
        assert!(
            header.contains(&format!("rm_finite_{c_name}_propagate")),
            "{c_name}"
        );
        let ads = read(&format!("ada/src/ricemath_finite_math-{module}.ads"));
        let at = ads
            .find(&format!("function {ada_name}\n     ("))
            .unwrap_or(0);
        let tail = &ads[at..];
        let measured = ads.matches(&format!("function {ada_name}\n")).count();
        assert_eq!(
            measured, 2,
            "{ada_name}: one plain and one Measured declaration"
        );
        assert!(tail.contains("Measured"), "{ada_name}");
        let call = format!(".{ada_name} (");
        assert!(
            checks.contains(&call),
            "{ada_name} is not run in measured_checks.adb"
        );
    }
}
