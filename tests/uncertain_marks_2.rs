//! The second group of uncertainty decisions must have no open marks.
#![cfg(test)]

#[test]
fn named_functions_have_uncertainty_decisions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lists = root.join("docs/number-forms");
    if !lists.is_dir() {
        eprintln!("unpacked package: number-form lists are absent");
        return;
    }
    for (module, names) in [
        ("absorbing", &["absorption_probabilities", "expected_steps", "fundamental_matrix"][..]),
        ("cash_flows", &["irr", "mirr"][..]),
        ("dated", &["irr_dated"][..]),
        ("linsys", &["determinant", "inverse", "solve"][..]),
        ("markov", &["distribution_after", "stationary_distribution"][..]),
        ("matrix", &["add", "multiply", "power"][..]),
        ("whole_task", &["loan_compare"][..]),
    ] {
        let text = std::fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        let header: Vec<_> = text.lines().next().unwrap().split('\t').collect();
        let reason = header.iter().position(|&column| column == "reason").unwrap();
        for name in names {
            let row = text.lines().skip(1).find(|line| line.split('\t').next() == Some(name))
                .unwrap_or_else(|| panic!("{module}::{name}: missing number-form row"));
            let decision = row.split('\t').nth(reason).unwrap();
            assert!(!decision.contains("to do"), "{module}::{name}: {decision}");
        }
    }
}
