//! C ABI replay of the exact linear programming reference file: objective and status of every case.
#![expect(
    clippy::unwrap_used,
    clippy::std_instead_of_core,
    clippy::borrow_as_ptr,
    reason = "test code reads a fixed reference file and passes buffers to the C functions"
)]
use ricemath_finite_math_capi::simplex::*;
use std::ptr::{null, null_mut};

fn frac(t: &str) -> (i64, i64) {
    let mut p = t.split('/');
    (
        p.next().unwrap().parse().unwrap(),
        p.next().map_or(1, |d| d.parse().unwrap()),
    )
}

fn nums(s: &str) -> (Vec<i64>, Vec<i64>) {
    s.split_whitespace().map(frac).unzip()
}

#[test]
fn reference_cases_replay_through_the_c_abi() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/data/simplex_cases.tsv"
    ))
    .unwrap();
    let mut count = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (kind, sense) = (f[0], i32::from(f[1] == "min"));
        let (n, m): (usize, usize) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let ((c, cd), (a, ad), (b, bd)) = (nums(f[4]), nums(f[5]), nums(f[7]));
        let rel: Vec<i32> = f[6]
            .split_whitespace()
            .map(|r| match r {
                "<=" => -1,
                "=" => 0,
                _ => 1,
            })
            .collect();
        let (mut x, mut xd) = (vec![0_i64; n], vec![0_i64; n]);
        let (mut on, mut od) = (0_i64, 0_i64);
        let (mut s, mut sd, mut du, mut dud) = (
            vec![0_i64; m],
            vec![0_i64; m],
            vec![0_i64; m],
            vec![0_i64; m],
        );
        let (mut r, mut rd) = (vec![0_i64; n], vec![0_i64; n]);
        let out = RmFiniteLpExactOut {
            x_num: x.as_mut_ptr(),
            x_den: xd.as_mut_ptr(),
            objective_num: &mut on,
            objective_den: &mut od,
            slack_num: s.as_mut_ptr(),
            slack_den: sd.as_mut_ptr(),
            dual_num: du.as_mut_ptr(),
            dual_den: dud.as_mut_ptr(),
            reduced_cost_num: r.as_mut_ptr(),
            reduced_cost_den: rd.as_mut_ptr(),
        };
        let mut st = -1;
        // SAFETY: every array has the stated count and outlives the call.
        let code = unsafe {
            rm_finite_lp_solve_exact(
                sense,
                n,
                m,
                c.as_ptr(),
                cd.as_ptr(),
                a.as_ptr(),
                ad.as_ptr(),
                rel.as_ptr(),
                b.as_ptr(),
                bd.as_ptr(),
                &mut st,
                &out,
                null_mut(),
            )
        };
        assert_eq!(code, 0, "{line}");
        match kind {
            "opt" => {
                assert_eq!(st, 0, "{line}");
                assert_eq!((on, od), frac(f[8]), "{line}");
            }
            "infeasible" => assert_eq!(st, 1),
            _ => assert_eq!(st, 2),
        }
        count += 1;
    }
    assert!(count > 100);
}

#[test]
fn invalid_input_is_an_error_and_null_is_checked() {
    let one = [1_i64];
    let mut st = 0;
    // SAFETY: n = 0 is rejected before any array is read; the pointers are valid anyway.
    let code = unsafe {
        rm_finite_lp_solve_exact(
            0,
            0,
            1,
            one.as_ptr(),
            one.as_ptr(),
            one.as_ptr(),
            one.as_ptr(),
            [-1_i32].as_ptr(),
            one.as_ptr(),
            one.as_ptr(),
            &mut st,
            null(),
            null_mut(),
        )
    };
    assert_ne!(code, 0);
}
