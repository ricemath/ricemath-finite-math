#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    clippy::multiple_unsafe_ops_per_block,
    clippy::unreachable,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Concurrent C calls reproduce a serial fixture replay, including each error record.
use ricemath_finite_math_capi::{self as capi, RmFiniteError};
use std::{sync::Barrier, thread};

struct Row {
    function: String,
    case: u32,
    when: i32,
    args: Vec<f64>,
}

#[derive(Debug, PartialEq)]
struct Outcome {
    status: i32,
    bits: Vec<u64>,
    record: RmFiniteError,
}

fn call(row: &Row) -> Outcome {
    let a = &row.args;
    let n = if row.function == "inverse" {
        a[0] as usize
    } else {
        1
    };
    let mut out = vec![-12345.25; (n * n).max(1)];
    let mut work = vec![0.0; (n * n).max(1)];
    // SAFETY: fixture inputs stay alive, inverse input length was checked by the reader,
    // and out/work are initialized, disjoint and large enough for the C length rules.
    let status = unsafe {
        match row.function.as_str() {
            "fv" => capi::rm_finite_fv(a[0], a[1], a[2], a[3], row.when, out.as_mut_ptr()),
            "irr" => capi::rm_finite_irr(a.as_ptr(), a.len(), out.as_mut_ptr()),
            "inverse" => {
                capi::rm_finite_inverse(n, a[1..].as_ptr(), out.as_mut_ptr(), work.as_mut_ptr())
            }
            _ => unreachable!(),
        }
    };
    let mut record = RmFiniteError {
        expected: 0,
        found: 0,
        status: -1,
        name: [0; 28],
        reason: [0; 80],
    };
    // SAFETY: record is exclusive initialized storage for one error record.
    assert_eq!(unsafe { capi::rm_finite_last_error(&raw mut record) }, 0);
    Outcome {
        status,
        bits: out.iter().map(|v| v.to_bits()).collect(),
        record,
    }
}

#[test]
fn concurrent_fixture_replay() {
    let mut rows = Vec::new();
    let mut skipped = 0;
    for line in include_str!("../../tests/fixtures/finite.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function\t") || line.is_empty() {
            continue;
        }
        let fields: Vec<_> = line.split('\t').take(4).collect();
        assert_eq!(fields.len(), 4);
        if !matches!(fields[0], "fv" | "irr" | "inverse") {
            continue;
        }
        let args: Vec<f64> = fields[3]
            .split(',')
            .map(|v| v.parse().expect("fixture argument"))
            .collect();
        if fields[0] == "inverse" {
            assert!(args[0] >= 0.0 && args[0].fract() == 0.0);
            let n = args[0] as usize;
            if args.len() - 1 != n * n {
                skipped += 1;
                continue;
            }
        }
        rows.push(Row {
            function: fields[0].to_owned(),
            case: fields[1].parse().expect("fixture case"),
            when: match fields[2] {
                "end" | "-" => 0,
                "begin" => 1,
                other => panic!("unknown timing {other}"),
            },
            args,
        });
    }
    for name in ["fv", "irr", "inverse"] {
        assert!(rows.iter().any(|row| row.function == name));
    }
    let baseline = thread::scope(|scope| {
        scope
            .spawn(|| rows.iter().map(call).collect::<Vec<_>>())
            .join()
            .unwrap()
    });
    assert!(baseline.iter().any(|out| out.status != 0));
    assert!(baseline.iter().any(|out| out.status == 0));
    let ready = Barrier::new(4);
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for start in 0..4 {
            let (rows, baseline, ready) = (&rows, &baseline, &ready);
            handles.push(scope.spawn(move || {
                ready.wait();
                for _ in 0..5 {
                    for offset in 0..rows.len() {
                        let i = (start + offset) % rows.len();
                        assert_eq!(
                            call(&rows[i]),
                            baseline[i],
                            "{} case {} start {start}",
                            rows[i].function,
                            rows[i].case
                        );
                    }
                }
            }));
        }
        for handle in handles {
            handle.join().unwrap();
        }
    });
    eprintln!(
        "threads: {} rows, {skipped} skipped, 4 threads x 5 repeats",
        rows.len()
    );
}
