//! The documented Fortran and R workflow exclusions must also clear their gap lists.
use std::fs;
use std::path::Path;

const WORKFLOWS: [&str; 4] = [
    "extra_payment_effect",
    "loan_compare",
    "loan_summary",
    "savings_goal",
];

#[test]
fn documented_record_exclusions_clear_only_named_workflows() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("fortran").is_dir() || !root.join("r").is_dir() {
        println!("Skipping language coverage documentation check: language folders absent.");
        return;
    }
    let coverage = fs::read_to_string(root.join("docs/language-coverage.md")).unwrap();
    for language in ["fortran", "r"] {
        let readme = fs::read_to_string(root.join(language).join("README.md")).unwrap();
        let gaps = fs::read_to_string(
            root.join("tools/language_gaps")
                .join(format!("{language}.txt")),
        )
        .unwrap();
        for workflow in WORKFLOWS {
            let name = format!("finite_{workflow}");
            let key = format!("| {language} | {name} | ");
            let rows: Vec<_> = coverage.lines().filter(|line| line.starts_with(&key)).collect();
            assert_eq!(rows.len(), 1, "expected one documented exclusion for {key}");
            let reason = rows[0].strip_prefix(&key).unwrap();
            assert!(reason.contains("record of several results"));
            assert!(reason.contains("the single functions that it joins are in this language"));
            assert!(readme.contains(&format!("`{workflow}`")));
            assert!(readme.contains("record of several results"));
            assert!(!gaps.lines().any(|line| line == name), "stale gap: {key}");
        }
        // Uncertain and single-precision forms are outside this task's exclusions.
        for remaining in ["fv_u", "pmt_f32_u", "finite_bond_price_f32"] {
            assert!(gaps.lines().any(|line| line == remaining));
        }
    }
}
