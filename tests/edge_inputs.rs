#![doc = "Edge-input contracts for every public function, for both float types."]

use ricemath_finite_math::*;
use std::panic::{RefUnwindSafe, UnwindSafe, catch_unwind};

fn no_panic<R>(name: &str, f: impl FnOnce() -> R + UnwindSafe) -> R {
    catch_unwind(f).unwrap_or_else(|_| panic!("{name} panicked"))
}

fn invalid<R: std::fmt::Debug>(r: Result<R, Error>, name: &str) {
    assert!(
        matches!(r, Err(Error::InvalidInput { name: n, .. }) if n == name),
        "{name}: {r:?}"
    );
}

fn finite<T: Float>(r: Result<T, Error>) {
    match r {
        Ok(v) => assert!(v.is_finite(), "nonfinite success: {v}"),
        Err(Error::InvalidInput { .. } | Error::NoValue { .. } | Error::NoSolution { .. }) => {}
        other => panic!("unexpected scalar result: {other:?}"),
    }
}

fn scalars<T: Float + UnwindSafe + RefUnwindSafe>(s: [T; 7]) {
    let c = T::from_f64;
    for w in [When::End, When::Begin] {
        macro_rules! check {
            ($f:ident, [$($name:ident = $base:expr),+], $call:expr) => {{
                let names = [$(stringify!($name)),+];
                let base = [$(c($base)),+];
                let call = |v: &[T]| $call(v);
                assert!(call(&base).is_ok(), "{} baseline", stringify!($f));
                for (i, name) in names.iter().enumerate() {
                    for x in s {
                        let mut args = base;
                        args[i] = x;
                        let label = format!("{} {name}={x:?} {w:?}", stringify!($f));
                        let r = no_panic(&label, || call(&args));
                        if !x.is_finite() { invalid(r, name); }
                        else {
                            if x == T::ZERO {
                                args[i] = T::ZERO;
                                assert_eq!(r, no_panic(&label, || call(&args)), "{label}");
                            }
                            finite(r);
                        }
                    }
                }
            }};
        }
        check!(
            fv,
            [rate = 0.05, nper = 2.0, pmt = -1.0, pv = 1.0],
            |v: &[T]| fv(v[0], v[1], v[2], v[3], w)
        );
        check!(
            pv,
            [rate = 0.05, nper = 2.0, pmt = -1.0, fv = 1.0],
            |v: &[T]| pv(v[0], v[1], v[2], v[3], w)
        );
        check!(
            pmt,
            [rate = 0.05, nper = 2.0, pv = 1.0, fv = 0.0],
            |v: &[T]| pmt(v[0], v[1], v[2], v[3], w)
        );
        check!(
            nper,
            [rate = 0.05, pmt = -1.0, pv = 1.0, fv = 0.0],
            |v: &[T]| nper(v[0], v[1], v[2], v[3], w)
        );
        check!(
            rate,
            [nper = 2.0, pmt = -1.0, pv = 1.0, fv = 0.0],
            |v: &[T]| rate(v[0], v[1], v[2], v[3], w)
        );
        check!(
            ipmt,
            [rate = 0.05, nper = 2.0, pv = 1.0, fv = 0.0],
            |v: &[T]| ipmt(v[0], 1, v[1], v[2], v[3], w)
        );
        check!(
            ppmt,
            [rate = 0.05, nper = 2.0, pv = 1.0, fv = 0.0],
            |v: &[T]| ppmt(v[0], 1, v[1], v[2], v[3], w)
        );
        check!(
            annuity_pv,
            [rate = 0.05, nper = 2.0, payment = 1.0],
            |v: &[T]| annuity_pv(v[0], v[1], v[2], w)
        );
        check!(
            annuity_fv,
            [rate = 0.05, nper = 2.0, payment = 1.0],
            |v: &[T]| annuity_fv(v[0], v[1], v[2], w)
        );
        check!(
            growing_annuity_pv,
            [rate = 0.05, growth = 0.01, nper = 2.0, payment = 1.0],
            |v: &[T]| growing_annuity_pv(v[0], v[1], v[2], v[3])
        );
        check!(perpetuity, [rate = 0.05, payment = 1.0], |v: &[T]| {
            perpetuity(v[0], v[1], w)
        });
        check!(
            growing_perpetuity,
            [rate = 0.05, growth = 0.01, payment = 1.0],
            |v: &[T]| growing_perpetuity(v[0], v[1], v[2])
        );
        check!(
            sinking_fund_payment,
            [rate = 0.05, nper = 2.0, future_value = 1.0],
            |v: &[T]| sinking_fund_payment(v[0], v[1], v[2], w)
        );
        check!(
            simple_interest,
            [principal = 1.0, rate = 0.05, time = 2.0],
            |v: &[T]| simple_interest(v[0], v[1], v[2])
        );
        check!(
            compound_amount,
            [principal = 1.0, annual_rate = 0.05, years = 2.0],
            |v: &[T]| compound_amount(v[0], v[1], 2, v[2])
        );
        check!(
            continuous_amount,
            [principal = 1.0, annual_rate = 0.05, years = 2.0],
            |v: &[T]| continuous_amount(v[0], v[1], v[2])
        );
        check!(effective_rate, [nominal_rate = 0.05], |v: &[T]| {
            effective_rate(v[0], 2)
        });
        check!(nominal_rate, [effective_rate = 0.05], |v: &[T]| {
            nominal_rate(v[0], 2)
        });
        check!(
            time_to_multiple,
            [rate = 0.05, multiple = 2.0],
            |v: &[T]| time_to_multiple(v[0], v[1])
        );
        check!(straight_line, [cost = 2.0, salvage = 1.0], |v: &[T]| {
            straight_line(v[0], v[1], 2)
        });
        check!(
            declining_balance,
            [cost = 2.0, salvage = 1.0],
            |v: &[T]| declining_balance(v[0], v[1], 2, 1)
        );
        check!(
            double_declining_balance,
            [cost = 2.0, salvage = 1.0],
            |v: &[T]| double_declining_balance(v[0], v[1], 2, 1)
        );
        check!(
            sum_of_years_digits,
            [cost = 2.0, salvage = 1.0],
            |v: &[T]| sum_of_years_digits(v[0], v[1], 2, 1)
        );
        check!(
            balance_after,
            [rate = 0.05, principal = 1.0],
            |v: &[T]| balance_after(v[0], 2, v[1], 1)
        );
        check!(
            total_interest,
            [rate = 0.05, principal = 1.0],
            |v: &[T]| total_interest(v[0], 2, v[1])
        );
        check!(total_paid, [rate = 0.05, principal = 1.0], |v: &[T]| {
            total_paid(v[0], 2, v[1])
        });
        check!(schedule, [rate = 0.05, principal = 1.0], |v: &[T]| {
            schedule(v[0], 2, v[1]).map(|mut it| {
                let mut sum = T::ZERO;
                for p in &mut it {
                    assert!(
                        [p.payment, p.interest, p.principal, p.balance]
                            .iter()
                            .all(|v| v.is_finite())
                    );
                    sum = p.payment;
                }
                sum
            })
        });
        check!(npv, [rate = 0.05], |v: &[T]| npv(v[0], &[-T::ONE, T::ONE]));
        check!(
            mirr,
            [finance_rate = 0.05, reinvest_rate = 0.05],
            |v: &[T]| mirr(&[-T::ONE, T::ONE], v[0], v[1])
        );
    }
}

