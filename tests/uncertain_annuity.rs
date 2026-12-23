//! Uncertain forms of the annuity functions: gradients, value bits, warnings and checks.
use ricemath_finite_math::annuity::*;
use ricemath_finite_math::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_finite_math::{Error, When};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn central(f: &dyn Fn(&[f64]) -> f64, x: &[f64], i: usize) -> f64 {
    let h = 1e-6 * (1.0 + x[i].abs());
    let (mut a, mut b) = (x.to_vec(), x.to_vec());
    a[i] += h;
    b[i] -= h;
    (f(&a) - f(&b)) / (2.0 * h)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + b.abs())
}

#[test]
fn gradients_match_central_differences() {
    for when in [When::End, When::Begin] {
        for r in [0.0, 0.05, -0.02] {
            let x = [r, 7.5, 120.0];
            let none = [0.0; 3];
            let pv = |v: &[f64]| annuity_pv(v[0], v[1], v[2], when).unwrap();
            let fv = |v: &[f64]| annuity_fv(v[0], v[1], v[2], when).unwrap();
            let sf = |v: &[f64]| sinking_fund_payment(v[0], v[1], v[2], when).unwrap();
            let g1 = annuity_pv_propagate(x, none, None, when).unwrap().gradient;
            let g2 = annuity_fv_propagate(x, none, None, when).unwrap().gradient;
            let g3 = sinking_fund_payment_propagate(x, none, None, when)
                .unwrap()
                .gradient;
            for i in 0..3 {
                assert!(close(g1[i], central(&pv, &x, i)), "pv {r} {i}");
                assert!(close(g2[i], central(&fv, &x, i)), "fv {r} {i}");
                assert!(close(g3[i], central(&sf, &x, i)), "sink {r} {i}");
            }
        }
    }
    for (r, g) in [(0.07, 0.03), (0.04, 0.04), (0.02, 0.06)] {
        let x = [r, g, 9.0, 80.0];
        let f = |v: &[f64]| growing_annuity_pv(v[0], v[1], v[2], v[3]).unwrap();
        let gr = growing_annuity_pv_propagate(x, [0.0; 4], None)
            .unwrap()
            .gradient;
        for (i, gi) in gr.iter().enumerate() {
            assert!(close(*gi, central(&f, &x, i)), "gpv {r} {g} {i}");
        }
    }
    let x = [0.05, 100.0];
    let f = |v: &[f64]| perpetuity(v[0], v[1], When::Begin).unwrap();
    let g = perpetuity_propagate(x, [0.0; 2], None, When::Begin)
        .unwrap()
        .gradient;
    for (i, gi) in g.iter().enumerate() {
        assert!(close(*gi, central(&f, &x, i)));
    }
    let x = [0.07, 0.03, 100.0];
    let f = |v: &[f64]| growing_perpetuity(v[0], v[1], v[2]).unwrap();
    let g = growing_perpetuity_propagate(x, [0.0; 3], None)
        .unwrap()
        .gradient;
    for (i, gi) in g.iter().enumerate() {
        assert!(close(*gi, central(&f, &x, i)));
    }
}

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    let plain = annuity_pv(0.05_f64, 10.0, 100.0, When::End).unwrap();
    let o = annuity_pv_u(m(0.05, 0.0), m(10.0, 0.0), m(100.0, 0.0), When::End).unwrap();
    assert_eq!(o.value.to_bits(), plain.to_bits());
    assert_eq!(o.std_dev, 0.0);
    assert!(o.warning.is_none());
    let o = annuity_pv_u(m(0.05, 0.01), m(10.0, 0.0), m(100.0, 0.0), When::End).unwrap();
    assert_eq!(o.value.to_bits(), plain.to_bits());
    assert!(o.std_dev > 0.0);
    let p32 = annuity_fv(0.05_f32, 10.0, 100.0, When::Begin).unwrap();
    let o32 = annuity_fv_u(
        Measured::new(0.05_f32, 0.01).unwrap(),
        Measured::exact(10.0),
        Measured::exact(100.0),
        When::Begin,
    )
    .unwrap();
    assert_eq!(o32.value.to_bits(), p32.to_bits());
}

