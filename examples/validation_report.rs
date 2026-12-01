#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::unreachable,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Replay the generated fixtures and write deterministic JSON validation measurements.

#[path = "../tests/common/mod.rs"]
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_finite_math::{
    Float, absorption_probabilities, add, annuity_fv, annuity_pv, balance_after, compound_amount,
    continuous_amount, declining_balance, determinant, distribution_after,
    double_declining_balance, effective_rate, expected_steps, fundamental_matrix, fv,
    growing_annuity_pv, growing_perpetuity, inverse, ipmt, irr, is_row_stochastic, mirr, multiply,
    nominal_rate, nper, npv, perpetuity, pmt, power, ppmt, pv, rate, schedule, simple_interest,
    sinking_fund_payment, solve, stationary_distribution, straight_line, sum_of_years_digits,
    time_to_multiple, total_interest, total_paid,
};
use std::io::{self, Write};

fn replay<T: Float>(name: &str) -> common::Report {
    match name {
        "fv" => common::replay::<T, _>(name, |a, wh| {
            fv(a[0], a[1], a[2], a[3], wh.unwrap()).map(|v| vec![v])
        }),
        "pv" => common::replay::<T, _>(name, |a, wh| {
            pv(a[0], a[1], a[2], a[3], wh.unwrap()).map(|v| vec![v])
        }),
        "pmt" => common::replay::<T, _>(name, |a, wh| {
            pmt(a[0], a[1], a[2], a[3], wh.unwrap()).map(|v| vec![v])
        }),
        "nper" => common::replay::<T, _>(name, |a, w| {
            nper(a[0], a[1], a[2], a[3], w.unwrap()).map(|v| vec![v])
        }),
        "rate" => common::replay::<T, _>(name, |a, w| {
            rate(a[0], a[1], a[2], a[3], w.unwrap()).map(|v| vec![v])
        }),
        "ipmt" => common::replay::<T, _>(name, |a, w| {
            ipmt(
                a[0],
                common::int(a[1].to_f64()),
                a[2],
                a[3],
                a[4],
                w.unwrap(),
            )
            .map(|v| vec![v])
        }),
        "ppmt" => common::replay::<T, _>(name, |a, w| {
            ppmt(
                a[0],
                common::int(a[1].to_f64()),
                a[2],
                a[3],
                a[4],
                w.unwrap(),
            )
            .map(|v| vec![v])
        }),
        "npv" => common::replay::<T, _>(name, |a, _| npv(a[0], &a[1..]).map(|v| vec![v])),
        "irr" => common::replay::<T, _>(name, |a, _| irr(a).map(|v| vec![v])),
        "mirr" => common::replay::<T, _>(name, |a, _| mirr(&a[2..], a[0], a[1]).map(|v| vec![v])),
        "simple_interest" => common::replay::<T, _>(name, |a, _| {
            simple_interest(a[0], a[1], a[2]).map(|v| vec![v])
        }),
        "compound_amount" => common::replay::<T, _>(name, |a, _| {
            compound_amount(a[0], a[1], common::int(a[2].to_f64()), a[3]).map(|v| vec![v])
        }),
        "continuous_amount" => common::replay::<T, _>(name, |a, _| {
            continuous_amount(a[0], a[1], a[2]).map(|v| vec![v])
        }),
        "effective_rate" => common::replay::<T, _>(name, |a, _| {
            effective_rate(a[0], common::int(a[1].to_f64())).map(|v| vec![v])
        }),
        "nominal_rate" => common::replay::<T, _>(name, |a, _| {
            nominal_rate(a[0], common::int(a[1].to_f64())).map(|v| vec![v])
        }),
        "time_to_multiple" => {
            common::replay::<T, _>(name, |a, _| time_to_multiple(a[0], a[1]).map(|v| vec![v]))
        }
        "annuity_pv" => common::replay::<T, _>(name, |a, w| {
            annuity_pv(a[0], a[1], a[2], w.unwrap()).map(|v| vec![v])
        }),
        "annuity_fv" => common::replay::<T, _>(name, |a, w| {
            annuity_fv(a[0], a[1], a[2], w.unwrap()).map(|v| vec![v])
        }),
        "growing_annuity_pv" => common::replay::<T, _>(name, |a, _| {
            growing_annuity_pv(a[0], a[1], a[2], a[3]).map(|v| vec![v])
        }),
        "perpetuity" => common::replay::<T, _>(name, |a, w| {
            perpetuity(a[0], a[1], w.unwrap()).map(|v| vec![v])
        }),
        "growing_perpetuity" => common::replay::<T, _>(name, |a, _| {
            growing_perpetuity(a[0], a[1], a[2]).map(|v| vec![v])
        }),
        "sinking_fund_payment" => common::replay::<T, _>(name, |a, w| {
            sinking_fund_payment(a[0], a[1], a[2], w.unwrap()).map(|v| vec![v])
        }),
        "schedule" => common::replay::<T, _>(name, |a, _| {
            schedule(a[0], common::int(a[1].to_f64()), a[2]).map(|s| {
                let p = s
                    .into_iter()
                    .nth(common::int(a[3].to_f64()) as usize - 1)
                    .unwrap();
                vec![p.payment, p.interest, p.principal, p.balance]
            })
        }),
        "balance_after" => common::replay::<T, _>(name, |a, _| {
            balance_after(
                a[0],
                common::int(a[1].to_f64()),
                a[2],
                common::int(a[3].to_f64()),
            )
            .map(|v| vec![v])
        }),
        "total_interest" => common::replay::<T, _>(name, |a, _| {
            total_interest(a[0], common::int(a[1].to_f64()), a[2]).map(|v| vec![v])
        }),
        "total_paid" => common::replay::<T, _>(name, |a, _| {
            total_paid(a[0], common::int(a[1].to_f64()), a[2]).map(|v| vec![v])
        }),
        "straight_line" => common::replay::<T, _>(name, |a, _| {
            straight_line(a[0], a[1], common::int(a[2].to_f64())).map(|v| vec![v])
        }),
        "declining_balance" => common::replay::<T, _>(name, |a, _| {
            declining_balance(
                a[0],
                a[1],
                common::int(a[2].to_f64()),
                common::int(a[3].to_f64()),
            )
            .map(|v| vec![v])
        }),
        "double_declining_balance" => common::replay::<T, _>(name, |a, _| {
            double_declining_balance(
                a[0],
                a[1],
                common::int(a[2].to_f64()),
                common::int(a[3].to_f64()),
            )
            .map(|v| vec![v])
        }),
        "sum_of_years_digits" => common::replay::<T, _>(name, |a, _| {
            sum_of_years_digits(
                a[0],
                a[1],
                common::int(a[2].to_f64()),
                common::int(a[3].to_f64()),
            )
            .map(|v| vec![v])
        }),
        "add" => common::replay::<T, _>(name, |a, _| {
            let (r, c) = (common::size(a[0].to_f64()), common::size(a[1].to_f64()));
            let (x, y) = a[2..].split_at((r * c).min(a.len() - 2));
            let mut out = vec![T::ZERO; r * c];
            add(r, c, x, y, &mut out).map(|()| out)
        }),
        "multiply" => common::replay::<T, _>(name, |a, _| {
            let (m, k, p) = (
                common::size(a[0].to_f64()),
                common::size(a[1].to_f64()),
                common::size(a[2].to_f64()),
            );
            let (x, y) = a[3..].split_at((m * k).min(a.len() - 3));
            let mut out = vec![T::ZERO; m * p];
            multiply(m, k, p, x, y, &mut out).map(|()| out)
        }),
        "power" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(a[0].to_f64());
            let mut out = vec![T::ZERO; n * n];
            let mut work = vec![T::ZERO; 2 * n * n];
            power(n, &a[2..], common::int(a[1].to_f64()), &mut out, &mut work).map(|()| out)
        }),
        "determinant" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(a[0].to_f64());
            let mut work = vec![T::ZERO; n * n];
            determinant(n, &a[1..], &mut work).map(|v| vec![v])
        }),
        "solve" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(a[0].to_f64());
            let (x, y) = a[1..].split_at((n * n).min(a.len() - 1));
            let mut out = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; n * n];
            solve(n, x, y, &mut out, &mut work).map(|()| out)
        }),
        "inverse" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(a[0].to_f64());
            let mut out = vec![T::ZERO; n * n];
            let mut work = vec![T::ZERO; n * n];
            inverse(n, &a[1..], &mut out, &mut work).map(|()| out)
        }),
        "is_row_stochastic" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(a[0].to_f64());
            is_row_stochastic(n, &a[2..], a[1]).map(|b| vec![if b { T::ONE } else { T::ZERO }])
        }),
        "distribution_after" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(a[0].to_f64());
            let (p, s) = a[2..].split_at((n * n).min(a.len() - 2));
            let mut out = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; n];
            distribution_after(n, p, s, common::int(a[1].to_f64()), &mut out, &mut work)
                .map(|()| out)
        }),
        "stationary_distribution" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(a[0].to_f64());
            let mut out = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; 2 * n * n + n];
            stationary_distribution(n, &a[1..], &mut out, &mut work).map(|()| out)
        }),
        "fundamental_matrix" => common::replay::<T, _>(name, |a, _| {
            let t = common::size(a[0].to_f64());
            let mut out = vec![T::ZERO; t * t];
            let mut work = vec![T::ZERO; 2 * t * t];
            fundamental_matrix(t, &a[1..], &mut out, &mut work).map(|()| out)
        }),
        "expected_steps" => common::replay::<T, _>(name, |a, _| {
            let t = common::size(a[0].to_f64());
            let mut out = vec![T::ZERO; t];
            let mut work = vec![T::ZERO; 2 * t * t + t];
            expected_steps(t, &a[1..], &mut out, &mut work).map(|()| out)
        }),
        "absorption_probabilities" => common::replay::<T, _>(name, |a, _| {
            let (t, na) = (common::size(a[0].to_f64()), common::size(a[1].to_f64()));
            let (q, r) = a[2..].split_at((t * t).min(a.len() - 2));
            let mut out = vec![T::ZERO; t * na];
            let mut work = vec![T::ZERO; 3 * t * t];
            absorption_probabilities(t, na, q, r, &mut out, &mut work).map(|()| out)
        }),
        _ => unreachable!("unknown fixture function"),
    }
}