fn counts<T: Float + UnwindSafe + RefUnwindSafe>() {
    let z = T::ZERO;
    let o = T::ONE;
    for n in [0, 1, u32::MAX] {
        macro_rules! count {
            ($name:literal, $input:literal, $expr:expr) => {{
                let r = no_panic(&format!("{} {}={n}", $name, $input), || $expr);
                if n == 0 {
                    invalid(r, $input);
                } else {
                    assert!(r.is_ok(), "{}: {r:?}", $name);
                }
            }};
        }
        count!(
            "schedule",
            "nper",
            schedule(z, n, o).map(|mut it| it.next().unwrap().payment)
        );
        count!("balance_after", "nper", balance_after(z, n, o, 0));
        count!("total_interest", "nper", total_interest(z, n, o));
        count!("total_paid", "nper", total_paid(z, n, o));
        count!("straight_line", "life", straight_line(o, z, n));
        count!("declining_balance", "life", declining_balance(o, z, n, 1));
        count!(
            "double_declining_balance",
            "life",
            double_declining_balance(o, z, n, 1)
        );
        count!(
            "sum_of_years_digits",
            "life",
            sum_of_years_digits(o, z, n, 1)
        );
        count!(
            "compound_amount",
            "periods_per_year",
            compound_amount(o, z, n, o)
        );
        count!("effective_rate", "periods_per_year", effective_rate(z, n));
        count!("nominal_rate", "periods_per_year", nominal_rate(z, n));
        for w in [When::End, When::Begin] {
            count!(
                "ipmt",
                "per",
                ipmt(z, n, T::from_f64(4294967296.0), o, z, w)
            );
            count!(
                "ppmt",
                "per",
                ppmt(z, n, T::from_f64(4294967296.0), o, z, w)
            );
            for f in [ipmt, ppmt] {
                invalid(no_panic("per > nper", || f(z, 2, o, o, z, w)), "per");
            }
        }
        for f in [
            declining_balance,
            double_declining_balance,
            sum_of_years_digits,
        ] {
            let r = no_panic(&format!("depreciation period={n}"), || f(o, z, 1, n));
            if n == 1 {
                assert_eq!(r, Ok(o));
            } else {
                invalid(r, "period");
            }
            // Equal cost and salvage makes even the largest iterative period terminate immediately.
            let r = no_panic("largest life and period", || f(o, o, u32::MAX, n));
            if n == 0 {
                invalid(r, "period");
            } else {
                assert_eq!(r, Ok(z));
            }
        }
        let r = no_panic("balance k", || balance_after(z, 1, o, n));
        if n > 1 {
            invalid(r, "k");
        } else {
            assert_eq!(r, Ok(if n == 0 { o } else { z }));
        }
    }
}

