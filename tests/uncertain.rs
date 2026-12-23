//! Replay of the `sum_of_years_digits` rows of `tests/data/uncertain_reference.tsv` (mpmath, 50
//! digits). Each gradient of `sum_of_years_digits_propagate` agrees at relative tolerance 1e-9
//! (absolute 1e-12 for a derivative near 0), and the `std_dev` of `sum_of_years_digits_u` agrees too.
use ricemath_finite_math::depreciation::{sum_of_years_digits_propagate, sum_of_years_digits_u};
use ricemath_finite_math::uncertain::Measured;

fn field(s: &str, k: usize) -> &str {
    s.split(',').nth(k).unwrap()
}

#[test]
fn sum_of_years_digits_agrees_with_mpmath() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text
        .lines()
        .filter(|l| l.starts_with("sum_of_years_digits\t"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let (life, period): (u32, u32) = {
            let life = c[1].split(',').next().unwrap().trim_start_matches("life=");
            let period = c[1]
                .split(',')
                .nth(1)
                .unwrap()
                .trim_start_matches("period=");
            (life.parse().unwrap(), period.parse().unwrap())
        };
        let cost: f64 = field(c[2], 0).parse().unwrap();
        let salvage: f64 = field(c[2], 1).parse().unwrap();
        let u = [
            field(c[3], 0).parse::<f64>().unwrap(),
            field(c[3], 1).parse::<f64>().unwrap(),
        ];
        let want_g: Vec<f64> = c[4].split(',').map(|s| s.parse().unwrap()).collect();
        let want_sd: f64 = c[5].parse().unwrap();

        let p = sum_of_years_digits_propagate([cost, salvage], u, None, life, period).unwrap();
        for (g, w) in p.gradient.iter().zip(&want_g) {
            let tol = 1e-9 * w.abs() + 1e-12;
            assert!((g - w).abs() <= tol, "{line}: gradient {g} vs {w}");
        }

        let out = sum_of_years_digits_u(
            Measured::new(cost, u[0]).unwrap(),
            Measured::new(salvage, u[1]).unwrap(),
            life,
            period,
        )
        .unwrap();
        let tol = 1e-9 * want_sd.abs() + 1e-12;
        assert!(
            (out.std_dev - want_sd).abs() <= tol,
            "{line}: std_dev {} vs {want_sd}",
            out.std_dev
        );
        rows += 1;
    }
    assert_eq!(
        rows, 3,
        "every sum_of_years_digits reference row is replayed"
    );
}
