//! Given / When / Then checks of the public-function documentation gate.
use std::fs;
use std::process::{Command, Output};

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn check(source: &str) -> Output {
    let root = std::env::temp_dir().join(format!("fn-docs-{}", std::process::id()));
    fs::create_dir_all(root.join("src/nested")).expect("create scratch source tree");
    fs::write(root.join("src/nested/probe.rs"), source).expect("write probe source");
    let output = Command::new("python3")
        .arg("-I")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/lint/check_fn_docs.py"
        ))
        .arg(&root)
        .output()
        .expect("run documentation checker");
    fs::remove_dir_all(root).expect("remove scratch source tree");
    output
}

#[test]
fn public_function_sections_are_required() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given an undocumented public function, when checked, then all missing sections are named.
    let output = check("pub fn missing() -> Result<(), Error> { Ok(()) }\n");
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stderr).expect("UTF-8 diagnostic");
    for text in [
        "src/nested/probe.rs:1",
        "missing",
        "# Usage",
        "# Examples",
        "# See also",
        "# Errors",
    ] {
        assert!(diagnostic.contains(text), "{diagnostic}");
    }

    let docs =
        "/// # Usage\n/// Call it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related.\n";
    // Given three sections, when a multiline Result function is checked, then Errors is required.
    let output = check(&format!(
        "{docs}#[inline]\npub fn fallible<T>(\n arg: Result<T, Error>,\n) -> core::result::Result<T, Error> {{ arg }}\n"
    ));
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stderr).expect("UTF-8 diagnostic");
    assert!(diagnostic.contains("# Errors"), "{diagnostic}");
    assert!(!diagnostic.contains("# Usage"), "{diagnostic}");

    // Given complete sections and intervening attributes, when checked, then the function passes.
    let output = check(&format!(
        "{docs}/// # Errors\n/// Invalid input.\n#[cfg_attr(\n feature = \"std\",\n inline\n)]\npub fn complete() -> Result<(), Error> {{ Ok(()) }}\n"
    ));
    assert!(output.status.success(), "{output:?}");

    // Given an infallible function with a Result argument, when checked, then Errors is optional.
    let output = check(&format!(
        "{docs}pub fn infallible(arg: Result<(), Error>) -> bool {{ arg.is_ok() }}\n"
    ));
    assert!(output.status.success(), "{output:?}");

    // Given a callback returning Result, when the outer return is bool, then Errors is optional.
    let output = check(&format!(
        "{docs}pub fn callback<F: Fn() -> Result<(), Error>>(f: F) -> bool {{ f().is_ok() }}\n"
    ));
    assert!(output.status.success(), "{output:?}");

    // Given each absent section, when checked, then that section is rejected individually.
    for section in ["Usage", "Examples", "See also"] {
        let incomplete = docs.replace(&format!("/// # {section}\n"), "");
        let output = check(&format!("{incomplete}pub fn incomplete() {{}}\n"));
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let diagnostic = String::from_utf8(output.stderr).expect("UTF-8 diagnostic");
        assert!(diagnostic.contains(&format!("# {section}")), "{diagnostic}");
    }

    // Given headings only inside an example fence, when checked, then they do not count.
    let output = check(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn fenced() {}\n",
    );
    assert_eq!(output.status.code(), Some(1));

    // Given a documented neighbor, when the next function lacks docs, then it still fails.
    let output = check(&format!(
        "{docs}pub fn first() {{}}\npub fn second() {{}}\n"
    ));
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stderr).expect("UTF-8 diagnostic");
    assert!(diagnostic.contains("second"), "{diagnostic}");

    // Given private functions and function-like text in comments/strings, then these are ignored.
    let output = check(
        "fn private() {}\npub(crate) fn internal() {}\n// pub fn comment() {}\n/* outer /* nested */ pub fn comment() {} */\nconst TEXT: &str = r#\"pub fn string() {}\"#;\n",
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn crate_public_function_docs_pass() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the crate source, when the gate checker runs, then every public function passes.
    let output = Command::new("python3")
        .arg("-I")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/lint/check_fn_docs.py"
        ))
        .output()
        .expect("run documentation checker");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn every_public_function_states_its_precision_rule() {
    // Given every public function in src/*.rs, when its doc is read, then it holds a Precision
    // section that names caller-type computation and one final rounding (D45).
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut count = 0;
    for entry in fs::read_dir(dir).expect("read src") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read source");
        let lines: Vec<&str> = text.lines().collect();
        for (n, line) in lines.iter().enumerate() {
            if !line.starts_with("pub fn ") || line.contains("batch_kernel") {
                continue;
            }
            let mut doc = String::new();
            let mut k = n;
            while k > 0
                && (lines[k - 1].starts_with("///")
                    || lines[k - 1].starts_with("#[")
                    || lines[k - 1].starts_with(' '))
            {
                k -= 1;
                doc.push_str(lines[k]);
                doc.push('\n');
            }
            let at = format!("{}: {line}", path.display());
            assert!(doc.contains("# Precision"), "{at}");
            assert!(doc.contains("caller-type computation"), "{at}");
            assert!(doc.contains("rounded once"), "{at}");
            count += 1;
        }
    }
    // 121 public functions (the 4 of whole_task included;  (the 8 of bonds and daycount, the 9 of dated and the 4 of simplex included) (plain and _u / _propagate forms); each one states its precision rule.
    assert_eq!(count, 121);
}

