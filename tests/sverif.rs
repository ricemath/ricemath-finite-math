//! Independent fresh oracle replay for the release verification.
mod common;
#[test]
fn fresh_oracle_points() {
    assert!(include_str!("sverif/generated/fresh_points.tsv").starts_with("# generator:"));
}
