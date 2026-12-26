//! Given / When / Then tests of the exact simplex method (`ricemath_finite_math::simplex`).
//! Reference cases come from `tools/oracle/gen_simplex.py` (brute force over bases, fractions).
use ricemath_finite_math::Error;
use ricemath_finite_math::simplex::*;

const CASES: &str = include_str!("data/simplex_cases.tsv");

fn fr(s: &str) -> Fraction {
    match s.split_once('/') {
        Some((p, q)) => Fraction::new(p.parse().unwrap(), q.parse().unwrap()).unwrap(),
        None => Fraction::from_int(s.parse().unwrap()),
    }
}

fn list(s: &str) -> Vec<Fraction> {
    s.split(' ').filter(|t| !t.is_empty()).map(fr).collect()
}

fn add(a: Fraction, b: Fraction) -> Fraction {
    Fraction::new(
        a.numer() * b.denom() + b.numer() * a.denom(),
        a.denom() * b.denom(),
    )
    .unwrap()
}

fn mul(a: Fraction, b: Fraction) -> Fraction {
    Fraction::new(a.numer() * b.numer(), a.denom() * b.denom()).unwrap()
}

fn zero() -> Fraction {
    Fraction::ZERO
}

fn check_optimal(
    line: &str,
    r: &LpResult,
    dims: &(usize, usize),
    rel: &[Relation],
    a: &[Fraction],
    b: &[Fraction],
    want: Fraction,
) {
    let (n, m) = *dims;
    assert_eq!(r.status, LpStatus::Optimal, "{line}");
    assert_eq!(r.objective, want, "{line}");
    let mut by = zero();
    for i in 0..m {
        let mut ax = zero();
        for j in 0..n {
            ax = add(ax, mul(a[i * n + j], r.x[j]));
        }
        let d = add(b[i], mul(Fraction::from_int(-1), ax));
        assert_eq!(d, r.slack[i], "{line}");
        match rel[i] {
            Relation::Le => assert!(d.numer() >= 0, "{line}"),
            Relation::Ge => assert!(d.numer() <= 0, "{line}"),
            Relation::Eq => assert_eq!(d.numer(), 0, "{line}"),
        }
        by = add(by, mul(b[i], r.dual[i]));
        assert_eq!(mul(r.dual[i], r.slack[i]).numer(), 0, "{line}");
    }
    for j in 0..n {
        assert!(r.x[j].numer() >= 0, "{line}");
        assert_eq!(mul(r.x[j], r.reduced_cost[j]).numer(), 0, "{line}");
    }
    assert_eq!(by, r.objective, "strong duality: {line}");
}

#[test]
fn reference_cases_agree_exactly() {
    // Given the generated cases, when each is solved, then status, objective, feasibility,
    // strong duality and complementary slackness hold exactly.
    let mut count = 0;
    for line in CASES.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let sense = if f[1] == "max" {
            Sense::Maximize
        } else {
            Sense::Minimize
        };
        let (n, m): (usize, usize) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let (c, a, b) = (list(f[4]), list(f[5]), list(f[7]));
        let rel: Vec<Relation> = f[6]
            .split(' ')
            .map(|r| match r {
                "<=" => Relation::Le,
                ">=" => Relation::Ge,
                _ => Relation::Eq,
            })
            .collect();
        let mut work = vec![zero(); lp_work_len(m, n)];
        let mut pivots = 0;
        let r = lp_solve_steps(sense, &c, &a, &rel, &b, &mut work, |_, e, l| {
            if e.is_some() && l.is_some() {
                pivots += 1;
            }
            assert!(pivots < 10_000, "pivot limit: case {line}");
        })
        .unwrap();
        count += 1;
        match f[0] {
            "infeasible" => assert_eq!(r.status, LpStatus::Infeasible, "{line}"),
            "unbounded" => assert_eq!(r.status, LpStatus::Unbounded, "{line}"),
            _ => check_optimal(line, &r, &(n, m), &rel, &a, &b, fr(f[8])),
        }
    }
    assert!(count >= 120);
}

fn textbook() -> (Vec<Fraction>, Vec<Fraction>, Vec<Relation>, Vec<Fraction>) {
    let f = Fraction::from_int;
    (
        vec![f(3), f(5)],
        vec![f(1), f(0), f(0), f(2), f(3), f(2)],
        vec![Relation::Le; 3],
        vec![f(4), f(12), f(18)],
    )
}

#[test]
fn hand_case_has_optimum_36_and_shadow_prices() {
    // Given the textbook problem, when solved, then the optimum is 36 at (2, 6), duals (0, 3/2, 1).
    let (c, a, rel, b) = textbook();
    let mut work = vec![zero(); lp_work_len(3, 2)];
    let r = lp_solve(Sense::Maximize, &c, &a, &rel, &b, &mut work).unwrap();
    assert_eq!(r.status, LpStatus::Optimal);
    assert_eq!(r.objective, Fraction::from_int(36));
    assert_eq!(
        (r.x[0], r.x[1]),
        (Fraction::from_int(2), Fraction::from_int(6))
    );
    assert_eq!(
        (r.dual[0], r.dual[1], r.dual[2]),
        (zero(), Fraction::new(3, 2).unwrap(), Fraction::from_int(1))
    );
    assert!(!r.alternative_optima);
    assert_eq!(r.slack[0], Fraction::from_int(2));
}

#[test]
fn steps_show_each_tableau_and_the_end() {
    // Given the textbook problem, when solved with a callback, then it sees every pivot and the end.
    let (c, a, rel, b) = textbook();
    let mut work = vec![zero(); lp_work_len(3, 2)];
    let (mut calls, mut last_basis_ok) = (0, false);
    let r = lp_solve_steps(Sense::Maximize, &c, &a, &rel, &b, &mut work, |t, e, _l| {
        calls += 1;
        if e.is_none() {
            last_basis_ok = (0..t.rows()).all(|i| t.basis(i) < t.cols());
            assert_eq!(t.get(t.rows(), t.cols()), Fraction::from_int(36));
        }
    })
    .unwrap();
    assert_eq!(calls, r.pivots + 1);
    assert!(last_basis_ok);
}

