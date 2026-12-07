//! Given / When / Then checks of the public-function documentation gate.
use std::fs;
use std::process::{Command, Output};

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
    assert_eq!(count, 44);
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