#[test]
fn std_dev_follows_the_gradient_and_the_correlation() {
    let x: [f64; 3] = [0.05, 10.0, 100.0];
    let u: [f64; 3] = [0.004, 0.5, 3.0];
    let g: [f64; 3] = annuity_pv_propagate(x, [0.0; 3], None, When::End)
        .unwrap()
        .gradient;
    let indep: f64 = (0..3).map(|i| (g[i] * u[i]).powi(2)).sum::<f64>().sqrt();
    let o = annuity_pv_propagate(x, u, None, When::End).unwrap().output;
    assert!(close(o.std_dev, indep));
    // Fully linked rate and payment: the terms add with their signs.
    let mut r = [[1.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 1.0]];
    let o = annuity_pv_propagate(x, u, Some(&r), When::End)
        .unwrap()
        .output;
    let lin = (g[0] * u[0] + g[2] * u[2]).powi(2) + (g[1] * u[1]).powi(2);
    assert!(close(o.std_dev, lin.sqrt()));
    r[0][2] = 0.5; // not symmetric
    assert!(matches!(
        annuity_pv_propagate(x, u, Some(&r), When::End),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let bad = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(annuity_pv_propagate(x, u, Some(&bad), When::End).is_err());
    let diag = [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(annuity_pv_propagate(x, u, Some(&diag), When::End).is_err());
}

#[test]
fn near_limit_warnings_name_the_input() {
    let w =
        |o: ricemath_finite_math::uncertain::Uncertain<f64>| o.warning.map(|w| (w.kind, w.input));
    // rate 0 corner
    let o = annuity_pv_u(m(0.01, 0.01), m(10.0, 0.0), m(100.0, 0.0), When::End).unwrap();
    assert_eq!(w(o), Some((WarningKind::NearLimit, "rate")));
    // nper at its lower limit
    let o = annuity_fv_u(m(0.05, 0.0), m(1.0, 0.6), m(100.0, 0.0), When::End).unwrap();
    assert_eq!(w(o), Some((WarningKind::NearLimit, "nper")));
    // perpetuity near the edge of the range
    let o = perpetuity_u(m(0.01, 0.01), m(100.0, 0.0), When::End).unwrap();
    assert_eq!(w(o), Some((WarningKind::NearLimit, "rate")));
    // growing perpetuity near the pole
    let o = growing_perpetuity_u(m(0.05, 0.01), m(0.04, 0.0), m(100.0, 0.0)).unwrap();
    assert_eq!(w(o), Some((WarningKind::NearLimit, "rate")));
    // growing annuity at the corner rate = growth is finite and warned
    let o = growing_annuity_pv_u(m(0.04, 0.01), m(0.04, 0.0), m(9.0, 0.0), m(80.0, 0.0)).unwrap();
    assert!(o.std_dev.is_finite());
    assert_eq!(w(o), Some((WarningKind::NearLimit, "rate")));
    // far from every limit: no warning
    let o =
        sinking_fund_payment_u(m(0.05, 0.001), m(10.0, 0.0), m(1000.0, 0.0), When::End).unwrap();
    assert!(o.warning.is_none());
}

#[test]
fn errors_come_from_the_plain_call_and_the_std_dev_check() {
    let e = perpetuity_u(m(-0.5, 0.01), m(1.0, 0.0), When::End).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(Error::NoValue { .. })));
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    let e = Measured::new(1.0_f64, -1.0).unwrap_err();
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
    let e = annuity_pv_propagate([0.05, 10.0, 1.0], [-1.0, 0.0, 0.0], None, When::End).unwrap_err();
    assert_eq!(
        e.to_string(),
        "std_dev of input `rate` is negative, infinite or NaN"
    );
}
