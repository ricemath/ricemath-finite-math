//! Offline checks for C release archives and the tag-only release boundary.
use std::{fs, path::Path};

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(relative: &str) -> Result<String, Box<dyn core::error::Error>> {
    Ok(fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative),
    )?)
}

// Check the workflow's deliberately fixed indentation without a YAML dependency.
fn job<'a>(workflow: &'a str, name: &str) -> Result<&'a str, String> {
    let marker = format!("\n  {name}:\n");
    let (_, tail) = workflow.split_once(&marker).ok_or("missing job")?;
    let end = tail
        .lines()
        .take_while(|line| {
            line.trim().is_empty() || line.starts_with("    ") || line.starts_with('#')
        })
        .map(|line| line.len() + 1)
        .sum::<usize>();
    tail.get(..end.min(tail.len())).ok_or("invalid job".into())
}

fn require(text: &str, requirements: &[&str]) -> Result<(), String> {
    for required in requirements {
        if !text.contains(required) {
            return Err(format!("missing requirement: {required}"));
        }
    }
    Ok(())
}

fn check(workflow: &str) -> Result<(), String> {
    require(
        workflow,
        &[
            "on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:",
            "permissions:\n  contents: read",
            "fail-fast: false",
            "SHA256SUMS.txt",
            "sha256sum -- *.tar.gz *.zip > SHA256SUMS.txt",
            "sha256sum -c SHA256SUMS.txt",
            "cargo build --offline --locked --release --target",
            "-p ricemath-finite-math-capi",
            "include/ricemath_finite_math.h",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "NOTICE",
            "gh release view",
            "gh release create",
            "gh release upload",
            "--clobber",
        ],
    )?;
    for target in TARGETS {
        if !workflow.contains(&format!("target: {target}\n")) {
            return Err(format!("missing target: {target}"));
        }
    }
    let mut actions = 0;
    for line in workflow.lines() {
        let trimmed = line.trim().trim_start_matches("- ");
        if let Some(value) = trimmed.strip_prefix("uses:") {
            actions += 1;
            let (_, pin) = value.trim().split_once('@').ok_or("missing action pin")?;
            let sha = pin.split_whitespace().next().ok_or("empty action pin")?;
            if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err("action pin must be 40 hex digits".into());
            }
        }
    }
    if actions < 4 {
        return Err("missing workflow actions".into());
    }
    let build = job(workflow, "build")?;
    if build.contains("gh release") || build.contains("contents: write") {
        return Err("build must not publish".into());
    }
    let release = job(workflow, "release")?;
    let conditions: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    if conditions != [RELEASE_IF] {
        return Err("release requires the exact job-level tag-push guard".into());
    }
    require(
        release,
        &[
            "    needs: build",
            "    permissions:\n      contents: write",
            "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
            "tag=\"${GITHUB_REF_NAME#c-}\"",
            "test \"${tag#v}\" = \"$version\"",
            "merge-multiple: true",
        ],
    )
}

#[test]
fn given_workflow_when_checked_then_archives_and_release_are_guarded()
-> Result<(), Box<dyn core::error::Error>> {
    check(&read("../.github/workflows/c-release.yml")?)?;
    Ok(())
}

#[test]
fn given_manual_release_or_missing_pin_when_checked_then_rejected()
-> Result<(), Box<dyn core::error::Error>> {
    let workflow = read("../.github/workflows/c-release.yml")?;
    check(&workflow)?;
    for guard in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "      if: github.event_name == 'push'",
        "",
    ] {
        assert!(check(&workflow.replace(RELEASE_IF, guard)).is_err());
    }
    assert!(check(&workflow.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7")).is_err());
    assert!(check(&workflow.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "")).is_err());
    Ok(())
}

#[test]
fn given_missing_target_trigger_or_checksums_when_checked_then_rejected()
-> Result<(), Box<dyn core::error::Error>> {
    let workflow = read("../.github/workflows/c-release.yml")?;
    for required in [
        "'v*', ",
        ", 'c-v*'",
        "  workflow_dispatch:",
        "sha256sum -c SHA256SUMS.txt",
        "    needs: build",
    ] {
        assert!(check(&workflow.replace(required, "")).is_err());
    }
    for target in TARGETS {
        assert!(check(&workflow.replace(target, "missing-target")).is_err());
    }
    Ok(())
}

#[test]
fn given_c_docs_when_read_then_prebuilt_downloads_are_explained()
-> Result<(), Box<dyn core::error::Error>> {
    let docs = read("../docs/c-api.md")?;
    require(
        &docs,
        &[
            "## Prebuilt archives",
            "https://github.com/ricemath/ricemath-finite-math/releases",
            "ricemath-finite-math-capi-<version>-<target>",
            "sha256sum -c SHA256SUMS.txt",
            ".tar.gz",
            ".zip",
        ],
    )?;
    require(&docs, &TARGETS)?;
    Ok(())
}
