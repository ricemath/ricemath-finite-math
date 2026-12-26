//! Given / When / Then tests: the exact fraction of the simplex module is the shared
//! `num_core::Fraction`, and the limit cases keep their old results.
use num_core::Fraction as CoreFraction;
use ricemath_finite_math::Error;
use ricemath_finite_math::simplex::{Fraction, LpStatus, Relation, Sense, lp_solve, lp_work_len};

fn takes_core(x: CoreFraction) -> i128 {
    x.numer()
}

#[test]
fn result_value_is_a_core_fraction_without_conversion() {
    // Given a solved program, when a result value goes to a function of `num_core::Fraction`,
    // then it builds with no conversion.
    let f = Fraction::from_int;
    let mut work = vec![Fraction::ZERO; lp_work_len(1, 1)];
    let r = lp_solve(
        Sense::Maximize,
        &[f(1)],
        &[f(1)],
        &[Relation::Le],
        &[f(5)],
        &mut work,
    )
    .unwrap();
    assert_eq!(r.status, LpStatus::Optimal);
    assert_eq!(takes_core(r.objective), 5);
}

#[test]
fn old_name_is_deprecated_alias() {
    // Given user code that names `Frac`, when it builds, then it builds with a deprecation warning.
    // The alias is checked from the source text, so no lint exception is needed here.
    let src = include_str!("../src/simplex.rs");
    let at = src
        .find("pub type Frac = Fraction;")
        .expect("alias present");
    let before = &src[..at];
    assert!(before.trim_end().ends_with(")]"));
    assert!(before.rfind("#[deprecated(").is_some_and(|d| at - d < 200));
}

#[test]
fn overflow_gives_no_value() {
    // Given huge coefficients, when solved, then the error is `NoValue` as before.
    let h = Fraction::new(i128::MAX / 3, 1).unwrap();
    let mut work = vec![Fraction::ZERO; 64];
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

#[test]
fn i128_min_is_refused() {
    // Given a coefficient `i128::MIN`, when solved, then the result is `NoValue`.
    let m = Fraction::from_int(i128::MIN);
    let one = Fraction::ONE;
    let mut work = vec![Fraction::ZERO; lp_work_len(1, 1)];
    let e = lp_solve(
        Sense::Maximize,
        &[m],
        &[one],
        &[Relation::Le],
        &[one],
        &mut work,
    );
    assert!(matches!(e, Err(Error::NoValue { .. })), "{e:?}");
}

#[cfg(feature = "std")]
#[test]
fn float_entry_keeps_its_conversion() {
    // Given a float program, when solved, then the result is rounded as before (two rounded integers divided).
    let r = ricemath_finite_math::simplex::lp_solve_f64(
        Sense::Maximize,
        &[1.0],
        &[3.0],
        &[Relation::Le],
        &[1.0],
    )
    .unwrap();
    assert_eq!(r.objective.to_bits(), (1.0_f64 / 3.0).to_bits());
    // A float of 2^-126 does not fit, as before.
    let e = ricemath_finite_math::simplex::lp_solve_f64(
        Sense::Maximize,
        &[1.0],
        &[1.0],
        &[Relation::Le],
        &[2f64.powi(-126)],
    );
    assert!(matches!(e, Err(Error::NoValue { .. })), "{e:?}");
}
