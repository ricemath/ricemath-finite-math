//! Replay the generated fixtures and write deterministic JSON validation measurements.

#[path = "../tests/common/mod.rs"]
mod common;
#[path = "validation_extra/mod.rs"]
mod validation_extra;

use ricemath_finite_math::{
    Error, Float, absorption_probabilities, add, annuity_fv, annuity_pv, balance_after,
    compound_amount, continuous_amount, declining_balance, determinant, distribution_after,
    double_declining_balance, effective_rate, expected_steps, fundamental_matrix, fv,
    growing_annuity_pv, growing_perpetuity, inverse, ipmt, irr, is_row_stochastic, mirr, multiply,
    nominal_rate, nper, npv, perpetuity, pmt, power, ppmt, pv, rate, schedule, simple_interest,
    sinking_fund_payment, solve, stationary_distribution, straight_line, sum_of_years_digits,
    time_to_multiple, total_interest, total_paid,
};
use std::io::{self, Write};

fn malformed() -> Error {
    Error::InvalidInput {
        name: "fixture",
        reason: "missing fixture argument or timing",
    }
}
fn argument<T: Copy>(args: &[T], index: usize) -> Result<T, Error> {
    args.get(index).copied().ok_or_else(malformed)
}
fn tail<T>(args: &[T], offset: usize) -> Result<&[T], Error> {
    args.get(offset..).ok_or_else(malformed)
}
fn replay<T: Float>(name: &str) -> io::Result<common::Report> {
    Ok(match name {
        "fv" => common::replay::<T, _>(name, |a, wh| {
            fv(
                argument(a, 0)?,
                argument(a, 1)?,
                argument(a, 2)?,
                argument(a, 3)?,
                wh.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "pv" => common::replay::<T, _>(name, |a, wh| {
            pv(
                argument(a, 0)?,
                argument(a, 1)?,
                argument(a, 2)?,
                argument(a, 3)?,
                wh.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "pmt" => common::replay::<T, _>(name, |a, wh| {
            pmt(
                argument(a, 0)?,
                argument(a, 1)?,
                argument(a, 2)?,
                argument(a, 3)?,
                wh.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "nper" => common::replay::<T, _>(name, |a, w| {
            nper(
                argument(a, 0)?,
                argument(a, 1)?,
                argument(a, 2)?,
                argument(a, 3)?,
                w.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "rate" => common::replay::<T, _>(name, |a, w| {
            rate(
                argument(a, 0)?,
                argument(a, 1)?,
                argument(a, 2)?,
                argument(a, 3)?,
                w.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "ipmt" => common::replay::<T, _>(name, |a, w| {
            ipmt(
                argument(a, 0)?,
                common::int(argument(a, 1)?.to_f64()),
                argument(a, 2)?,
                argument(a, 3)?,
                argument(a, 4)?,
                w.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "ppmt" => common::replay::<T, _>(name, |a, w| {
            ppmt(
                argument(a, 0)?,
                common::int(argument(a, 1)?.to_f64()),
                argument(a, 2)?,
                argument(a, 3)?,
                argument(a, 4)?,
                w.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "npv" => common::replay::<T, _>(name, |a, _| {
            npv(argument(a, 0)?, tail(a, 1)?).map(|v| vec![v])
        }),
        "irr" => common::replay::<T, _>(name, |a, _| irr(a).map(|v| vec![v])),
        _ => return replay_cash_and_interest::<T>(name),
    })
}
fn replay_cash_and_interest<T: Float>(name: &str) -> io::Result<common::Report> {
    Ok(match name {
        "mirr" => common::replay::<T, _>(name, |a, _| {
            mirr(tail(a, 2)?, argument(a, 0)?, argument(a, 1)?).map(|v| vec![v])
        }),
        "simple_interest" => common::replay::<T, _>(name, |a, _| {
            simple_interest(argument(a, 0)?, argument(a, 1)?, argument(a, 2)?).map(|v| vec![v])
        }),
        "compound_amount" => common::replay::<T, _>(name, |a, _| {
            compound_amount(
                argument(a, 0)?,
                argument(a, 1)?,
                common::int(argument(a, 2)?.to_f64()),
                argument(a, 3)?,
            )
            .map(|v| vec![v])
        }),
        "continuous_amount" => common::replay::<T, _>(name, |a, _| {
            continuous_amount(argument(a, 0)?, argument(a, 1)?, argument(a, 2)?).map(|v| vec![v])
        }),
        "effective_rate" => common::replay::<T, _>(name, |a, _| {
            effective_rate(argument(a, 0)?, common::int(argument(a, 1)?.to_f64())).map(|v| vec![v])
        }),
        "nominal_rate" => common::replay::<T, _>(name, |a, _| {
            nominal_rate(argument(a, 0)?, common::int(argument(a, 1)?.to_f64())).map(|v| vec![v])
        }),
        "time_to_multiple" => common::replay::<T, _>(name, |a, _| {
            time_to_multiple(argument(a, 0)?, argument(a, 1)?).map(|v| vec![v])
        }),
        _ => return replay_group_1::<T>(name),
    })
}
fn replay_group_1<T: Float>(name: &str) -> io::Result<common::Report> {
    Ok(match name {
        "annuity_pv" => common::replay::<T, _>(name, |a, w| {
            annuity_pv(
                argument(a, 0)?,
                argument(a, 1)?,
                argument(a, 2)?,
                w.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "annuity_fv" => common::replay::<T, _>(name, |a, w| {
            annuity_fv(
                argument(a, 0)?,
                argument(a, 1)?,
                argument(a, 2)?,
                w.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "growing_annuity_pv" => common::replay::<T, _>(name, |a, _| {
            growing_annuity_pv(
                argument(a, 0)?,
                argument(a, 1)?,
                argument(a, 2)?,
                argument(a, 3)?,
            )
            .map(|v| vec![v])
        }),
        "perpetuity" => common::replay::<T, _>(name, |a, w| {
            perpetuity(argument(a, 0)?, argument(a, 1)?, w.ok_or_else(malformed)?).map(|v| vec![v])
        }),
        "growing_perpetuity" => common::replay::<T, _>(name, |a, _| {
            growing_perpetuity(argument(a, 0)?, argument(a, 1)?, argument(a, 2)?).map(|v| vec![v])
        }),
        "sinking_fund_payment" => common::replay::<T, _>(name, |a, w| {
            sinking_fund_payment(
                argument(a, 0)?,
                argument(a, 1)?,
                argument(a, 2)?,
                w.ok_or_else(malformed)?,
            )
            .map(|v| vec![v])
        }),
        "schedule" => common::replay::<T, _>(name, |a, _| {
            schedule(
                argument(a, 0)?,
                common::int(argument(a, 1)?.to_f64()),
                argument(a, 2)?,
            )
            .and_then(|s| {
                let p = s
                    .into_iter()
                    .nth(
                        common::size(argument(a, 3)?.to_f64())
                            .checked_sub(1)
                            .ok_or_else(malformed)?,
                    )
                    .ok_or_else(malformed)?;
                Ok(vec![p.payment, p.interest, p.principal, p.balance])
            })
        }),
        _ => return replay_amortization::<T>(name),
    })
}
fn replay_amortization<T: Float>(name: &str) -> io::Result<common::Report> {
    Ok(match name {
        "balance_after" => common::replay::<T, _>(name, |a, _| {
            balance_after(
                argument(a, 0)?,
                common::int(argument(a, 1)?.to_f64()),
                argument(a, 2)?,
                common::int(argument(a, 3)?.to_f64()),
            )
            .map(|v| vec![v])
        }),
        "total_interest" => common::replay::<T, _>(name, |a, _| {
            total_interest(
                argument(a, 0)?,
                common::int(argument(a, 1)?.to_f64()),
                argument(a, 2)?,
            )
            .map(|v| vec![v])
        }),
        "total_paid" => common::replay::<T, _>(name, |a, _| {
            total_paid(
                argument(a, 0)?,
                common::int(argument(a, 1)?.to_f64()),
                argument(a, 2)?,
            )
            .map(|v| vec![v])
        }),
        "straight_line" => common::replay::<T, _>(name, |a, _| {
            straight_line(
                argument(a, 0)?,
                argument(a, 1)?,
                common::int(argument(a, 2)?.to_f64()),
            )
            .map(|v| vec![v])
        }),
        "declining_balance" => common::replay::<T, _>(name, |a, _| {
            declining_balance(
                argument(a, 0)?,
                argument(a, 1)?,
                common::int(argument(a, 2)?.to_f64()),
                common::int(argument(a, 3)?.to_f64()),
            )
            .map(|v| vec![v])
        }),
        _ => return replay_group_2::<T>(name),
    })
}
fn replay_group_2<T: Float>(name: &str) -> io::Result<common::Report> {
    Ok(match name {
        "double_declining_balance" => common::replay::<T, _>(name, |a, _| {
            double_declining_balance(
                argument(a, 0)?,
                argument(a, 1)?,
                common::int(argument(a, 2)?.to_f64()),
                common::int(argument(a, 3)?.to_f64()),
            )
            .map(|v| vec![v])
        }),
        "sum_of_years_digits" => common::replay::<T, _>(name, |a, _| {
            sum_of_years_digits(
                argument(a, 0)?,
                argument(a, 1)?,
                common::int(argument(a, 2)?.to_f64()),
                common::int(argument(a, 3)?.to_f64()),
            )
            .map(|v| vec![v])
        }),
        "add" => common::replay::<T, _>(name, |a, _| {
            let (r, c) = (
                common::size(argument(a, 0)?.to_f64()),
                common::size(argument(a, 1)?.to_f64()),
            );
            let (x, y) = tail(a, 2)?.split_at((r * c).min(a.len() - 2));
            let mut out = vec![T::ZERO; r * c];
            add(r, c, x, y, &mut out).map(|()| out)
        }),
        "multiply" => common::replay::<T, _>(name, |a, _| {
            let (m, k, p) = (
                common::size(argument(a, 0)?.to_f64()),
                common::size(argument(a, 1)?.to_f64()),
                common::size(argument(a, 2)?.to_f64()),
            );
            let (x, y) = tail(a, 3)?.split_at((m * k).min(a.len() - 3));
            let mut out = vec![T::ZERO; m * p];
            multiply(m, k, p, x, y, &mut out).map(|()| out)
        }),
        "power" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(argument(a, 0)?.to_f64());
            let mut out = vec![T::ZERO; n * n];
            let mut work = vec![T::ZERO; 2 * n * n];
            power(
                n,
                tail(a, 2)?,
                common::int(argument(a, 1)?.to_f64()),
                &mut out,
                &mut work,
            )
            .map(|()| out)
        }),
        "determinant" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(argument(a, 0)?.to_f64());
            let mut work = vec![T::ZERO; n * n];
            determinant(n, tail(a, 1)?, &mut work).map(|v| vec![v])
        }),
        "solve" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(argument(a, 0)?.to_f64());
            let (x, y) = tail(a, 1)?.split_at((n * n).min(a.len() - 1));
            let mut out = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; n * n];
            solve(n, x, y, &mut out, &mut work).map(|()| out)
        }),
        "inverse" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(argument(a, 0)?.to_f64());
            let mut out = vec![T::ZERO; n * n];
            let mut work = vec![T::ZERO; n * n];
            inverse(n, tail(a, 1)?, &mut out, &mut work).map(|()| out)
        }),
        _ => return replay_group_3::<T>(name),
    })
}
fn replay_group_3<T: Float>(name: &str) -> io::Result<common::Report> {
    Ok(match name {
        "is_row_stochastic" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(argument(a, 0)?.to_f64());
            is_row_stochastic(n, tail(a, 2)?, argument(a, 1)?)
                .map(|b| vec![if b { T::ONE } else { T::ZERO }])
        }),
        "distribution_after" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(argument(a, 0)?.to_f64());
            let (p, s) = tail(a, 2)?.split_at((n * n).min(a.len() - 2));
            let mut out = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; n];
            distribution_after(
                n,
                p,
                s,
                common::int(argument(a, 1)?.to_f64()),
                &mut out,
                &mut work,
            )
            .map(|()| out)
        }),
        "stationary_distribution" => common::replay::<T, _>(name, |a, _| {
            let n = common::size(argument(a, 0)?.to_f64());
            let mut out = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; 2 * n * n + n];
            stationary_distribution(n, tail(a, 1)?, &mut out, &mut work).map(|()| out)
        }),
        "fundamental_matrix" => common::replay::<T, _>(name, |a, _| {
            let t = common::size(argument(a, 0)?.to_f64());
            let mut out = vec![T::ZERO; t * t];
            let mut work = vec![T::ZERO; 2 * t * t];
            fundamental_matrix(t, tail(a, 1)?, &mut out, &mut work).map(|()| out)
        }),
        "expected_steps" => common::replay::<T, _>(name, |a, _| {
            let t = common::size(argument(a, 0)?.to_f64());
            let mut out = vec![T::ZERO; t];
            let mut work = vec![T::ZERO; 2 * t * t + t];
            expected_steps(t, tail(a, 1)?, &mut out, &mut work).map(|()| out)
        }),
        "absorption_probabilities" => common::replay::<T, _>(name, |a, _| {
            let (t, na) = (
                common::size(argument(a, 0)?.to_f64()),
                common::size(argument(a, 1)?.to_f64()),
            );
            let (q, r) = tail(a, 2)?.split_at((t * t).min(a.len() - 2));
            let mut out = vec![T::ZERO; t * na];
            let mut work = vec![T::ZERO; 3 * t * t];
            absorption_probabilities(t, na, q, r, &mut out, &mut work).map(|()| out)
        }),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unknown fixture function",
            ));
        }
    })
}

const FUNCTIONS: &str =
    "fv pv pmt nper rate ipmt ppmt npv irr mirr simple_interest compound_amount continuous_amount
    effective_rate nominal_rate time_to_multiple annuity_pv annuity_fv growing_annuity_pv
    perpetuity growing_perpetuity sinking_fund_payment schedule balance_after total_interest
    total_paid straight_line declining_balance double_declining_balance sum_of_years_digits add
    multiply power determinant solve inverse is_row_stochastic distribution_after
    stationary_distribution fundamental_matrix expected_steps absorption_probabilities";

fn entry<T: Float>(name: &str, float_type: &str) -> io::Result<String> {
    let r = replay::<T>(name)?;
    for (row, _) in &r.values {
        if let Some(when) = row.when {
            assert_eq!(common::when(row), when);
        }
    }
    Ok(format!(
        "  {{\"function\":\"{name}\",\"type\":\"{float_type}\",\"rows\":{},\"errors\":{},\"max_o_err\":{:.3e}}}",
        r.rows, r.errors, r.max_o_err
    ))
}

fn main() -> io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "output path required"))?;
    let mut entries = Vec::new();
    for name in FUNCTIONS.split_ascii_whitespace() {
        entries.push(entry::<f64>(name, "f64")?);
        entries.push(entry::<f32>(name, "f32")?);
    }
    entries.extend(validation_extra::entries()?);
    let mut file = std::fs::File::create(path)?;
    writeln!(file, "[\n{}\n]", entries.join(",\n"))
}
