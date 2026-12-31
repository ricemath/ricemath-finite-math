//! Given the release workflows, when they are read, then each program, variable and Java they use
//! is set up in the same job, and the CPAN tag check passes for the right tags only.
//! The unpacked crate has no `.github/` folder: then the tests print a message and pass.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn workflow_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("no .github/workflows folder here; skipped");
        None
    }
}

fn read(name: &str) -> Option<String> {
    let dir = workflow_dir()?;
    Some(fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}")))
}

/// Split a workflow into (job name, job text) at two-space job keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn all_workflows() -> Vec<(String, String)> {
    let Some(dir) = workflow_dir() else {
        return Vec::new();
    };
    let mut v = Vec::new();
    for entry in fs::read_dir(dir).expect("read workflows") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            v.push((name, fs::read_to_string(&path).expect("read")));
        }
    }
    v
}

fn lib_names(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let boundary = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if boundary && &bytes[i..i + 4] == b"LIB_" {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == b'_')
            {
                j += 1;
            }
            out.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let defined: Vec<String> = text
        .lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let (key, _) = t.split_once(':')?;
            key.starts_with("LIB_").then(|| key.to_string())
        })
        .collect();
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !defined.contains(n))
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

#[test]
fn given_a_workflow_with_an_undefined_lib_name_when_checked_then_it_is_named() {
    let bad = undefined_lib_names(
        "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n",
    );
    assert_eq!(bad, vec!["LIB_B".to_string()]);
}

#[test]
fn given_each_workflow_when_read_then_every_lib_name_is_defined() {
    for (name, text) in all_workflows() {
        let bad = undefined_lib_names(&text);
        assert!(bad.is_empty(), "{name}: undefined {bad:?}");
    }
}

#[test]
fn given_each_job_when_read_then_cpanm_and_pytest_are_installed_first() {
    for (name, text) in all_workflows() {
        for (job, body) in jobs(&text) {
            if let Some(pos) = body.find("cpanm --notest") {
                let before = &body[..pos];
                assert!(
                    before.contains("install -y cpanminus"),
                    "{name}/{job}: cpanm not installed"
                );
                assert!(
                    before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{name}/{job}: no PERL5LIB"
                );
                assert!(
                    before.contains("$HOME/perl5/bin\" >> \"$GITHUB_PATH\""),
                    "{name}/{job}: no PATH"
                );
            }
            if let Some(pos) = body.find("pytest") {
                let before = &body[..pos];
                let installs = before.contains("pip install") || before.contains("-m pip install");
                assert!(installs, "{name}/{job}: pytest not installed");
            }
        }
    }
}

#[test]
fn given_each_job_with_java_when_read_then_it_has_the_setup_java_step() {
    for (name, text) in all_workflows() {
        for (job, body) in jobs(&text) {
            let uses_java = body.lines().any(|l| {
                let l = l.trim();
                l.contains("java/ci.sh")
                    || l.contains("java/publish.sh")
                    || l.contains("mvn ")
                    || l.contains("javac ")
                    || l.starts_with("run: java ")
            });
            if uses_java {
                let first = body
                    .find("actions/setup-java@")
                    .unwrap_or_else(|| panic!("{name}/{job}: no setup-java"));
                let call = body.find("java/").expect("java call");
                assert!(first < call, "{name}/{job}: setup-java comes late");
                assert!(
                    body.contains("distribution: temurin") && body.contains("java-version: '25'"),
                    "{name}/{job}"
                );
            }
        }
        assert!(!text.contains("JAVA_HOME_25"), "{name}: old JAVA_HOME name");
    }
}

fn tag_step_run_text() -> Option<String> {
    let text = read("cpan.yml")?;
    let start = text.find("name: Check tag and skip existing release")?;
    let run = text[start..].find("run: |\n")? + start + "run: |\n".len();
    let mut out = String::new();
    for line in text[run..].lines() {
        if !line.starts_with("          ") {
            break;
        }
        out.push_str(&line[10..]);
        out.push('\n');
    }
    Some(out)
}

fn run_tag_step(tag: &str) -> bool {
    let script = tag_step_run_text().expect("tag step");
    // Stop before the network question: only the comparison is tested.
    let cut = script.find("slug=").expect("slug line");
    let script = &script[..cut];
    let dir = std::env::temp_dir().join(format!(
        "cpan-tag-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("dist")).unwrap();
    fs::write(dir.join("dist/Math-RiceMath-FiniteMath-v0.2.0.tar.gz"), "").unwrap();
    let status = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&dir)
        .env("GITHUB_REF", format!("refs/tags/{tag}"))
        .status();
    let _ = fs::remove_dir_all(&dir);
    match status {
        Ok(s) => s.success(),
        Err(e) => {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: bash: {e}"
            );
            eprintln!("bash unavailable: {e}; skipped");
            true
        }
    }
}

#[test]
fn given_the_cpan_tag_step_when_run_then_it_passes_for_the_right_tags_only() {
    if tag_step_run_text().is_none() {
        return;
    }
    assert!(run_tag_step("v0.2.0"));
    assert!(run_tag_step("perl-v0.2.0"));
    assert!(!run_tag_step("v0.2.1"));
}
