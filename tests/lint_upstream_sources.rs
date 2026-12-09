//! The ruff config excludes the verbatim upstream copies and no baseline lists them.
use std::fs;

#[test]
fn ruff_excludes_the_verbatim_upstream_copy() {
    let cfg = fs::read_to_string("tools/lint/ruff.toml").unwrap();
    assert!(cfg.contains("extend-exclude = [\"docs/sources/\"]"));
    assert!(cfg.contains("force-exclude = true"));
}

#[test]
fn lint_baselines_do_not_list_the_upstream_copy() {
    for f in ["tools/lint/baseline.txt", "tools/lint/ruff-baseline.toml"] {
        if let Ok(t) = fs::read_to_string(f) {
            assert!(!t.contains("docs/sources/"), "{f} lists an upstream copy");
        }
    }
}