fn cash<T: Float + UnwindSafe + RefUnwindSafe>(s: [T; 7]) {
    for values in [
        vec![],
        vec![T::ONE],
        vec![T::ONE; 2],
        vec![-T::ONE; 2],
        vec![T::ZERO; 2],
    ] {
        let p = no_panic(&format!("npv {values:?}"), || npv(T::ZERO, &values));
        if values.is_empty() {
            invalid(p, "values");
        } else {
            assert_eq!(p, Ok(values.iter().fold(T::ZERO, |a, &b| a + b)));
        }
        for (name, r) in [
            ("irr", no_panic(&format!("irr {values:?}"), || irr(&values))),
            (
                "mirr",
                no_panic(&format!("mirr {values:?}"), || {
                    mirr(&values, T::ZERO, T::ZERO)
                }),
            ),
        ] {
            if values.len() < 2 {
                invalid(r, "values");
            } else {
                assert!(matches!(r, Err(Error::NoSolution { .. })), "{name}: {r:?}");
            }
        }
    }
    for x in s {
        for i in 0..2 {
            let mut v = [-T::ONE, T::ONE];
            v[i] = x;
            for r in [
                no_panic("npv entry", || npv(T::ZERO, &v)),
                no_panic("irr entry", || irr(&v)),
                no_panic("mirr entry", || mirr(&v, T::ZERO, T::ZERO)),
            ] {
                if !x.is_finite() {
                    invalid(r, "values");
                } else {
                    finite(r);
                }
            }
        }
    }
}

