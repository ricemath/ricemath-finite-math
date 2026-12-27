//! The source package build keeps the licence files at the repository root. With copies in python/,
//! maturin stops ("File ... was already added"). These tests run `tools/python/build_sdist.sh` in a
//! copy of the layout with a stand-in maturin (the real maturin runs in the gate), and read the
//! workflow files for a direct `maturin sdist` call.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The packaged crate (cargo package) has tests/ but not tools/ or .github/. These tests read
/// repository files outside the crate, so they run only in the repository checkout (where the gate
/// runs them) and say so when they skip in the packaged copy.
fn in_repository() -> bool {
    let present = repo_root().join("tools/python/build_sdist.sh").exists();
    if !present {
        eprintln!("skipped: not in the repository checkout (packaged crate)");
    }
    present
}

/// A fresh folder laid out like the repository: `tools/python/build_sdist.sh`, the three licence
/// files at the root and copies of them in python/. The stand-in maturin checks that python/ has no
/// copies and that the root has them, then writes an archive the way maturin does.
fn layout(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sdist-licences-{}-{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tools/python")).unwrap();
    fs::create_dir_all(dir.join("python")).unwrap();
    fs::copy(
        repo_root().join("tools/python/build_sdist.sh"),
        dir.join("tools/python/build_sdist.sh"),
    )
    .unwrap();
    for f in LICENCES {
        fs::write(dir.join(f), format!("root text of {f}\n")).unwrap();
        fs::write(dir.join("python").join(f), format!("copy text of {f}\n")).unwrap();
    }
    let fake = r#"set -eu
[ "$1" = sdist ] && [ "$2" = --out ] || exit 9
out="$3"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$f" ]; then echo "copy of $f in python/" >&2; exit 5; fi
  if [ ! -e "../$f" ]; then echo "missing ../$f" >&2; exit 6; fi
done
if [ -n "${FAKE_FAIL:-}" ]; then exit 3; fi
d="$(mktemp -d)"
mkdir "$d/pkg-0.1.0"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "../$f" "$d/pkg-0.1.0/"; done
tar -C "$d" -czf "$out/pkg-0.1.0.tar.gz" pkg-0.1.0
"#;
    fs::write(dir.join("fake-maturin.sh"), fake).unwrap();
    dir
}

fn run_script(dir: &Path, out: &str, fail: bool) -> Output {
    let mut cmd = Command::new("bash");
    cmd.arg(dir.join("tools/python/build_sdist.sh"))
        .arg(out)
        .current_dir(dir)
        .env(
            "MATURIN",
            format!("bash {}", dir.join("fake-maturin.sh").display()),
        );
    if fail {
        cmd.env("FAKE_FAIL", "1");
    } else {
        cmd.env_remove("FAKE_FAIL");
    }
    cmd.output().unwrap()
}

fn assert_copies_back(dir: &Path) {
    for f in LICENCES {
        let text = fs::read_to_string(dir.join("python").join(f)).unwrap();
        assert_eq!(
            text,
            format!("copy text of {f}\n"),
            "copy of {f} not restored"
        );
    }
}

#[test]
fn the_script_builds_with_copies_present_and_restores_them() {
    if !in_repository() {
        return;
    }
    let dir = layout("builds");
    let out = run_script(&dir, "out", false);
    assert!(
        out.status.success(),
        "script failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let listing = Command::new("tar")
        .arg("-tzf")
        .arg(dir.join("out/pkg-0.1.0.tar.gz"))
        .output()
        .unwrap();
    let names = String::from_utf8_lossy(&listing.stdout).to_string();
    for f in LICENCES {
        let root_entry = format!("pkg-0.1.0/{f}");
        let count = names.lines().filter(|l| *l == root_entry).count();
        assert_eq!(
            count, 1,
            "{f} must be one time at the archive root:\n{names}"
        );
    }
    assert_copies_back(&dir);
}

#[test]
fn the_copies_come_back_after_a_failed_build() {
    if !in_repository() {
        return;
    }
    let dir = layout("fails");
    let out = run_script(&dir, "out", true);
    assert!(
        !out.status.success(),
        "a failed maturin must fail the script"
    );
    assert_copies_back(&dir);
}

#[test]
fn the_script_needs_exactly_one_argument() {
    if !in_repository() {
        return;
    }
    let dir = layout("args");
    let out = Command::new("bash")
        .arg(dir.join("tools/python/build_sdist.sh"))
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn no_workflow_runs_maturin_sdist_directly() {
    if !in_repository() {
        return;
    }
    let dir = repo_root().join(".github/workflows");
    let mut checked = 0;
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        checked += 1;
        for line in text.lines() {
            assert!(
                !line.contains("maturin sdist"),
                "{} runs maturin sdist directly: {line}",
                path.display()
            );
        }
    }
    assert!(checked > 0, "no workflow files found");
    let wheels = fs::read_to_string(dir.join("wheels.yml")).unwrap();
    assert!(wheels.contains("bash tools/python/build_sdist.sh sdist-out"));
    assert!(!wheels.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
}