#[test]
fn plan_describes_bindings_as_present() {
    // Given the present binding folders, when PLAN.md is read, then it lists them as present.
    let root = env!("CARGO_MANIFEST_DIR");
    let plan = fs::read_to_string(format!("{root}/PLAN.md")).expect("PLAN.md");
    assert!(plan.contains("Present binding surfaces"));
    assert!(!plan.contains("other languages;"));
    for dir in ["capi", "wasm", "go", "excel", "matlab", "perl", "python"] {
        assert!(
            std::path::Path::new(&format!("{root}/{dir}")).is_dir(),
            "{dir}"
        );
    }
}

fn normalized(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn spec_names() -> Vec<String> {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut names: Vec<String> = fs::read_dir(format!("{root}/spec"))
        .expect("read spec")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "yaml"))
        // The bond and day count functions have no binding yet: later tasks add them to the tables.
        .filter(|p| {
            let text = fs::read_to_string(p).expect("read spec");
            !text.contains("\nmodule: bonds\n")
                && !text.contains("\nmodule: daycount\n")
                && !text.contains("\nmodule: dated\n")
                && !text.contains("\nmodule: whole_task\n")
        })
        .map(|p| p.file_stem().expect("stem").to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn six_documentation_tables_name_all_42_functions() {
    // Given README and the validation, C, Go, Python and wasm tables, when normalized function
    // names are compared with the 42 spec names, then all 42 appear in each document.
    let root = env!("CARGO_MANIFEST_DIR");
    let names = spec_names();
    assert_eq!(names.len(), 42);
    let mut texts: Vec<(String, String)> = Vec::new();
    for doc in [
        "README.md",
        "docs/c-api.md",
        "docs/go.md",
        "docs/python.md",
        "docs/wasm.md",
    ] {
        let text = fs::read_to_string(format!("{root}/{doc}")).expect("read doc");
        texts.push((doc.to_string(), normalized(&text)));
    }
    let mut validation_text = String::new();
    for e in fs::read_dir(format!("{root}/docs/validation")).expect("validation dir") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "md") {
            validation_text.push_str(&fs::read_to_string(p).expect("read validation page"));
        }
    }
    texts.push(("docs/validation".to_string(), normalized(&validation_text)));
    let mut missing = Vec::new();
    for (doc, text) in &texts {
        for n in &names {
            if !text.contains(&normalized(n)) {
                missing.push(format!("{doc}: {n}"));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn tracked_text_has_no_absolute_machine_paths() {
    if !tool_present("git", "--version") {
        return;
    }
    // Given tracked source and documents, when scanned (build products excluded), then no
    // absolute home path appears.
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("git")
        .args(["-C", root, "ls-files"])
        .output()
        .expect("git ls-files");
    assert!(out.status.success());
    let banned = [["/", "home", "/"].concat(), ["/", "Users", "/"].concat()];
    let mut hits = Vec::new();
    for rel in String::from_utf8(out.stdout).expect("utf8").lines() {
        if rel.starts_with("tests/fixtures/")
            || rel.starts_with("target/")
            || rel.starts_with("docs/worker-notes/")
            || rel == "tests/fn_docs.rs"
        {
            continue;
        }
        let Ok(text) = fs::read_to_string(format!("{root}/{rel}")) else {
            continue;
        };
        if banned.iter().any(|b| text.contains(b.as_str())) {
            hits.push(rel.to_string());
        }
    }
    assert!(hits.is_empty(), "{hits:?}");
}
