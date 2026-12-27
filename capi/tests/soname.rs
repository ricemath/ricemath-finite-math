//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its
//! full path records only the short name, so it finds the library where it is installed.
#![cfg(target_os = "linux")]

use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const SHORT_NAME: &str = "libricemath_finite_math_capi.so";

fn library_path() -> Result<PathBuf, Box<dyn Error>> {
    let target = match std::env::var("CARGO_TARGET_DIR") {
        Ok(dir) => PathBuf::from(dir),
        Err(_) => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    };
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let path = target.join(profile).join(SHORT_NAME);
    if !path.exists() {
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
    if !path.exists() {
        return Err(format!("missing {}", path.display()).into());
    }
    Ok(path)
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
    let lib = library_path()?;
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
    let lib = library_path()?;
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
