//! Replay of `tests/data/uncertain_loans_reference.tsv` (mpmath, 50 digits): each gradient of each `_u`
//! function agrees at relative tolerance 1e-9 (absolute 1e-12 for a derivative near 0).
use ricemath_finite_math::When;
use ricemath_finite_math::amortization::*;
use ricemath_finite_math::annuity::*;
use ricemath_finite_math::depreciation::*;

fn num(s: &str) -> f64 {
    s.parse().unwrap()
}

fn when(i: u32) -> When {
    if i == 0 { When::End } else { When::Begin }
}

fn gradient(name: &str, x: &[f64], i0: u32, i1: u32) -> Vec<f64> {
    let zero2 = [0.0; 2];
    let zero3 = [0.0; 3];
    match name {
        "annuity_pv" => annuity_pv_propagate([x[0], x[1], x[2]], zero3, None, when(i0))
            .unwrap()
            .gradient
            .to_vec(),
        "annuity_fv" => annuity_fv_propagate([x[0], x[1], x[2]], zero3, None, when(i0))
            .unwrap()
            .gradient
            .to_vec(),
        "growing_annuity_pv" => {
            growing_annuity_pv_propagate([x[0], x[1], x[2], x[3]], [0.0; 4], None)
                .unwrap()
                .gradient
                .to_vec()
        }
        "perpetuity" => perpetuity_propagate([x[0], x[1]], zero2, None, when(i0))
            .unwrap()
            .gradient
            .to_vec(),
        "growing_perpetuity" => growing_perpetuity_propagate([x[0], x[1], x[2]], zero3, None)
            .unwrap()
            .gradient
            .to_vec(),
        "sinking_fund_payment" => {
            sinking_fund_payment_propagate([x[0], x[1], x[2]], zero3, None, when(i0))
                .unwrap()
                .gradient
                .to_vec()
        }
        "balance_after" => balance_after_propagate([x[0], x[1]], zero2, None, i0, i1)
            .unwrap()
            .gradient
            .to_vec(),
        "total_interest" => total_interest_propagate([x[0], x[1]], zero2, None, i0)
            .unwrap()
            .gradient
            .to_vec(),
        "total_paid" => total_paid_propagate([x[0], x[1]], zero2, None, i0)
            .unwrap()
            .gradient
            .to_vec(),
        "straight_line" => straight_line_propagate([x[0], x[1]], zero2, None, i0)
            .unwrap()
            .gradient
            .to_vec(),
        "declining_balance" => declining_balance_propagate([x[0], x[1]], zero2, None, i0, i1)
            .unwrap()
            .gradient
            .to_vec(),
        "double_declining_balance" => {
            double_declining_balance_propagate([x[0], x[1]], zero2, None, i0, i1)
                .unwrap()
                .gradient
                .to_vec()
        }
        other => panic!("unknown function {other}"),
    }
}

#[test]
fn gradients_agree_with_mpmath() {
    let text = include_str!("data/uncertain_loans_reference.tsv");
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let x: Vec<f64> = c[1..5]
            .iter()
            .filter(|s| !s.is_empty())
            .map(|s| num(s))
            .collect();
        let (i0, i1): (u32, u32) = (c[5].parse().unwrap(), c[6].parse().unwrap());
        let want: Vec<f64> = c[7..11]
            .iter()
            .filter(|s| !s.is_empty())
            .map(|s| num(s))
            .collect();
        let got = gradient(c[0], &x, i0, i1);
        assert_eq!(got.len(), want.len(), "{line}");
        for (k, (g, w)) in got.iter().zip(&want).enumerate() {
            let tol = 1e-9 * w.abs() + 1e-12;
            assert!((g - w).abs() <= tol, "{} {k}: got {g}, want {w}", c[0]);
        }
        seen.insert(c[0].to_string());
    }
    assert_eq!(seen.len(), 12, "every _u function has a reference row");
}
