//! Given the R binding and an offline S3 measured-number class, the uncertain-input tests pass.
//! Package-alone runs may omit the R package; repository checks build it first with `r/build.sh`.
use std::path::Path;
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

#[test]
fn r_uncertain_inputs_pass() {
    if !tool_present("Rscript", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = root.join("target/r/lib");
    if !lib.join("ricemathfinitemath").is_dir() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "Missing build prerequisite: R binding ricemathfinitemath"
        );
        return;
    }
    let mut libraries = vec![lib];
    if let Some(existing) = std::env::var_os("R_LIBS") {
        libraries.extend(std::env::split_paths(&existing));
    }
    let libraries = std::env::join_paths(libraries).expect("R library paths");
    let script = "library(testthat); library(ricemathfinitemath); \
                  r <- test_file('r/tests/testthat/test-uncertain.R', reporter = 'summary'); \
                  df <- as.data.frame(r); quit(status = if (any(df$failed > 0 | df$error)) 1 else 0)";
    let Ok(done) = Command::new("Rscript")
        .current_dir(root)
        .env("R_LIBS", libraries)
        .args(["-e", script])
        .output()
    else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: subprocess for uncertain-input tests"
        );
        return;
    };
    let errors = String::from_utf8_lossy(&done.stderr);
    if errors.contains("there is no package called") {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: R package required by uncertain-input tests: {errors}"
        );
        return;
    }
    let text = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success(), "{text}{errors}");
}

#[test]
fn r_sources_are_generated_and_complete() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let wrappers = std::fs::read_to_string(root.join("r/src/wrappers.c")).unwrap();
    let functions = std::fs::read_to_string(root.join("r/R/functions.R")).unwrap();
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_finite_math_uncertain.h"))
            .unwrap();
    for line in header.lines().filter(|l| l.contains("_propagate(")) {
        let name = line
            .split("rm_finite_")
            .nth(1)
            .and_then(|s| s.split("_propagate(").next())
            .unwrap();
        assert!(wrappers.contains(&format!("w_{name}_propagate(")), "{name}");
        assert!(
            wrappers.contains(&format!("w_{name}_propagate_f32(")),
            "{name}"
        );
        assert!(functions.contains(&format!("uncertain('{name}'")), "{name}");
    }
    let readme = std::fs::read_to_string(root.join("r/README.md")).unwrap();
    let plain = readme.find("## Functions").unwrap();
    let measured = readme.find("## Measured numbers").unwrap();
    assert!(plain < measured);
    assert!(readme.contains("Plain calls do not change"));
}
