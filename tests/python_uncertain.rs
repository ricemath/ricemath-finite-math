//! Given the Python binding and an offline measured-number class, the uncertain-input tests pass.
use std::path::Path;
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

#[test]
fn python_uncertain_inputs_pass() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let library = root.join("target/release/libricemath_finite_math_capi.so");
    if !library.is_file() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "Missing build prerequisite: Python binding C library"
        );
        return;
    }
    let args = [
        "-c",
        "import sys, pytest; sys.path.insert(0, 'python'); \
         sys.exit(pytest.main(['-q', 'python/tests/test_uncertain.py', '-p', 'no:cacheprovider']))",
    ];
    let Ok(done) = Command::new("python3")
        .current_dir(root)
        .args(args)
        .output()
    else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: subprocess for uncertain-input tests"
        );
        return;
    };
    let text = String::from_utf8_lossy(&done.stdout);
    let errors = String::from_utf8_lossy(&done.stderr);
    if errors.contains("No module named 'pytest'") {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: pytest: {errors}"
        );
        return;
    }
    assert!(done.status.success(), "{text}{errors}");
}
