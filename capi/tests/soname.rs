//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its
//! full path records only the short name, so it finds the library where it is installed.
#![cfg(target_os = "linux")]

use core::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const SHORT_NAME: &str = "libricemath_finite_math_capi.so";

fn library_path() -> Result<Option<PathBuf>, Box<dyn Error>> {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("target")
        },
        PathBuf::from,
    );
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let target_triple = option_env!("RM_CAPI_TARGET");
    let mut candidates = Vec::new();
    if let Some(triple) = target_triple {
        candidates.push(target.join(triple).join(profile).join(SHORT_NAME));
    }
    candidates.push(target.join(profile).join(SHORT_NAME));
    if let Some(triple) = target_triple {
        candidates.push(target.join(triple).join("release").join(SHORT_NAME));
    }
    candidates.push(target.join("release").join(SHORT_NAME));
    candidates.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("release")
            .join(SHORT_NAME),
    );
    if let Some(path) = candidates.iter().find(|path| path.is_file()) {
        return Ok(Some(path.clone()));
    }

    // Building here can put the artifact in a different target directory from the
    // one used by the test harness. CI builds it explicitly before running tests.
    if cfg!(target_env = "musl") || is_cross_target(target_triple) {
        writeln!(
            std::io::stdout(),
            "SONAME test skipped: shared library is unavailable for this target"
        )?;
        return Ok(None);
    }

    if !candidates.iter().any(|path| path.exists()) {
        let status = Command::new(env!("CARGO"))
            .args([
                "build",
                "--offline",
                "--locked",
                "-p",
                "ricemath-finite-math-capi",
            ])
            .status()?;
        if !status.success() {
            return Err("cargo build of the C library failed".into());
        }
    }
    if let Some(path) = candidates.iter().find(|path| path.is_file()) {
        return Ok(Some(path.clone()));
    }
    Err(format!(
        "missing shared library; searched {}",
        candidates
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
    .into())
}

fn is_cross_target(target: Option<&str>) -> bool {
    let Some(target) = target else { return false };
    let host = option_env!("RM_CAPI_HOST");
    host.is_some_and(|host| target != host)
}

fn readelf_dynamic(file: &Path) -> Result<String, Box<dyn Error>> {
    let out = Command::new("readelf").arg("-d").arg(file).output()?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", file.display()).into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

fn needed(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn shared_library_has_soname_short_name() -> TestResult {
    let Some(lib) = library_path()? else {
        return Ok(());
    };
    let dynamic = readelf_dynamic(&lib)?;
    let soname = dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.split('[').nth(1)?.split(']').next().map(str::to_owned));
    assert_eq!(soname.as_deref(), Some(SHORT_NAME));
    Ok(())
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() -> TestResult {
    let Some(lib) = library_path()? else {
        return Ok(());
    };
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let exe = out_dir.join("soname-smoke");
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let smoke = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("smoke.c");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(&include)
        .arg(&smoke)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()?;
    if !status.success() {
        return Err("linking with the full path failed".into());
    }
    let names = needed(&readelf_dynamic(&exe)?);
    assert!(
        names.iter().any(|name| name == SHORT_NAME),
        "NEEDED: {names:?}"
    );
    assert!(
        names.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {names:?}"
    );
    Ok(())
}
