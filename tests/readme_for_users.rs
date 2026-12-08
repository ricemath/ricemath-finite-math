//! Checks that `README.md` is a crate page for Rust users and holds no repository work text.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-finite-math"));
}

#[test]
fn install_example_and_citations_are_in_order() {
    let install = position("## Install").expect("no ## Install");
    let example = position("## Example").expect("no ## Example");
    let citations = position("## Citations and licence").expect("no ## Citations and licence");
    assert!(install < example, "## Install must come before ## Example");
    assert!(
        example < citations,
        "## Example must come before ## Citations and licence"
    );
    assert!(README.contains("cargo add ricemath-finite-math"));
}

#[test]
fn no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn other_languages_come_after_the_example() {
    if let Some(other) = position("## Other languages") {
        let example = position("## Example").expect("no ## Example");
        assert!(
            example < other,
            "## Other languages must come after ## Example"
        );
    }
}

#[test]
fn each_language_has_a_header_status_and_link() {
    let other = README
        .split_once("\n## Other languages\n")
        .map_or("", |(_, after)| after);
    let other = other
        .split_once("\n## ")
        .map_or(other, |(section, _)| section);
    for (header, doc) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let body = other
            .split_once(&format!("{header}\n"))
            .map(|(_, after)| after);
        let body = body.expect(header);
        let body = body
            .split_once("\n### ")
            .map_or(body, |(section, _)| section);
        let status_ok = body.contains("Status: complete, not yet published.")
            || body.contains("Status: partial.");
        assert!(status_ok, "{header} has no status");
        assert!(
            body.contains(&format!("]({doc})")),
            "{header} has no link to {doc}"
        );
    }
}