#[test]
fn infeasible_and_unbounded_hand_cases() {
    // Given x <= 1 and x >= 2, then Infeasible; given max x with x - y <= 1, then Unbounded.
    let f = Fraction::from_int;
    let mut work = vec![zero(); 64];
    let r = lp_solve(
        Sense::Maximize,
        &[f(1)],
        &[f(1), f(1)],
        &[Relation::Le, Relation::Ge],
        &[f(1), f(2)],
        &mut work,
    )
    .unwrap();
    assert_eq!(r.status, LpStatus::Infeasible);
    let r = lp_solve(
        Sense::Maximize,
        &[f(1), f(0)],
        &[f(1), f(-1)],
        &[Relation::Le],
        &[f(1)],
        &mut work,
    )
    .unwrap();
    assert_eq!(r.status, LpStatus::Unbounded);
}

#[test]
fn negative_rhs_and_alternative_optima() {
    // Given -x <= -1 (x >= 1) and max x + y with x + y <= 4, then the optimum 4 has alternatives.
    let f = Fraction::from_int;
    let mut work = vec![zero(); 64];
    let a = [f(-1), f(0), f(1), f(1)];
    let r = lp_solve(
        Sense::Maximize,
        &[f(1), f(1)],
        &a,
        &[Relation::Le, Relation::Le],
        &[f(-1), f(4)],
        &mut work,
    )
    .unwrap();
    assert_eq!(r.objective, f(4));
    assert!(r.alternative_optima);
    assert_eq!(r.dual[0], zero());
}

#[test]
fn invalid_inputs_are_errors() {
    // Given each limited argument invalid, when solved, then an error is returned.
    let f = Fraction::from_int;
    let mut work = vec![zero(); 64];
    let one = [Relation::Le];
    let e = lp_solve(Sense::Maximize, &[], &[], &one, &[f(1)], &mut work);
    assert!(matches!(e, Err(Error::InvalidInput { name: "c", .. })));
    let e = lp_solve(Sense::Maximize, &[f(1)], &[], &[], &[], &mut work);
    assert!(matches!(e, Err(Error::InvalidInput { name: "b", .. })));
    let e = lp_solve(
        Sense::Maximize,
        &[f(1)],
        &[f(1), f(1)],
        &one,
        &[f(1)],
        &mut work,
    );
    assert!(matches!(e, Err(Error::LengthMismatch { name: "a", .. })));
    let e = lp_solve(Sense::Maximize, &[f(1)], &[f(1)], &[], &[f(1)], &mut work);
    assert!(matches!(
        e,
        Err(Error::LengthMismatch {
            name: "relations",
            ..
        })
    ));
    let e = lp_solve(
        Sense::Maximize,
        &[f(1)],
        &[f(1)],
        &one,
        &[f(1)],
        &mut work[..3],
    );
    assert!(matches!(e, Err(Error::LengthMismatch { name: "work", .. })));
    let big = vec![f(1); 65];
    let e = lp_solve(Sense::Maximize, &big, &big, &one, &[f(1)], &mut work);
    assert!(matches!(e, Err(Error::InvalidInput { name: "c", .. })));
    assert!(Fraction::new(1, 0).is_none());
    assert!(Fraction::from_float_exact(f64::NAN).is_none());
}

#[test]
fn overflow_is_an_error_not_a_wrong_result() {
    // Given huge coefficients, when solved, then NoValue is returned.
    let h = Fraction::new(i128::MAX / 3, 1).unwrap();
    let mut work = vec![zero(); 64];
    let e = lp_solve(
        Sense::Maximize,
        &[h, h],
        &[h, Fraction::from_int(7), Fraction::from_int(5), h],
        &[Relation::Le, Relation::Le],
        &[h, h],
        &mut work,
    );
    assert!(matches!(e, Err(Error::NoValue { .. })), "{e:?}");
}

#[cfg(feature = "std")]
#[test]
fn float_entry_is_exact_for_binary_fractions() {
    // Given halves and quarters, when solved from floats, then the answer is exact.
    let r = lp_solve_f64(
        Sense::Maximize,
        &[3.0, 5.0],
        &[1.0, 0.0, 0.0, 2.0, 3.0, 2.0],
        &[Relation::Le; 3],
        &[4.0, 12.0, 18.0],
    )
    .unwrap();
    assert_eq!((r.objective, r.x[0], r.x[1]), (36.0, 2.0, 6.0));
    assert_eq!(r.dual, vec![0.0, 1.5, 1.0]);
    let q = Fraction::from_float_exact(-0.1875).unwrap();
    assert_eq!((q.numer(), q.denom()), (-3, 16));
    let e = lp_solve_f64(
        Sense::Maximize,
        &[f64::INFINITY],
        &[1.0],
        &[Relation::Le],
        &[1.0],
    );
    assert!(e.is_err());
}

#[test]
fn degenerate_problem_ends() {
    // Given a vertex where three lines meet, when solved, then Bland's rule ends at the optimum.
    let f = Fraction::from_int;
    let mut work = vec![zero(); 64];
    let a = [f(1), f(0), f(0), f(1), f(1), f(1)];
    let r = lp_solve(
        Sense::Maximize,
        &[f(1), f(1)],
        &a,
        &[Relation::Le; 3],
        &[f(1), f(1), f(2)],
        &mut work,
    )
    .unwrap();
    assert_eq!(r.objective, f(2));
}
