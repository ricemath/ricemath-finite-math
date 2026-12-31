#![doc = "Check each validation page against its spec, generated fixtures, and report."]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// The names that src/generated/ declares; their own tasks bring them to the other readers.
fn generated_names() -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/generated");
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).expect("read src/generated") {
        let text = fs::read_to_string(entry.expect("entry").path()).expect("read file");
        names.extend(
            text.lines()
                .filter_map(|l| l.strip_prefix("pub fn "))
                .filter_map(|l| l.split(['(', '<']).next())
                .map(str::to_string),
        );
    }
    names
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

// The repository specs use one scalar per line; no general YAML parser is needed.
fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (name, value) = line.trim().trim_start_matches("- ").split_once(':')?;
        (name == key).then(|| value.trim().trim_matches('"'))
    })
}

fn required<'a>(text: &'a str, key: &str) -> &'a str {
    field(text, key).unwrap_or_else(|| panic!("missing spec field {key}"))
}

fn specs() -> Vec<String> {
    let mut specs: Vec<_> = fs::read_dir(root().join("spec"))
        .expect("spec directory")
        .map(|entry| entry.expect("spec entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .map(|path| fs::read_to_string(path).expect("read spec"))
        .collect();
    specs.sort();
    assert!(!specs.is_empty(), "no specs found");
    specs
}

fn page_path(spec: &str) -> String {
    format!("docs/validation/{}.md", required(spec, "name"))
}

fn section<'a>(page: &'a str, title: &str) -> &'a str {
    page.split_once(&format!("## {title}\n"))
        .unwrap_or_else(|| panic!("missing section {title}"))
        .1
        .split("\n## ")
        .next()
        .expect("section text")
        .trim()
}

fn table<'a>(page: &'a str, kind: &str, path: &str) -> Vec<&'a str> {
    let rows: Vec<Vec<_>> = section(page, "Fixture rows")
        .lines()
        .filter(|line| line.starts_with('|'))
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(
        rows.len(),
        4,
        "{path}: expected header, separator, f64, f32"
    );
    assert_eq!(
        rows[0],
        ["type", "fixture rows", "error rows", "largest error / tol"],
        "{path}: table header"
    );
    let matches: Vec<_> = rows.into_iter().filter(|row| row[0] == kind).collect();
    assert_eq!(matches.len(), 1, "{path} {kind}: table row count");
    assert_eq!(matches[0].len(), 4, "{path} {kind}: table columns");
    matches.into_iter().next().expect("one table row")
}

#[test]
fn every_spec_has_a_page() {
    for spec in specs() {
        let path = page_path(&spec);
        let page = read(&path);
        assert!(
            page.starts_with(&format!("# {}\n", required(&spec, "name"))),
            "{path}: title"
        );
        let signature = format!("Signature: {}", required(&spec, "signature"));
        assert!(
            page.lines().any(|line| line == signature),
            "{path}: signature"
        );
        let headings: Vec<_> = page
            .lines()
            .filter(|line| line.starts_with("## "))
            .collect();
        assert_eq!(
            headings,
            [
                "## Sources",
                "## Validation routes",
                "## Fixture rows",
                "## Limits"
            ],
            "{path}: sections"
        );
        let limits = field(&spec, "known_limits").unwrap_or("None stated in the spec.");
        assert_eq!(section(&page, "Limits"), limits, "{path}: limits");
    }
}

#[test]
fn every_public_function_has_a_page() {
    let lib = read("src/lib.rs");
    let skip = generated_names();
    let mut count = 0;
    for item in lib.split("pub use ").skip(1) {
        let statement = item.split_once(';').expect("use terminator").0;
        let (_, names) = statement.split_once("::").expect("use path");
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            if name.is_empty()
                || skip.iter().any(|n| n == name)
                || ["When", "Error", "Float", "Period", "Schedule"].contains(&name)
            {
                continue;
            }
            let path = format!("docs/validation/{name}.md");
            assert!(
                root().join(&path).is_file(),
                "{path}: missing re-export page"
            );
            count += 1;
        }
    }
    assert!(count > 0, "no public function re-exports found");
}

#[test]
fn sources_match_specs() {
    for spec in specs() {
        let path = page_path(&spec);
        let page = read(&path);
        let citations = spec
            .split_once("citations:\n")
            .expect("citations")
            .1
            .split("\nvalidation:")
            .next()
            .expect("citation section");
        let expected: Vec<_> = citations
            .split("  - source: ")
            .skip(1)
            .map(|entry| {
                let source = entry.lines().next().expect("source").trim_matches('"');
                let mut line = format!(
                    "- source: {source}; locator: {}; read: {}",
                    required(entry, "locator"),
                    required(entry, "read")
                );
                if let Some(via) = field(entry, "via") {
                    line.push_str("; via: ");
                    line.push_str(via);
                }
                line
            })
            .collect();
        let actual: Vec<_> = section(&page, "Sources").lines().collect();
        assert_eq!(actual, expected, "{path}: citations");
    }
}

