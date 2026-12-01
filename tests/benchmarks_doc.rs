//! Format test of `docs/benchmarks.md` and presence of the harness. No timing.
use std::fs;

const RERUN: &str =
    "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note";

fn doc() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))
        .unwrap_or_default()
}

#[test]
fn document_has_heading_command_machine_and_header() {
    let d = doc();
    assert!(d.contains("# Benchmarks of the batch API"));
    assert!(d.contains(RERUN));
    assert!(d.lines().any(|l| l.starts_with("Machine: ")));
    assert!(d.contains(
        "| function | type | size | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |"
    ));
    assert!(d.contains("bit for bit"));
}

#[test]
fn document_has_one_positive_row_per_case() {
    let d = doc();
    let rows: Vec<Vec<&str>> = d
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| function"))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 12);
    let cases = [
        ("simple_interest_batch", ["1000", "100000"]),
        ("straight_line_batch", ["1000", "100000"]),
        ("multiply", ["16x16", "128x128"]),
    ];
    for (function, sizes) in cases {
        for ty in ["f64", "f32"] {
            for size in sizes {
                let found: Vec<_> = rows
                    .iter()
                    .filter(|r| {
                        r.first() == Some(&function)
                            && r.get(1) == Some(&ty)
                            && r.get(2) == Some(&size)
                    })
                    .collect();
                assert_eq!(found.len(), 1, "{function} {ty} {size}");
                for cell in found.iter().flat_map(|r| r.iter().skip(3)) {
                    let n: f64 = cell.trim_end_matches('x').parse().unwrap_or(0.0);
                    assert!(n > 0.0, "{function} {ty} {size}: {cell}");
                }
            }
        }
    }
}

#[test]
fn harness_exists_and_names_the_api() {
    let b = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/benches/batch.rs"))
        .unwrap_or_default();
    for name in [
        "simple_interest_batch",
        "straight_line_batch",
        "multiply",
        "RICEMATH_FINITE_MATH_BATCH_KERNEL",
    ] {
        assert!(b.contains(name), "{name}");
    }
}
