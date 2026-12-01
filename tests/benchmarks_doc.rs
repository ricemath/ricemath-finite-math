//! Format test of `docs/benchmarks.md` and presence of the harness. No timing.
use std::fs;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HEADER: &str = "| function | type | size | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |";

fn read(path: &str) -> String {
    fs::read_to_string(format!("{ROOT}/{path}")).unwrap_or_default()
}

#[test]
fn document_has_heading_command_machine_and_header() {
    let d = read("docs/benchmarks.md");
    assert!(d.contains("# Benchmarks of the batch API"));
    assert!(d.contains(
        "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note"
    ));
    assert!(d.lines().any(|l| l.starts_with("Machine: ")));
    assert!(d.contains(HEADER));
    assert!(d.contains("bit for bit"));
}

#[test]
fn document_has_one_positive_row_per_case() {
    let d = read("docs/benchmarks.md");
    let rows: Vec<Vec<&str>> = d
        .lines()
        .filter(|l| l.starts_with("| ") && *l != HEADER)
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 12);
    for (function, sizes) in [
        ("simple_interest_batch", ["1000", "100000"]),
        ("straight_line_batch", ["1000", "100000"]),
        ("multiply", ["16x16", "128x128"]),
    ] {
        for (ty, size) in ["f64", "f32"].iter().flat_map(|t| sizes.map(|s| (*t, s))) {
            let found: Vec<_> = rows
                .iter()
                .filter(|r| r.get(..3) == Some(&[function, ty, size][..]))
                .collect();
            assert_eq!(found.len(), 1, "{function} {ty} {size}");
            for cell in found.iter().flat_map(|r| r.iter().skip(3)) {
                let n: f64 = cell.trim_end_matches('x').parse().unwrap_or(0.0);
                assert!(n > 0.0, "{function} {ty} {size}: {cell}");
            }
        }
    }
}

#[test]
fn harness_exists_and_names_the_api() {
    let b = read("benches/batch.rs");
    for name in [
        "simple_interest_batch",
        "straight_line_batch",
        "multiply",
        "RICEMATH_FINITE_MATH_BATCH_KERNEL",
    ] {
        assert!(b.contains(name), "{name}");
    }
}
