//! Given nuget.yml, when it is read, then only a `v*` tag publishes, each action has a full commit id,
//! and no `uses:` line names a workflow of another repository.

use std::fs;

fn workflow() -> String {
    fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/nuget.yml"
    ))
    .expect("nuget.yml is readable")
}

#[test]
fn given_nuget_workflow_when_read_then_only_a_v_tag_publishes() {
    let text = workflow();
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(
        text.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(text.contains("environment: nuget"));
    assert!(text.contains("is not set"));
    assert!(text.contains("is already on NuGet"));
    assert_eq!(text.matches("dotnet nuget push").count(), 1);
}

#[test]
fn given_nuget_workflow_when_read_then_every_action_has_a_full_commit_id() {
    let text = workflow();
    let mut count = 0;
    for line in text.lines() {
        let line = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = line.strip_prefix("uses:") {
            let reference = rest.trim().split_whitespace().next().unwrap_or("");
            let (name, id) = reference.split_once('@').expect("uses has a pinned id");
            assert!(
                !name.starts_with("ricemath/"),
                "no workflow of another repository: {line}"
            );
            assert!(
                !name.contains(".github/workflows/"),
                "no reusable workflow: {line}"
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
