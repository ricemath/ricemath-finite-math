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
    // baseline.txt is a joined file: the tool gives its text.
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(shown.status.success(), "tools/parts.py --show failed");
    let t = String::from_utf8(shown.stdout).unwrap();
    assert!(
        !t.contains("docs/sources/"),
        "baseline.txt lists an upstream copy"
    );
    if let Ok(t) = fs::read_to_string("tools/lint/ruff-baseline.toml") {
        assert!(
            !t.contains("docs/sources/"),
            "ruff-baseline.toml lists an upstream copy"
        );
    }
}
