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
fn languages_line_and_description_come_before_install() {
    let languages = README
        .lines()
        .position(|line| line.starts_with("**Languages:**"))
        .expect("no Languages line");
    let install = position("## Install").expect("no ## Install");
    assert!(
        languages < install,
        "the Languages line must come before ## Install"
    );
    assert!(languages < 4, "the Languages line must follow the title");
    assert!(
        README.contains("is a library of ready-made calculations"),
        "no plain description"
    );
}

#[test]
fn sections_are_in_order() {
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in headings {
        let at = position(heading).unwrap_or_else(|| panic!("no {heading}"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    assert!(README.contains("cargo add ricemath-finite-math"));
}

#[test]
fn page_ends_with_the_footer() {
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("MIT licence"));
    assert!(README.contains("Apache Licence 2.0"));
}

#[test]
fn release_notes_have_dates_and_a_changelog_link() {
    let notes = README
        .split_once("\n## Release notes\n")
        .expect("no notes")
        .1;
    assert!(notes.contains("0.1.2 (2026-12-14)"));
    assert!(notes.contains("0.1.1 (2026-12-08)"));
    assert!(notes.contains("0.1.0 (2026-12-08)"));
    assert!(notes.contains("/CHANGELOG.md)"));
}

#[test]
fn every_link_is_absolute_or_inside_the_page() {
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or("");
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "link {target:?} is not absolute"
        );
    }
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
        "not yet published",
        "## Other languages",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn each_function_section_has_all_parts() {
    let functions = README
        .split_once("\n## Functions\n")
        .and_then(|(_, rest)| rest.split_once("\n## Errors\n"))
        .map_or("", |(section, _)| section);
    let mut count = 0;
    for part in functions.split("\n### `").skip(1) {
        for label in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            let name = part.split('`').next().unwrap_or("");
            assert!(part.contains(label), "{name} has no {label}");
        }
        count += 1;
    }
    assert_eq!(count, 42);
}
