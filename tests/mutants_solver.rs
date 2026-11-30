//! Solver regressions through the public financial functions.
use ricemath_finite_math::{Error, When, irr, rate};

#[test]
fn exact_zero_rates_keep_positive_zero_bits() {
    assert_eq!(irr(&[-1.0_f64, 1.0]).unwrap().to_bits(), 0.0_f64.to_bits());
    assert_eq!(irr(&[-1.0_f32, 1.0]).unwrap().to_bits(), 0.0_f32.to_bits());
    for when in [When::End, When::Begin] {
        assert_eq!(
            rate(1.0_f64, -1.0, 1.0, 0.0, when).unwrap().to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            rate(1.0_f32, -1.0, 1.0, 0.0, when).unwrap().to_bits(),
            0.0_f32.to_bits()
        );
    }
}

#[test]
fn public_equations_without_roots_preserve_error_details() {
    assert_eq!(
        rate(1.0_f64, 0.0, 1.0, 1.0, When::End),
        Err(Error::NoSolution {
            reason: "the equation has no sign change on the search grid",
        })
    );
    // Multiplying NPV by (1+r)^2 gives r^2 + 1, which is always positive.
    assert_eq!(
        irr(&[1.0_f64, -2.0, 2.0]),
        Err(Error::NoSolution {
            reason: "the cash flows have no root on the search grid",
        })
    );
}

#[test]
fn irr_selects_the_nearer_root_on_the_negative_side() {
    // Multiplying NPV by (1+r)^2 gives 2(r+1/2)(r-1).
    let root = irr(&[2.0_f64, -5.0, 2.0]).unwrap();
    assert_eq!(root.to_bits(), (-0.5_f64).to_bits());
    let root = irr(&[2.0_f32, -5.0, 2.0]).unwrap();
    assert_eq!(root.to_bits(), (-0.5_f32).to_bits());
}
