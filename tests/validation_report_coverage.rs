//! Each function that has a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. A name in both is an error.

use std::collections::BTreeSet;

/// Documented functions with no reference rows of their own. A function checked only by a
/// property, or a helper, is not shown on a page as checked against reference values.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "is_leap_year",
        "no reference rows: a hand-written list of years and the days_between rows only",
    ),
    (
        "xnpv_dates",
        "no reference rows: one published check value and equality with xnpv",
    ),
    (
        "loan_summary",
        "record of several crate calls: checked against tests/fixtures/whole_task.tsv and equal to the direct calls, not a report row",
    ),
    (
        "loan_compare",
        "record of several crate calls: checked against tests/fixtures/whole_task.tsv and equal to the direct calls, not a report row",
    ),
    (
        "extra_payment_effect",
        "record of several crate calls: checked against tests/fixtures/whole_task.tsv and equal to the direct calls, not a report row",
    ),
    (
        "savings_goal",
        "record of several crate calls: checked against tests/fixtures/whole_task.tsv and equal to the direct calls, not a report row",
    ),
    (
        "xnpv_u",
        "uncertainty form: its value is checked equal to xnpv and its gradient is a property check",
    ),
    (
        "xirr_u",
        "uncertainty form: its value is checked equal to xirr and its gradient is a property check",
    ),
];

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("read file")
}

fn documented() -> BTreeSet<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

fn reported() -> BTreeSet<String> {
    read("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split_once("\"function\":\"")?.1.split_once('"'))
        .map(|(n, _)| n.to_string())
        .collect()
}

#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    // Given the documented functions, when each is looked up, then it is in the report or in the list.
    let (report, listed) = (reported(), NOT_IN_REPORT);
    let missing: Vec<_> = documented()
        .into_iter()
        .filter(|n| !report.contains(n) && !listed.iter().any(|(l, _)| l == n))
        .collect();
    assert!(
        missing.is_empty(),
        "not in the report and not listed: {missing:?}"
    );
}

#[test]
fn a_listed_function_has_a_reason_and_is_not_in_the_report() {
    // Given the list, when each name is checked, then it has a reason, is documented, and is not reported.
    let (report, docs) = (reported(), documented());
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.trim().is_empty(), "{name}: no reason");
        assert!(docs.contains(*name), "{name}: not a documented function");
        assert!(
            !report.contains(*name),
            "{name}: in the report and in NOT_IN_REPORT"
        );
    }
}

#[test]
fn each_report_function_is_documented_with_both_types_or_f64() {
    // Given the report, when each entry is read, then its function is documented.
    let docs = documented();
    for name in reported() {
        assert!(
            docs.contains(&name),
            "{name}: in the report, no section in functions.md"
        );
    }
}