const FUNCTIONS: &str =
    "fv pv pmt nper rate ipmt ppmt npv irr mirr simple_interest compound_amount continuous_amount
    effective_rate nominal_rate time_to_multiple annuity_pv annuity_fv growing_annuity_pv
    perpetuity growing_perpetuity sinking_fund_payment schedule balance_after total_interest
    total_paid straight_line declining_balance double_declining_balance sum_of_years_digits add
    multiply power determinant solve inverse is_row_stochastic distribution_after
    stationary_distribution fundamental_matrix expected_steps absorption_probabilities";

fn entry<T: Float>(name: &str, float_type: &str) -> String {
    let r = replay::<T>(name);
    format!(
        "  {{\"function\":\"{name}\",\"type\":\"{float_type}\",\"rows\":{},\"errors\":{},\"max_o_err\":{:.3e}}}",
        r.rows, r.errors, r.max_o_err
    )
}

fn main() -> io::Result<()> {
    let path = std::env::args_os().nth(1).expect("output path required");
    let mut entries = Vec::new();
    for name in FUNCTIONS.split_ascii_whitespace() {
        entries.push(entry::<f64>(name, "f64"));
        entries.push(entry::<f32>(name, "f32"));
    }
    let mut file = std::fs::File::create(path)?;
    writeln!(file, "[\n{}\n]", entries.join(",\n"))
}