const OPS: [&str; 12] = [
    "add",
    "multiply",
    "power",
    "determinant",
    "solve",
    "inverse",
    "is_row_stochastic",
    "distribution_after",
    "stationary_distribution",
    "fundamental_matrix",
    "expected_steps",
    "absorption_probabilities",
];
const SHAPES: [[usize; 4]; 12] = [
    [4, 4, 4, 0],
    [4, 4, 4, 0],
    [4, 0, 4, 8],
    [4, 0, 0, 4],
    [4, 2, 2, 4],
    [4, 0, 4, 4],
    [4, 0, 0, 0],
    [4, 2, 2, 2],
    [4, 0, 2, 10],
    [4, 0, 4, 8],
    [4, 0, 2, 10],
    [4, 4, 4, 12],
];
const NAMES: [[&str; 4]; 12] = [
    ["a", "b", "out", ""],
    ["a", "b", "out", ""],
    ["a", "", "out", "work"],
    ["a", "", "", "work"],
    ["a", "b", "x", "work"],
    ["a", "", "out", "work"],
    ["p", "", "", ""],
    ["p", "start", "out", "work"],
    ["p", "", "out", "work"],
    ["q", "", "out", "work"],
    ["q", "", "out", "work"],
    ["q", "r", "out", "work"],
];

fn matrix_call<T: Float>(
    op: usize,
    d: [usize; 3],
    lens: [usize; 4],
    entry: Option<(usize, T)>,
) -> Result<T, Error> {
    let [n, k, p] = d;
    let [mut a, mut b, mut out, mut work] = lens.map(|l| vec![T::from_f64(0.25); l]);
    if let Some((slot, x)) = entry {
        if slot == 0 {
            a[0] = x;
        } else {
            b[0] = x;
        }
    }
    let r = match op {
        0 => add(n, k, &a, &b, &mut out),
        1 => multiply(n, k, p, &a, &b, &mut out),
        2 => power(n, &a, 2, &mut out, &mut work),
        3 => return determinant(n, &a, &mut work),
        4 => solve(n, &a, &b, &mut out, &mut work),
        5 => inverse(n, &a, &mut out, &mut work),
        6 => return is_row_stochastic(n, &a, T::ZERO).map(|v| if v { T::ONE } else { T::ZERO }),
        7 => distribution_after(n, &a, &b, 2, &mut out, &mut work),
        8 => stationary_distribution(n, &a, &mut out, &mut work),
        9 => fundamental_matrix(n, &a, &mut out, &mut work),
        10 => expected_steps(n, &a, &mut out, &mut work),
        _ => absorption_probabilities(n, k, &a, &b, &mut out, &mut work),
    };
    r.map(|()| {
        assert!(out.iter().all(|v| v.is_finite()));
        T::ZERO
    })
}

fn dimensions<T: Float + UnwindSafe + RefUnwindSafe>() {
    let huge = 1usize << (usize::BITS / 2 + 1);
    for op in 0..OPS.len() {
        let dims = if op == 1 {
            3
        } else if op == 0 || op == 11 {
            2
        } else {
            1
        };
        let r = no_panic(OPS[op], || {
            matrix_call::<T>(op, [huge; 3], SHAPES[op], None)
        });
        assert!(
            matches!(r, Err(Error::InvalidInput { .. })),
            "{} square overflow: {r:?}",
            OPS[op]
        );
        for slot in 0..dims {
            for n in [0, usize::MAX, huge] {
                let mut d = [2; 3];
                d[slot] = n;
                let label = format!("{} dimensions={d:?}", OPS[op]);
                let r = no_panic(&label, || matrix_call::<T>(op, d, SHAPES[op], None));
                let name = match op {
                    0 => ["rows", "cols"][slot],
                    1 => ["m", "k", "p"][slot],
                    11 => ["t", "a"][slot],
                    9 | 10 => "t",
                    _ => "n",
                };
                if n == 0 {
                    invalid(r, name);
                } else {
                    assert!(
                        matches!(
                            r,
                            Err(Error::InvalidInput { .. } | Error::LengthMismatch { .. })
                        ),
                        "{label}: {r:?}"
                    );
                }
            }
        }
        for slot in 0..4 {
            if NAMES[op][slot].is_empty() {
                continue;
            }
            for len in [0, SHAPES[op][slot] - 1, SHAPES[op][slot] + 1] {
                let mut lens = SHAPES[op];
                lens[slot] = len;
                let label = format!("{} {} length={len}", OPS[op], NAMES[op][slot]);
                let r = no_panic(&label, || matrix_call::<T>(op, [2; 3], lens, None));
                assert!(
                    matches!(r,Err(Error::LengthMismatch {name,expected,found}) if name==NAMES[op][slot] && expected==SHAPES[op][slot] && found==len),
                    "{label}: {r:?}"
                );
            }
        }
    }
}

