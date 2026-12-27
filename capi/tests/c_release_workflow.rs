//! Offline checks for C release archives and the tag-only release boundary.
use std::{fs, path::Path};

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

fn read(relative: &str) -> Result<String, Box<dyn core::error::Error>> {
    Ok(fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative),
    )?)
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
            "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
            "sha256sum -c SHA256SUMS.txt",
            "cargo build --offline --locked --release --target",
            "-p \"$LIB_CAPI_PACKAGE\"",
            "LIB_CAPI_PACKAGE: ricemath-finite-math-capi",
            "LIB_HEADER: ricemath_finite_math.h",
            "capi/include/\"$LIB_HEADER\"",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "NOTICE",
            "gh release view",
            "gh release create",
            "gh release upload",
            "--clobber",
        ],
    )?;
    require(workflow, &TARGETS)?;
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
    // The workflow has two jobs; the release boundary follows the build job.
    let (build, release) = workflow
        .split_once("\n  release:\n")
        .ok_or("missing release job")?;
    if build.contains("gh release") || build.contains("contents: write") {
        return Err("build must not publish".into());
    }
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
            "tag_version=\"${GITHUB_REF_NAME#c-}\"",
            "test \"${tag_version#v}\" = \"$version\"",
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

#[test]
fn given_workflow_when_read_then_ten_matrix_entries_and_level_rules_hold()
-> Result<(), Box<dyn core::error::Error>> {
    let workflow = read("../.github/workflows/c-release.yml")?;
    let matrix = workflow
        .split_once("        include:\n")
        .and_then(|(_, rest)| rest.split_once("    runs-on:"))
        .ok_or("missing matrix")?
        .0;
    assert_eq!(matrix.matches("- target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(matrix.matches(&format!("level: {level}")).count(), 2);
    }
    require(
        matrix,
        &["target: aarch64-pc-windows-msvc\n            os: windows-11-arm"],
    )?;
    require(
        &workflow,
        &[
            "export RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\"",
            "-arch=$arch -host_arch=$arch",
            "Microsoft.VisualStudio.Component.VC.Tools.ARM64",
            "built and not run",
            "RICEMATH_FINITE_MATH_LIB",
            "python/tests/test_replay.py",
            "--example \"$LIB_REPLAY_EXAMPLE\"",
            "test \"${#archives[@]}\" -eq 10",
            "name: c-archive-${{ matrix.target }}-${{ matrix.level }}",
        ],
    )?;
    assert!(!workflow.contains("target-cpu=native"));
    assert!(!workflow.contains("-eq 5"));
    assert!(!workflow.contains("-arch=x64"));
    Ok(())
}

#[test]
fn given_c_docs_when_read_then_archive_table_lists_normal_first()
-> Result<(), Box<dyn core::error::Error>> {
    let docs = read("../docs/c-api.md")?;
    require(
        &docs,
        &[
            "/lib64/ld-linux-x86-64.so.2 --help",
            "x86-64-v3",
            "x86-64-v4",
        ],
    )?;
    let normal = docs.find("| Normal (recommended)").ok_or("no normal row")?;
    let v3 = docs.find("| x86-64-v3 |").ok_or("no v3 row")?;
    assert!(normal < v3);
    Ok(())
}

#[test]
fn given_c_test_files_when_release_workflow_is_checked_then_all_are_covered_or_excepted()
-> Result<(), Box<dyn core::error::Error>> {
    let workflow = read("../.github/workflows/release-ci.yml")?;
    let tests_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut test_files = fs::read_dir(tests_dir)?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<Vec<_>, _>>()?;
    test_files.retain(|name| Path::new(name).extension().is_some_and(|ext| ext == "rs"));
    test_files.sort();

    let check = |text: &str| {
        let jobs = ["  native:\n", "  musl:\n", "  emulated:\n"];
        let covered = jobs.iter().all(|job| {
            text.split_once(job).is_some_and(|(_, rest)| {
                let body = rest
                    .lines()
                    .take_while(|line| !line.starts_with("  ") || line.starts_with("    "))
                    .collect::<Vec<_>>()
                    .join("\n");
                body.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                    || body.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
            })
        });
        let exception_list = text.contains("CAPI_TEST_EXCEPTIONS: []");
        if covered && exception_list {
            Ok(())
        } else {
            Err(test_files
                .iter()
                .find(|file| !text.contains(file.as_str()))
                .cloned()
                .unwrap_or_else(|| "platform coverage".to_owned()))
        }
    };
    check(&workflow)
        .map_err(|file| format!("C Rust test {file} is not run by a platform job or excepted"))?;

    let old_workflow = workflow
        .replace("      - name: Test all C library Rust tests\n        run: cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n", "")
        .replace("              cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n", "")
        .replace("      - name: Test all C library Rust tests\n        run: CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\" cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }}\n", "");
    let old_workflow = old_workflow.replace("  CAPI_TEST_EXCEPTIONS: []\n", "");
    assert!(
        check(&old_workflow).is_err(),
        "old workflow must fail coverage check"
    );
    Ok(())
}
