//! Every wheel job stages the licence files into python/ before `maturin build` and checks its wheels
//! with `tools/python/check_wheel_licences.py` before the upload. These tests read the workflow text,
//! refuse a copy of it that lacks the stage or the check, and run the checker on wheels made in a
//! temporary folder. The checker is run with python3 (standard library only).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";
const BUILD: &str = "maturin build";
const UPLOAD: &str = "upload-artifact";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The packaged crate has tests/ but not tools/ or .github/. These tests read repository files outside
/// the crate, so they run only in the checkout (where the gate runs them) and say so when they skip.
fn in_repository() -> bool {
    let present = repo_root().join(CHECK).exists();
    if !present {
        eprintln!("skipped: not in the repository checkout (packaged crate)");
    }
    present
}

/// Lines of a workflow file that start a job: two spaces, a name, a colon.
fn jobs(text: &str) -> Vec<&str> {
    let mut starts = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        let is_job = bare.len() > 2
            && bare.starts_with("  ")
            && !bare.starts_with("   ")
            && bare.ends_with(':')
            && bare[2..bare.len() - 1]
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '-');
        if is_job {
            starts.push(offset);
        }
        offset += line.len();
    }
    starts.push(text.len());
    starts.windows(2).map(|w| &text[w[0]..w[1]]).collect()
}

/// The problems of one workflow text. Each step that runs `maturin build` must call the stage script
/// before the build. Each job that runs `maturin build` must call the check after the last build and
/// before its last upload.
fn problems(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (n, step) in text.split("\n      - ").enumerate() {
        if let Some(build) = step.find(BUILD) {
            match step.find(STAGE) {
                Some(stage) if stage < build => {}
                _ => found.push(format!(
                    "step {n} runs `{BUILD}` without an earlier call of {STAGE}"
                )),
            }
        }
    }
    for job in jobs(text) {
        let Some(last_build) = job.rfind(BUILD) else {
            continue;
        };
        let check_ok = match (job.rfind(CHECK), job.rfind(UPLOAD)) {
            (Some(check), Some(upload)) => check > last_build && check < upload,
            (Some(check), None) => check > last_build,
            _ => false,
        };
        if !check_ok {
            let name = job.lines().next().unwrap_or("").trim();
            found.push(format!(
                "job {name} builds wheels without a call of {CHECK} before the upload"
            ));
        }
    }
    found
}

fn workflow(name: &str) -> Option<String> {
    let path = repo_root().join(".github/workflows").join(name);
    path.exists().then(|| fs::read_to_string(&path).unwrap())
}

#[test]
fn wheel_workflows_stage_and_check_every_wheel_build() {
    if !in_repository() {
        return;
    }
    let mut checked = 0;
    for name in ["wheels.yml", "platform-wheels.yml"] {
        if let Some(text) = workflow(name) {
            checked += 1;
            assert_eq!(problems(&text), Vec::<String>::new(), "{name}");
        }
    }
    assert!(checked >= 1, "wheels.yml must exist");
}

#[test]
fn a_build_step_without_the_stage_call_is_refused() {
    if !in_repository() {
        return;
    }
    let text = workflow("wheels.yml").expect("wheels.yml");
    let changed = text.replace(STAGE, "true");
    let found = problems(&changed);
    assert!(
        !found.is_empty(),
        "a copy without the stage call must be refused"
    );
    assert!(found.iter().all(|p| p.contains(STAGE)), "{found:?}");
}

#[test]
fn a_wheel_job_without_the_check_is_refused() {
    if !in_repository() {
        return;
    }
    let text = workflow("wheels.yml").expect("wheels.yml");
    let changed = text.replace(CHECK, "noop.py");
    let found = problems(&changed);
    assert!(
        !found.is_empty(),
        "a copy without the check call must be refused"
    );
    assert!(
        found.iter().all(|p| p.contains("before the upload")),
        "{found:?}"
    );
}

#[test]
fn a_check_placed_after_the_upload_is_refused() {
    if !in_repository() {
        return;
    }
    let text = workflow("wheels.yml").expect("wheels.yml");
    // Move the free-threaded check line below its upload step: the job then uploads unchecked wheels.
    let check_line = "          python -I tools/python/check_wheel_licences.py wheelhouse\n";
    let moved = text.replacen(check_line, "", 1);
    let upload_tail = "          path: wheelhouse/*.whl\n";
    let changed = moved.replacen(upload_tail, &format!("{upload_tail}{check_line}"), 1);
    assert!(
        !problems(&changed).is_empty(),
        "a check after the upload must be refused"
    );
}

/// Runs the checker on a folder holding one wheel built by a Python script with the given member texts.
fn run_checker(name: &str, members: &[(&str, &[u8])]) -> Output {
    let dir = std::env::temp_dir().join(format!("wheel-licences-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("wheelhouse")).unwrap();
    let listing: Vec<String> = members
        .iter()
        .enumerate()
        .map(|(i, (path, data))| {
            let file = dir.join(format!("member-{i}"));
            fs::write(&file, data).unwrap();
            format!("{path}\t{}\n", file.display())
        })
        .collect();
    let list = dir.join("members.tsv");
    fs::write(&list, listing.concat()).unwrap();
    let maker = r#"import sys, zipfile
out, listing = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(out, "w") as z:
    for line in open(listing, encoding="utf-8").read().splitlines():
        arc, src = line.split("\t")
        z.write(src, arc)
"#;
    let script = dir.join("make_wheel.py");
    fs::write(&script, maker).unwrap();
    let wheel = dir.join("wheelhouse/pkg-0.1.2-py3-none-any.whl");
    let built = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg(&wheel)
        .arg(&list)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    Command::new("python3")
        .arg("-I")
        .arg(repo_root().join(CHECK))
        .arg(dir.join("wheelhouse"))
        .output()
        .unwrap()
}

fn root_bytes(name: &str) -> Vec<u8> {
    fs::read(Path::new(&repo_root()).join(name)).unwrap()
}

fn licence_members(crlf: bool) -> Vec<(String, Vec<u8>)> {
    ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]
        .iter()
        .map(|f| {
            let mut data = root_bytes(f);
            if crlf {
                let text = String::from_utf8(data).unwrap().replace("\r\n", "\n");
                data = text.replace('\n', "\r\n").into_bytes();
            }
            (format!("pkg-0.1.2.dist-info/licenses/{f}"), data)
        })
        .collect()
}

fn as_refs(members: &[(String, Vec<u8>)]) -> Vec<(&str, &[u8])> {
    members
        .iter()
        .map(|(p, d)| (p.as_str(), d.as_slice()))
        .collect()
}

#[test]
fn checker_accepts_wheel_with_the_root_licence_files_and_crlf_ends() {
    if !in_repository() {
        return;
    }
    let members = licence_members(true);
    let out = run_checker("crlf", &as_refs(&members));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn checker_refuses_a_changed_copy_of_a_licence_file() {
    if !in_repository() {
        return;
    }
    let mut members = licence_members(false);
    members[2].1 = b"changed notice text\n".to_vec();
    let out = run_checker("changed", &as_refs(&members));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("NOTICE differs"));
}

#[test]
fn checker_refuses_a_wheel_without_a_licence_file() {
    if !in_repository() {
        return;
    }
    let mut members = licence_members(false);
    members.remove(1);
    let out = run_checker("missing", &as_refs(&members));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no LICENSE-APACHE"));
}
