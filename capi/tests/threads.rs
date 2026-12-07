//! Concurrent C calls reproduce a serial fixture replay, including each error code.
use core::ffi::CStr;
use ricemath_finite_math_capi as capi;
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
    detail: capi::RmFiniteErrorDetail,
}

fn dimension(value: f64) -> Result<usize, String> {
    assert!(value >= 0.0 && value.fract() == 0.0);
    if value == 0.0 {
        return Ok(0);
    }
    value
        .to_string()
        .parse()
        .map_err(|e| format!("fixture dimension: {e}"))
}

fn call(row: &Row) -> Result<Outcome, String> {
    let a = &row.args;
    let n = if row.function == "inverse" {
        dimension(*a.first().ok_or("inverse dimension missing")?)?
    } else {
        1
    };
    let mut out = vec![-12345.25; (n * n).max(1)];
    let mut work = vec![0.0; (n * n).max(1)];
    let mut detail = capi::fault_of(&ricemath_finite_math::Error::Singular, &[]).detail();
    let status = match row.function.as_str() {
        "fv" => {
            let [rate, nper, payment, present, ..] = a.as_slice() else {
                return Err("fv fixture needs four arguments".into());
            };
            // SAFETY: outputs and detail are initialized and disjoint.
            unsafe {
                capi::rm_finite_fv(
                    *rate,
                    *nper,
                    *payment,
                    *present,
                    row.when,
                    out.as_mut_ptr(),
                    &raw mut detail,
                )
            }
        }
        "irr" => {
            // SAFETY: inputs stay alive and output and detail are disjoint.
            unsafe { capi::rm_finite_irr(a.as_ptr(), a.len(), out.as_mut_ptr(), &raw mut detail) }
        }
        "inverse" => {
            let input = a.get(1..).ok_or("inverse input missing")?;
            // SAFETY: reader checked input length; output, work and detail are disjoint and large enough.
            unsafe {
                capi::rm_finite_inverse(
                    n,
                    input.as_ptr(),
                    out.as_mut_ptr(),
                    work.as_mut_ptr(),
                    &raw mut detail,
                )
            }
        }
        other => return Err(format!("unknown fixture function {other}")),
    };
    Ok(Outcome {
        status,
        detail,
        bits: out.iter().map(|v| v.to_bits()).collect(),
    })
}

#[test]
fn concurrent_fixture_replay() {
    replay_with(4, 5);
}

#[test]
fn eight_concurrent_callers_match_baseline() {
    // Given eight callers with their own detail structs, when each repeats every row, then results equal the baseline.
    replay_with(8, 6);
}

#[cfg(test)]
fn replay_with(workers: usize, repeats: usize) {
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
            let n = dimension(*args.first().expect("inverse dimension")).unwrap();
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
            .spawn(|| {
                rows.iter()
                    .map(|row| call(row).unwrap())
                    .collect::<Vec<_>>()
            })
            .join()
            .unwrap()
    });
    assert!(baseline.iter().any(|out| out.status != 0));
    assert!(baseline.iter().any(|out| out.status == 0));
    let ready = Barrier::new(workers);
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for start in 0..workers {
            let (rows, baseline, ready) = (&rows, &baseline, &ready);
            handles.push(scope.spawn(move || {
                ready.wait();
                for _ in 0..repeats {
                    for offset in 0..rows.len() {
                        let i = (start + offset) % rows.len();
                        assert_eq!(
                            call(rows.get(i).expect("wrapped row index")).unwrap(),
                            *baseline.get(i).expect("matching baseline index"),
                            "{} case {} start {start}",
                            rows.get(i).expect("wrapped row index").function,
                            rows.get(i).expect("wrapped row index").case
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
        "threads: {} rows, {skipped} skipped, {workers} threads x {repeats} repeats",
        rows.len()
    );
}

#[test]
fn code_decodes_on_another_thread() {
    // First thread: a failing call with a position part (rate is argument 0), then it ends.
    let code = thread::spawn(|| {
        let mut out = 0.0;
        // SAFETY: out is a live, writable f64.
        unsafe {
            capi::rm_finite_fv(
                -1.0,
                120.0,
                -100.0,
                -100.0,
                0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        }
    })
    .join()
    .unwrap();
    assert_eq!(code, 257);
    thread::spawn(move || {
        let mut out = 0.0;
        // A different failing call on this thread: null out, argument 5.
        // SAFETY: a null out is rejected before any write.
        let other = unsafe {
            capi::rm_finite_fv(
                0.01,
                120.0,
                -100.0,
                -100.0,
                0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(other, 1542);
        // SAFETY: out is a live, writable f64.
        let bad_when = unsafe {
            capi::rm_finite_fv(0.01, 1.0, 0.0, 1.0, 9, &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(bad_when, 1281);
        assert_eq!(capi::rm_finite_error_kind(code), 1);
        // SAFETY: the function returns a static, nul-terminated string.
        let name = unsafe { CStr::from_ptr(capi::rm_finite_error_kind_name(code)) };
        assert_eq!(name, c"invalid_input");
        assert_eq!((code >> 8) - 1, 0);
    })
    .join()
    .unwrap();
}