fn entries<T: Float + UnwindSafe + RefUnwindSafe>(s: [T; 7]) {
    for op in 0..OPS.len() {
        for slot in 0..2 {
            if NAMES[op][slot].is_empty() {
                continue;
            }
            for x in s {
                let label = format!("{} {} entry={x:?}", OPS[op], NAMES[op][slot]);
                let r = no_panic(&label, || {
                    matrix_call(op, [2; 3], SHAPES[op], Some((slot, x)))
                });
                if !x.is_finite() {
                    invalid(r, NAMES[op][slot]);
                } else if !matches!(r, Err(Error::Singular)) {
                    finite(r);
                }
            }
        }
    }
    let z = T::ZERO;
    let o = T::ONE;
    assert_eq!(
        no_panic("zero determinant", || determinant(2, &[z; 4], &mut [z; 4])),
        Ok(z)
    );
    assert_eq!(
        no_panic("zero solve", || solve(
            2,
            &[z; 4],
            &[o; 2],
            &mut [z; 2],
            &mut [z; 4]
        )),
        Err(Error::Singular)
    );
    assert_eq!(
        no_panic("zero inverse", || inverse(
            2,
            &[z; 4],
            &mut [z; 4],
            &mut [z; 4]
        )),
        Err(Error::Singular)
    );
    for tol in s {
        let r = no_panic(&format!("stochastic tol={tol:?}"), || {
            is_row_stochastic(1, &[o], tol)
        });
        if !tol.is_finite() || tol < z {
            invalid(r, "tol");
        } else {
            assert_eq!(r, Ok(true));
        }
    }
    assert_eq!(
        no_panic("not stochastic", || is_row_stochastic(1, &[z], z)),
        Ok(false)
    );
    // These APIs accept finite matrices without imposing stochasticity.
    assert_eq!(
        no_panic("nonstochastic distribution", || distribution_after(
            1,
            &[z],
            &[o],
            1,
            &mut [z],
            &mut [z]
        )),
        Ok(())
    );
    assert_eq!(
        no_panic("nonstochastic stationary", || stationary_distribution(
            1,
            &[z],
            &mut [z],
            &mut [z; 3]
        )),
        Ok(())
    );
}

macro_rules! both {
    ($body:ident) => {{
        $body::<f64>([
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::from_bits(1),
            f64::MAX,
            -f64::MAX,
        ]);
        $body::<f32>([
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::from_bits(1),
            f32::MAX,
            -f32::MAX,
        ]);
    }};
}

#[test]
fn scalar_functions_special_values() {
    both!(scalars);
}
#[test]
fn count_arguments() {
    counts::<f64>();
    counts::<f32>();
}
#[test]
fn cash_flow_slices() {
    both!(cash);
}
#[test]
fn matrix_dimensions() {
    dimensions::<f64>();
    dimensions::<f32>();
}
#[test]
fn matrix_special_entries() {
    both!(entries);
}
