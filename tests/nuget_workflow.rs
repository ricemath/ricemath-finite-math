//! Given nuget.yml, when it is read, then it builds and tests the package, uploads the artifact
//! `nuget-package`, has no publish step and no key, and each action has a full commit id.

use std::fs;

fn workflow() -> String {
    fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/nuget.yml"
    ))
    .expect("nuget.yml is readable")
}

#[test]
fn given_nuget_workflow_when_read_then_it_uploads_the_artifact_and_publishes_nothing() {
    let text = workflow();
    assert!(text.contains("name: nuget-package"));
    assert!(text.contains("bash csharp/pack.sh target/csharp/native"));
    assert!(text.contains("permissions:\n  contents: read"));
    for banned in [
        "nuget push",
        "nuget.org/v3",
        "secrets.",
        "NUGET_API_KEY",
        "environment:",
    ] {
        assert!(!text.contains(banned), "found {banned}");
    }
}

#[test]
fn given_gate_when_read_then_it_runs_the_pack_script() {
    let gate = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/gate.sh"))
        .expect("gate.sh is readable");
    assert!(gate.contains("bash csharp/pack.sh || fail"));
}

#[test]
fn given_nuget_workflow_when_read_then_every_action_has_a_full_commit_id() {
    let text = workflow();
    let mut count = 0;
    for line in text.lines() {
        let line = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = line.strip_prefix("uses:") {
            let reference = rest.split_whitespace().next().unwrap_or("");
            let (name, id) = reference.split_once('@').expect("uses has a pinned id");
            assert!(
                !name.starts_with("ricemath/"),
                "no workflow of another repository: {line}"
            );
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "not a full commit id: {line}"
            );
            count += 1;
        }
    }
    assert!(count >= 4);
}