#[test]
fn routes_match_specs() {
    for spec in specs() {
        let path = page_path(&spec);
        let page = read(&path);
        let expected: Vec<_> = spec
            .split("  - route: ")
            .skip(1)
            .map(|entry| {
                let route = entry.lines().next().expect("route");
                format!(
                    "- Route {route}: {} (test: {})",
                    required(entry, "what"),
                    required(entry, "test")
                )
            })
            .collect();
        let actual: Vec<_> = section(&page, "Validation routes").lines().collect();
        assert_eq!(actual, expected, "{path}: validation routes");
    }
}

#[test]
fn row_counts_match_fixtures() {
    for (kind, file) in [("f64", "finite.tsv"), ("f32", "finite_f32.tsv")] {
        let fixture = read(&format!("tests/fixtures/{file}"));
        for spec in specs() {
            let path = page_path(&spec);
            let page = read(&path);
            let name = required(&spec, "fixture");
            let mut rows = 0;
            let mut errors = 0;
            for line in fixture.lines().filter(|line| !line.starts_with('#')) {
                let cells: Vec<_> = line.split('\t').collect();
                if cells[0] == name {
                    assert_eq!(cells.len(), 9, "{file}: fixture columns");
                    rows += 1;
                    errors += usize::from(cells[4].starts_with("err:"));
                }
            }
            assert!(rows > 0, "{path} {kind}: no fixture rows for {name}");
            let cells = table(&page, kind, &path);
            assert_eq!(cells[1], rows.to_string(), "{path} {kind}: fixture rows");
            assert_eq!(cells[2], errors.to_string(), "{path} {kind}: error rows");
        }
    }
}

// Scan the flat report objects, keeping numeric tokens verbatim (including exponents).
fn report_field<'a>(entry: &'a str, key: &str) -> &'a str {
    entry
        .split(',')
        .find_map(|pair| {
            let (name, value) = pair.trim().split_once(':')?;
            (name.trim_matches('"') == key).then(|| value.trim().trim_matches('"'))
        })
        .unwrap_or_else(|| panic!("missing report field {key}: {entry}"))
}

#[test]
fn report_values_match() {
    let report = read("docs/validation-report.json");
    let entries: Vec<_> = report
        .split('{')
        .skip(1)
        .map(|entry| entry.split_once('}').expect("report object").0)
        .collect();
    for spec in specs() {
        let path = page_path(&spec);
        let page = read(&path);
        let mut counts = Vec::new();
        for kind in ["f64", "f32"] {
            let matches: Vec<_> = entries
                .iter()
                .filter(|entry| {
                    report_field(entry, "function") == required(&spec, "fixture")
                        && report_field(entry, "type") == kind
                })
                .collect();
            assert_eq!(matches.len(), 1, "{path} {kind}: report entry count");
            let entry = matches[0];
            let cells = table(&page, kind, &path);
            assert_eq!(
                cells[3],
                report_field(entry, "max_o_err"),
                "{path} {kind}: largest error / tol"
            );
            counts.push((report_field(entry, "rows"), report_field(entry, "errors")));
        }
        let expected = format!(
            "Report rows: f64 {}, f32 {}; report errors: f64 {}, f32 {}",
            counts[0].0, counts[1].0, counts[0].1, counts[1].1
        );
        let actual: Vec<_> = page
            .lines()
            .filter(|line| line.starts_with("Report rows:"))
            .collect();
        assert_eq!(actual, [expected], "{path} f64/f32: report counts");
    }
}

#[test]
fn no_page_without_spec() {
    let mut expected: BTreeSet<_> = specs()
        .iter()
        .map(|spec| format!("{}.md", required(spec, "name")))
        .collect();
    expected.insert("ExactNumber.md".to_owned());
    expected.insert("Fraction.md".to_owned());
    let actual: BTreeSet<_> = fs::read_dir(root().join("docs/validation"))
        .expect("docs/validation directory")
        .map(|entry| {
            let entry = entry.expect("page entry");
            assert!(
                entry.file_type().expect("page type").is_file(),
                "unexpected directory: {:?}",
                entry.path()
            );
            entry.file_name().into_string().expect("page filename")
        })
        .collect();
    assert_eq!(
        actual, expected,
        "docs/validation: files must correspond exactly to specs"
    );
}
