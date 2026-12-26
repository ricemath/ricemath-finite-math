//! Plain C ABI for WebAssembly. One instance is for one thread.
//! A Rust panic traps the instance; JavaScript receives a `WebAssembly.RuntimeError`.
//! Lists use the standard allocator; the core allocates nothing.
use core::{
    cell::RefCell,
    ffi::{CStr, c_char},
};
use ricemath_finite_math::simplex::{
    Fraction, LpStatus, Relation, Sense, lp_solve, lp_solve_f64, lp_solve_steps, lp_work_len,
};
use ricemath_finite_math::uncertain::{Propagated, UncertainError};
use ricemath_finite_math::{Error, Float};
use ricemath_finite_math_capi::{
    error_status, rm_finite_status_name, rm_finite_version, when_from_code,
};
/// A malformed ABI call.
pub const RM_FINITE_WASM_BAD_CALL: i32 = 100;
macro_rules! names { ($($name:literal),*) => { [$($name),*] }; }
/// Stable function numbering, shared with the fixture inventory.
pub const FUNCTION_NAMES: [&CStr; 50] = names! {
    c"fv", c"pv", c"pmt", c"nper", c"rate", c"ipmt",
    c"ppmt", c"npv", c"irr", c"mirr", c"simple_interest", c"compound_amount",
    c"continuous_amount", c"effective_rate", c"nominal_rate", c"time_to_multiple", c"annuity_pv", c"annuity_fv",
    c"growing_annuity_pv", c"perpetuity", c"growing_perpetuity", c"sinking_fund_payment", c"schedule", c"balance_after",
    c"total_interest", c"total_paid", c"straight_line", c"declining_balance", c"double_declining_balance", c"sum_of_years_digits",
    c"add", c"multiply", c"power", c"determinant", c"solve", c"inverse",
    c"is_row_stochastic", c"distribution_after", c"stationary_distribution", c"fundamental_matrix", c"expected_steps", c"absorption_probabilities",
    c"bond_price", c"bond_yield", c"bond_duration", c"zero_coupon_price", c"zero_coupon_yield", c"day_count_factor",
    c"days_between", c"is_leap_year"
};
/// Failure to decode a call, or an error from the core.
#[derive(Debug)]
pub enum Fault {
    /// Malformed arguments, timing code or function number.
    BadCall(&'static str),
    /// Valid ABI call rejected by the core.
    Core(Error),
}
fn integer(value: f64) -> Result<u32, Fault> {
    if !(0.0..=f64::from(u32::MAX)).contains(&value) || value.fract() != 0.0 {
        return Err(Fault::BadCall(
            "integer must be whole and in 0..=4294967295",
        ));
    }
    if value == 0.0 {
        return Ok(0);
    }
    // A validated nonzero integer has an unbiased exponent in 0..=31.
    // Shift its exact binary significand to obtain the integer without a float cast.
    let bits = value.to_bits();
    let exponent = u32::try_from((bits >> 52) & 0x7ff)
        .map_err(|_| Fault::BadCall("integer exponent out of range"))?;
    let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    u32::try_from(significand >> (1075 - exponent))
        .map_err(|_| Fault::BadCall("integer out of range"))
}
fn bounded(length: Option<usize>) -> Result<usize, Fault> {
    length
        .filter(|&n| n <= 16_777_216)
        .ok_or(Fault::BadCall("buffer size exceeds limit"))
}
fn argument(args: &[f64], index: usize) -> Result<f64, Fault> {
    args.get(index)
        .copied()
        .ok_or(Fault::BadCall("not enough arguments"))
}
fn dimension(value: u32) -> Result<usize, Fault> {
    usize::try_from(value).map_err(|_| Fault::BadCall("buffer size exceeds limit"))
}
fn array_sizes(
    function: u32,
    args: &[f64],
    n: usize,
    second: usize,
    count: usize,
) -> Result<(usize, usize), Fault> {
    Ok(match function {
        30 => (count, 0),
        31 => {
            let p = dimension(integer(argument(args, 2)?)?)?;
            bounded(second.checked_mul(p))?;
            (bounded(n.checked_mul(p))?, 0)
        }
        32 | 39 => (count, bounded(count.checked_mul(2))?),
        33 => (1, count),
        34 => (n, count),
        35 => (count, count),
        36 => (1, 0),
        37 => (n, n),
        38 | 40 => (
            n,
            bounded(count.checked_mul(2).and_then(|v| v.checked_add(n)))?,
        ),
        _ => (
            bounded(n.checked_mul(second))?,
            bounded(count.checked_mul(3))?,
        ),
    })
}
fn array_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_finite_math::{absorbing, linsys, markov, matrix};
    let prefix = match function {
        31 => 3,
        30 | 32 | 36 | 37 | 41 => 2,
        _ => 1,
    };
    if args.len() < prefix {
        return Err(Fault::BadCall("not enough arguments"));
    }
    let n = dimension(integer(argument(args, 0)?)?)?;
    let second = if matches!(function, 30..=32 | 37 | 41) {
        dimension(integer(argument(args, 1)?)?)?
    } else {
        0
    };
    let count = bounded(n.checked_mul(if matches!(function, 30 | 31) {
        second
    } else {
        n
    }))?;
    let (output, workspace) = array_sizes(function, args, n, second, count)?;
    bounded(Some(output))?;
    bounded(Some(workspace))?;
    bounded(Some(args.len() - prefix))?;
    let a: Vec<T> = args
        .get(prefix..)
        .ok_or(Fault::BadCall("not enough arguments"))?
        .iter()
        .map(|&v| T::from_f64(v))
        .collect();
    let (x, y) = a.split_at(count.min(a.len()));
    let mut result = vec![T::ZERO; output];
    let mut work = vec![T::ZERO; workspace];
    match function {
        30 => matrix::add(n, second, x, y, &mut result),
        31 => matrix::multiply(
            n,
            second,
            dimension(integer(argument(args, 2)?)?)?,
            x,
            y,
            &mut result,
        ),
        32 => matrix::power(
            n,
            &a,
            u32::try_from(second).map_err(|_| Fault::BadCall("integer out of range"))?,
            &mut result,
            &mut work,
        ),
        33 => linsys::determinant(n, &a, &mut work).map(|v| result.fill(v)),
        34 => linsys::solve(n, x, y, &mut result, &mut work),
        35 => linsys::inverse(n, &a, &mut result, &mut work),
        36 => markov::is_row_stochastic(n, &a, T::from_f64(argument(args, 1)?))
            .map(|v| result.fill(if v { T::ONE } else { T::ZERO })),
        37 => markov::distribution_after(
            n,
            x,
            y,
            u32::try_from(second).map_err(|_| Fault::BadCall("integer out of range"))?,
            &mut result,
            &mut work,
        ),
        38 => markov::stationary_distribution(n, &a, &mut result, &mut work),
        39 => absorbing::fundamental_matrix(n, &a, &mut result, &mut work),
        40 => absorbing::expected_steps(n, &a, &mut result, &mut work),
        _ => absorbing::absorption_probabilities(n, second, x, y, &mut result, &mut work),
    }
    .map_err(Fault::Core)?;
    out.extend(result.into_iter().map(Float::to_f64));
    Ok(())
}
fn bond_from<T: Float>(
    args: &[f64],
    at: usize,
) -> Result<ricemath_finite_math::bonds::Bond<T>, Fault> {
    Ok(ricemath_finite_math::bonds::Bond {
        face: T::from_f64(argument(args, at)?),
        coupon_rate: T::from_f64(argument(args, at + 1)?),
        frequency: integer(argument(args, at + 2)?)?,
        periods: integer(argument(args, at + 3)?)?,
        redemption: T::from_f64(argument(args, at + 4)?),
        next_coupon_fraction: T::from_f64(argument(args, at + 5)?),
    })
}
fn date_from(args: &[f64], at: usize) -> Result<ricemath_finite_math::daycount::Date, Fault> {
    let year = i32::try_from(integer(argument(args, at)?)?)
        .map_err(|_| Fault::BadCall("integer out of range"))?;
    Ok((
        year,
        integer(argument(args, at + 1)?)?,
        integer(argument(args, at + 2)?)?,
    ))
}
/// A day count is far below 2^31, so it converts to `f64` exactly.
fn whole(value: i64) -> Result<f64, Fault> {
    i32::try_from(value)
        .map(f64::from)
        .map_err(|_| Fault::BadCall("integer out of range"))
}
fn day_count_call<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_finite_math::daycount;
    let convention = match integer(argument(args, 6)?)? {
        0 => daycount::Convention::Thirty360BondBasis,
        1 => daycount::Convention::Thirty360European,
        2 => daycount::Convention::Actual360,
        3 => daycount::Convention::Actual365Fixed,
        4 => daycount::Convention::Actual364,
        5 => daycount::Convention::ActualActualIsda,
        6 => daycount::Convention::ActualActualIcma {
            next_coupon: date_from(args, 7)?,
            frequency: integer(argument(args, 10)?)?,
        },
        _ => {
            return Err(Fault::Core(Error::InvalidInput {
                name: "convention",
                reason: "must be 0 to 6",
            }));
        }
    };
    let f = daycount::day_count_factor::<T>(date_from(args, 0)?, date_from(args, 3)?, convention)
        .map_err(Fault::Core)?;
    out.extend([
        f.factor.to_f64(),
        whole(f.numerator)?,
        whole(f.denominator)?,
    ]);
    Ok(())
}
/// Bonds and day counts (ids 42 to 49). Results: price 3 values, duration 4, day count factor
/// 3 (factor, numerator, denominator), the others 1.
fn bond_call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_finite_math::{bonds, daycount};
    let count = |n: usize| {
        if args.len() == n {
            Ok(())
        } else {
            Err(Fault::BadCall("wrong argument count"))
        }
    };
    let t = |i: usize| argument(args, i).map(T::from_f64);
    match function {
        42 => {
            count(7)?;
            let p = bonds::bond_price(&bond_from::<T>(args, 0)?, t(6)?).map_err(Fault::Core)?;
            out.extend([p.dirty, p.accrued, p.clean].map(Float::to_f64));
        }
        43 => {
            count(7)?;
            let y = bonds::bond_yield(t(0)?, &bond_from::<T>(args, 1)?).map_err(Fault::Core)?;
            out.push(y.to_f64());
        }
        44 => {
            count(7)?;
            let d = bonds::bond_duration(&bond_from::<T>(args, 0)?, t(6)?).map_err(Fault::Core)?;
            out.extend(
                [d.macaulay, d.modified, d.convexity, d.price_change_1bp].map(Float::to_f64),
            );
        }
        45 => {
            count(4)?;
            let v = bonds::zero_coupon_price(t(0)?, t(1)?, integer(argument(args, 2)?)?, t(3)?)
                .map_err(Fault::Core)?;
            out.push(v.to_f64());
        }
        46 => {
            count(4)?;
            let v = bonds::zero_coupon_yield(t(0)?, t(1)?, integer(argument(args, 2)?)?, t(3)?)
                .map_err(Fault::Core)?;
            out.push(v.to_f64());
        }
        47 => {
            count(11)?;
            day_count_call::<T>(args, out)?;
        }
        48 => {
            count(6)?;
            let d = daycount::days_between(date_from(args, 0)?, date_from(args, 3)?)
                .map_err(Fault::Core)?;
            out.push(whole(d)?);
        }
        _ => {
            count(1)?;
            let year = date_from(&[argument(args, 0)?, 1.0, 1.0], 0)?.0;
            out.push(if daycount::is_leap_year(year) {
                1.0
            } else {
                0.0
            });
        }
    }
    Ok(())
}
fn cash_flow_call<T: Float>(function: u32, args: &[f64]) -> Result<T, Fault> {
    let minimum = match function {
        7 => 1,
        9 => 2,
        _ => 0,
    };
    if args.len() < minimum {
        return Err(Fault::BadCall("not enough arguments"));
    }
    let a: Vec<T> = args.iter().map(|&v| T::from_f64(v)).collect();
    match (function, a.as_slice()) {
        (7, &[rate, ref values @ ..]) => ricemath_finite_math::cash_flows::npv(rate, values),
        (9, &[finance, reinvest, ref values @ ..]) => {
            ricemath_finite_math::cash_flows::mirr(values, finance, reinvest)
        }
        _ => ricemath_finite_math::cash_flows::irr(&a),
    }
    .map_err(Fault::Core)
}
fn schedule_call<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() != 4 {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let nper = integer(argument(args, 1)?)?;
    let k = integer(argument(args, 3)?)?;
    if (nper != 0 && k > nper) || (k == 0 && nper > 100_000) {
        return Err(Fault::BadCall("schedule index or length exceeds limit"));
    }
    let schedule = ricemath_finite_math::amortization::schedule(
        T::from_f64(argument(args, 0)?),
        nper,
        T::from_f64(argument(args, 2)?),
    )
    .map_err(Fault::Core)?;
    let items = if k == 0 { dimension(nper)? } else { 1 };
    out.reserve(bounded(items.checked_mul(4))?);
    for p in schedule
        .skip(if k == 0 { 0 } else { dimension(k)? - 1 })
        .take(items)
    {
        out.extend([p.payment, p.interest, p.principal, p.balance].map(Float::to_f64));
    }
    Ok(())
}
/// Dispatch directly to the core, rounding float inputs to `T` and widening results.
/// Clears `out` before decoding, including on failure.
///
/// # Errors
/// Returns [`Fault::BadCall`] for malformed ABI arguments and [`Fault::Core`]
/// when the selected core function rejects the input or cannot produce a value.
pub fn call<T: Float>(
    function: u32,
    when: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    out.clear();
    macro_rules! input {
        ($ty:ident, $args:ident, f $i:literal) => {
            $ty::from_f64(argument($args, $i)?)
        };
        ($ty:ident, $args:ident, i $i:literal) => {
            integer(argument($args, $i)?)?
        };
    }
    macro_rules! fixed {
        ($module:ident::$name:ident, $($kind:ident $i:literal),*; $($w:ident)?) => {{
            fn invoke<T: Float>(args: &[f64], when: i32) -> Result<T, Fault> {
                let _ = when;
                if args.len() != [$(stringify!($i)),*].len() {
                    return Err(Fault::BadCall("wrong argument count"));
                }
                $(let $w = when_from_code(when).ok_or(Fault::BadCall("when must be 0 or 1"))?;)?
                ricemath_finite_math::$module::$name($(input!(T, args, $kind $i),)* $($w)?)
                    .map_err(Fault::Core)
            }
            invoke::<T>(args, when)
        }};
    }
    let value = match function {
        0 => fixed!(tvm::fv, f 0, f 1, f 2, f 3; w),
        1 => fixed!(tvm::pv, f 0, f 1, f 2, f 3; w),
        2 => fixed!(tvm::pmt, f 0, f 1, f 2, f 3; w),
        3 => fixed!(periods_rate::nper, f 0, f 1, f 2, f 3; w),
        4 => fixed!(periods_rate::rate, f 0, f 1, f 2, f 3; w),
        5 => fixed!(payment_parts::ipmt, f 0, i 1, f 2, f 3, f 4; w),
        6 => fixed!(payment_parts::ppmt, f 0, i 1, f 2, f 3, f 4; w),
        7..=9 => {
            out.push(cash_flow_call::<T>(function, args)?.to_f64());
            return Ok(());
        }
        10 => fixed!(interest::simple_interest, f 0, f 1, f 2;),
        11 => fixed!(interest::compound_amount, f 0, f 1, i 2, f 3;),
        12 => fixed!(interest::continuous_amount, f 0, f 1, f 2;),
        13 => fixed!(interest::effective_rate, f 0, i 1;),
        14 => fixed!(interest::nominal_rate, f 0, i 1;),
        15 => fixed!(interest::time_to_multiple, f 0, f 1;),
        16 => fixed!(annuity::annuity_pv, f 0, f 1, f 2; w),
        17 => fixed!(annuity::annuity_fv, f 0, f 1, f 2; w),
        18 => fixed!(annuity::growing_annuity_pv, f 0, f 1, f 2, f 3;),
        19 => fixed!(annuity::perpetuity, f 0, f 1; w),
        20 => fixed!(annuity::growing_perpetuity, f 0, f 1, f 2;),
        21 => fixed!(annuity::sinking_fund_payment, f 0, f 1, f 2; w),
        22 => return schedule_call::<T>(args, out),
        23 => fixed!(amortization::balance_after, f 0, i 1, f 2, i 3;),
        24 => fixed!(amortization::total_interest, f 0, i 1, f 2;),
        25 => fixed!(amortization::total_paid, f 0, i 1, f 2;),
        26 => fixed!(depreciation::straight_line, f 0, f 1, i 2;),
        27 => fixed!(depreciation::declining_balance, f 0, f 1, i 2, i 3;),
        28 => fixed!(depreciation::double_declining_balance, f 0, f 1, i 2, i 3;),
        29 => fixed!(depreciation::sum_of_years_digits, f 0, f 1, i 2, i 3;),
        30..=41 => return array_call::<T>(function, args, out),
        42..=49 => return bond_call::<T>(function, args, out),
        _ => return Err(Fault::BadCall("unknown or unavailable function")),
    }?;
    out.push(value.to_f64());
    Ok(())
}

/// Names of the whole-task functions, in the order of their numbers for `rm_finite_wasm_call_whole`.
pub const WHOLE_NAMES: [&CStr; 4] =
    names! { c"loan_summary", c"loan_compare", c"extra_payment_effect", c"savings_goal" };
const WHOLE_COUNT: &str = "a whole number from 0 to 4294967295";
const WHOLE_DATE: &str = "a whole number";
/// A count argument; a bad value is a core error that names the argument.
fn whole_count(name: &'static str, value: f64) -> Result<u32, Fault> {
    integer(value).map_err(|_| {
        Fault::Core(Error::InvalidInput {
            name,
            reason: WHOLE_COUNT,
        })
    })
}
fn whole_year(value: f64) -> Result<i32, Fault> {
    day(value)
        .ok()
        .and_then(|d| i32::try_from(d).ok())
        .ok_or(Fault::Core(Error::InvalidInput {
            name: "year",
            reason: WHOLE_DATE,
        }))
}
fn whole_terms<T: Float>(
    a: &[f64],
) -> Result<ricemath_finite_math::whole_task::LoanTerms<T>, Fault> {
    Ok(ricemath_finite_math::whole_task::LoanTerms {
        principal: T::from_f64(argument(a, 0)?),
        rate_percent_per_year: T::from_f64(argument(a, 1)?),
        payments_per_year: whole_count("payments_per_year", argument(a, 2)?)?,
        payments: whole_count("payments", argument(a, 3)?)?,
        fees: T::from_f64(argument(a, 4)?),
    })
}
/// The whole-task functions. Arguments are the scalars of the Rust function in order;
/// a date is year, month, day; `loan_compare` takes the five terms of loan a, then of loan b.
/// Results of `loan_summary`: payment, total paid, total interest, first interest, first principal,
/// then the year, month and day of the last payment. Results of `loan_compare`: both payments,
/// both total costs, the payment difference, the cost difference and `cheaper` (0 first, 1 second,
/// 2 equal). Results of `extra_payment_effect`: payment, payments before, payments after,
/// payments saved, interest before, interest after, interest saved and the last payment amount.
/// Results of `savings_goal`: deposit, total deposits, value of start, interest earned and
/// `reached_without_deposits` (0 or 1).
fn whole_call<T: Float>(
    function: u32,
    when: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    out.clear();
    match function {
        0 => whole_summary::<T>(args, out),
        1 => whole_compare::<T>(args, out),
        2 => whole_extra::<T>(args, out),
        3 => whole_goal::<T>(when, args, out),
        _ => Err(Fault::BadCall("unknown or unavailable function")),
    }
}
fn whole_summary<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let g = |i: usize| argument(args, i).map(T::from_f64);
    let s = ricemath_finite_math::whole_task::loan_summary(
        g(0)?,
        g(1)?,
        whole_count("payments_per_year", argument(args, 2)?)?,
        whole_count("payments", argument(args, 3)?)?,
        (
            whole_year(argument(args, 4)?)?,
            whole_count("month", argument(args, 5)?)?,
            whole_count("day", argument(args, 6)?)?,
        ),
    )
    .map_err(Fault::Core)?;
    let (y, m, d) = s.last_payment;
    out.extend([
        s.payment.to_f64(),
        s.total_paid.to_f64(),
        s.total_interest.to_f64(),
        s.first_interest.to_f64(),
        s.first_principal.to_f64(),
        f64::from(y),
        f64::from(m),
        f64::from(d),
    ]);
    Ok(())
}
fn whole_compare<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_finite_math::whole_task::Cheaper;
    let b = args.get(5..).unwrap_or(&[]);
    let c = ricemath_finite_math::whole_task::loan_compare(
        whole_terms::<T>(args)?,
        whole_terms::<T>(b)?,
    )
    .map_err(Fault::Core)?;
    let cheaper = match c.cheaper {
        Cheaper::First => 0.0,
        Cheaper::Second => 1.0,
        Cheaper::Equal => 2.0,
    };
    out.extend([
        c.payment_a.to_f64(),
        c.payment_b.to_f64(),
        c.total_cost_a.to_f64(),
        c.total_cost_b.to_f64(),
        c.payment_difference.to_f64(),
        c.cost_difference.to_f64(),
        cheaper,
    ]);
    Ok(())
}
fn whole_extra<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let g = |i: usize| argument(args, i).map(T::from_f64);
    let e = ricemath_finite_math::whole_task::extra_payment_effect(
        g(0)?,
        g(1)?,
        whole_count("payments_per_year", argument(args, 2)?)?,
        whole_count("payments", argument(args, 3)?)?,
        g(4)?,
    )
    .map_err(Fault::Core)?;
    out.extend([
        e.payment.to_f64(),
        f64::from(e.payments_before),
        f64::from(e.payments_after),
        f64::from(e.payments_saved),
        e.interest_before.to_f64(),
        e.interest_after.to_f64(),
        e.interest_saved.to_f64(),
        e.last_payment_amount.to_f64(),
    ]);
    Ok(())
}
fn whole_goal<T: Float>(when: i32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let g = |i: usize| argument(args, i).map(T::from_f64);
    let w = when_from_code(when).ok_or(Fault::BadCall("unknown payment timing code"))?;
    let r = ricemath_finite_math::whole_task::savings_goal(
        g(0)?,
        g(1)?,
        g(2)?,
        whole_count("deposits_per_year", argument(args, 3)?)?,
        whole_count("deposits", argument(args, 4)?)?,
        w,
    )
    .map_err(Fault::Core)?;
    out.extend([
        r.deposit.to_f64(),
        r.total_deposits.to_f64(),
        r.value_of_start.to_f64(),
        r.interest_earned.to_f64(),
        f64::from(u8::from(r.reached_without_deposits)),
    ]);
    Ok(())
}
/// Names of the dated cash flow functions, in the order of their numbers for `rm_finite_wasm_call_dated`.
pub const DATED_NAMES: [&CStr; 8] = names! {
    c"npv_dated", c"irr_dated", c"xnpv", c"xnpv_with", c"xirr", c"xirr_all", c"xnpv_u", c"xirr_u"
};
/// A day number from a float: whole, and exact in a float (at most 2^53).
fn day(value: f64) -> Result<i64, Fault> {
    if value.fract() != 0.0 || value.abs() > 9_007_199_254_740_992.0 {
        return Err(Fault::BadCall("day number must be a whole number"));
    }
    format!("{value:.0}")
        .parse()
        .map_err(|_| Fault::BadCall("day number must be a whole number"))
}
/// `count` values of `args` from `*at`; moves `*at` on.
fn take<'a>(args: &'a [f64], at: &mut usize, count: usize) -> Result<&'a [f64], Fault> {
    let end = at
        .checked_add(count)
        .ok_or(Fault::BadCall("buffer size exceeds limit"))?;
    let part = args
        .get(*at..end)
        .ok_or(Fault::BadCall("not enough arguments"))?;
    *at = end;
    Ok(part)
}
fn reals<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|&x| T::from_f64(x)).collect()
}
/// The dated functions: the arguments are the scalars, then `n`, then the lists, as in `finite-math.js`.
/// Results: one value, two (value and standard deviation) or the roots of `xirr_all`.
fn dated_call<T: Float>(
    function: u32,
    _when: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    use ricemath_finite_math::dated;
    out.clear();
    let mut at = 0;
    let head_len = match function {
        3 | 6 => 2,
        5 => 3,
        1 => 0,
        _ => 1,
    };
    let head = reals::<T>(take(args, &mut at, head_len)?);
    let n = dimension(integer(argument(args, at)?)?)?;
    at += 1;
    bounded(Some(n))?;
    let first = reals::<T>(take(args, &mut at, n)?);
    let h = |i: usize| head.get(i).copied().unwrap_or(T::ZERO);
    let mut work = vec![T::ZERO; n];
    let mut one = |r: Result<T, Error>| -> Result<(), Fault> {
        out.push(r.map_err(Fault::Core)?.to_f64());
        Ok(())
    };
    match function {
        0 => one(dated::npv_dated(
            h(0),
            &first,
            &reals::<T>(take(args, &mut at, n)?),
        )),
        1 => one(dated::irr_dated(
            &first,
            &reals::<T>(take(args, &mut at, n)?),
        )),
        2..=5 => {
            let days = take(args, &mut at, n)?
                .iter()
                .map(|&d| day(d))
                .collect::<Result<Vec<i64>, Fault>>()?;
            match function {
                2 => one(dated::xnpv(h(0), &first, &days, &mut work)),
                3 => one(dated::xnpv_with(h(0), &first, &days, h(1), &mut work)),
                4 => one(dated::xirr(&first, &days, h(0), &mut work)),
                _ => {
                    let max = dimension(integer(h(2).to_f64())?)?;
                    bounded(Some(max))?;
                    let mut roots = vec![T::ZERO; max];
                    let found = dated::xirr_all(&first, &days, h(0), h(1), &mut roots, &mut work)
                        .map_err(Fault::Core)?;
                    out.extend(roots.iter().take(found).map(|r| r.to_f64()));
                    Ok(())
                }
            }
        }
        6 | 7 => {
            let sds = reals::<T>(take(args, &mut at, n)?);
            let days = take(args, &mut at, n)?
                .iter()
                .map(|&d| day(d))
                .collect::<Result<Vec<i64>, Fault>>()?;
            let r = if function == 6 {
                let mut grad = vec![T::ZERO; n + 1];
                dated::xnpv_u(h(0), h(1), &first, &sds, &days, &mut work, &mut grad)
            } else {
                let mut grad = vec![T::ZERO; n];
                dated::xirr_u(&first, &sds, &days, h(0), &mut work, &mut grad)
            }
            .map_err(Fault::Core)?;
            out.extend([r.value.to_f64(), r.std_dev.to_f64()]);
            Ok(())
        }
        _ => Err(Fault::BadCall("unknown or unavailable function")),
    }
}
/// Stores a measured result: value, `std_dev`, the index of the input named by a near-limit
/// warning (-1 for none), then the gradient.
fn store_measured<T: Float, const N: usize>(
    names: &[&str; N],
    done: Result<Propagated<T, N>, UncertainError>,
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let done = done.map_err(|e| {
        Fault::Core(match e {
            UncertainError::Plain(p) => p,
            UncertainError::BadStdDev { input } => Error::InvalidInput {
                name: input,
                reason: "std_dev is negative, infinite or NaN",
            },
            UncertainError::BadCorrelation { reason } => Error::InvalidInput {
                name: "corr",
                reason,
            },
            UncertainError::Unavailable(_) => Error::NoValue {
                reason: "the output is unavailable: no finite standard deviation",
            },
            _ => Error::NoValue {
                reason: "unknown uncertainty error",
            },
        })
    })?;
    out.push(done.output.value.to_f64());
    out.push(done.output.std_dev.to_f64());
    let hit = done
        .output
        .warning
        .and_then(|w| names.iter().position(|n| *n == w.input))
        .and_then(|i| i32::try_from(i).ok());
    out.push(hit.map_or(-1.0, f64::from));
    out.extend(done.gradient.iter().map(|g| g.to_f64()));
    Ok(())
}
// `[reals]` lists the measured inputs of the plain call by position, `[extras]` the exact
// selectors in call order. The standard deviations follow the plain arguments.
macro_rules! measured {
    ($T:ident, $args:ident, $out:ident, $when:ident, $module:ident::$name:ident,
     [$($r:literal: $n:literal),+], [$($k:ident $i:literal),*]; $($w:ident)?) => {{
        let _ = $when;
        let extras: &[&str] = &[$(stringify!($i)),*];
        let reals = [$($r),+].len();
        let plain = reals + extras.len();
        if $args.len() != plain + reals {
            return Err(Fault::BadCall("wrong argument count"));
        }
        $(let $w = when_from_code($when).ok_or(Fault::BadCall("when must be 0 or 1"))?;)?
        let mut values = [$T::ZERO; [$($r),+].len()];
        let mut sds = values;
        for (j, pos) in [$($r),+].into_iter().enumerate() {
            if let (Some(v), Some(s)) = (values.get_mut(j), sds.get_mut(j)) {
                *v = $T::from_f64(argument($args, pos)?);
                *s = $T::from_f64(argument($args, plain + j)?);
            }
        }
        store_measured(
            &[$($n),+],
            ricemath_finite_math::$module::$name(values, sds, None, $(measured_input!($T, $args, $k $i),)* $($w)?),
            $out,
        )
    }};
}
macro_rules! measured_input {
    ($ty:ident, $args:ident, i $i:literal) => {
        integer(argument($args, $i)?)?
    };
}
fn measured_call<T: Float>(
    function: u32,
    when: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    out.clear();
    match function {
        0 => {
            measured!(T, args, out, when, tvm::fv_propagate, [0: "rate", 1: "nper", 2: "pmt", 3: "pv"], []; w)
        }
        1 => {
            measured!(T, args, out, when, tvm::pv_propagate, [0: "rate", 1: "nper", 2: "pmt", 3: "fv"], []; w)
        }
        2 => {
            measured!(T, args, out, when, tvm::pmt_propagate, [0: "rate", 1: "nper", 2: "pv", 3: "fv"], []; w)
        }
        3 => {
            measured!(T, args, out, when, periods_rate::nper_propagate, [0: "rate", 1: "pmt", 2: "pv", 3: "fv"], []; w)
        }
        4 => {
            measured!(T, args, out, when, periods_rate::rate_propagate, [0: "nper", 1: "pmt", 2: "pv", 3: "fv"], []; w)
        }
        5 => {
            measured!(T, args, out, when, payment_parts::ipmt_propagate, [0: "rate", 2: "nper", 3: "pv", 4: "fv"], [i 1]; w)
        }
        6 => {
            measured!(T, args, out, when, payment_parts::ppmt_propagate, [0: "rate", 2: "nper", 3: "pv", 4: "fv"], [i 1]; w)
        }
        10..=15 => measured_interest::<T>(function, args, out),
        16..=21 => measured_annuity::<T>(function, when, args, out),
        23..=29 => measured_depreciation::<T>(function, args, out),
        _ => Err(Fault::BadCall("unknown or unavailable function")),
    }
}
fn measured_interest<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let when = 0;
    match function {
        10 => {
            measured!(T, args, out, when, interest::simple_interest_propagate, [0: "principal", 1: "rate", 2: "time"], []; )
        }
        11 => {
            measured!(T, args, out, when, interest::compound_amount_propagate, [0: "principal", 1: "annual_rate", 3: "years"], [i 2]; )
        }
        12 => {
            measured!(T, args, out, when, interest::continuous_amount_propagate, [0: "principal", 1: "annual_rate", 2: "years"], []; )
        }
        13 => {
            measured!(T, args, out, when, interest::effective_rate_propagate, [0: "nominal_rate"], [i 1]; )
        }
        14 => {
            measured!(T, args, out, when, interest::nominal_rate_propagate, [0: "effective_rate"], [i 1]; )
        }
        _ => {
            measured!(T, args, out, when, interest::time_to_multiple_propagate, [0: "rate", 1: "multiple"], []; )
        }
    }
}
fn measured_annuity<T: Float>(
    function: u32,
    when: i32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    match function {
        16 => {
            measured!(T, args, out, when, annuity::annuity_pv_propagate, [0: "rate", 1: "nper", 2: "payment"], []; w)
        }
        17 => {
            measured!(T, args, out, when, annuity::annuity_fv_propagate, [0: "rate", 1: "nper", 2: "payment"], []; w)
        }
        18 => {
            measured!(T, args, out, when, annuity::growing_annuity_pv_propagate, [0: "rate", 1: "growth", 2: "nper", 3: "payment"], []; )
        }
        19 => {
            measured!(T, args, out, when, annuity::perpetuity_propagate, [0: "rate", 1: "payment"], []; w)
        }
        20 => {
            measured!(T, args, out, when, annuity::growing_perpetuity_propagate, [0: "rate", 1: "growth", 2: "payment"], []; )
        }
        _ => {
            measured!(T, args, out, when, annuity::sinking_fund_payment_propagate, [0: "rate", 1: "nper", 2: "future_value"], []; w)
        }
    }
}
fn measured_depreciation<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let when = 0;
    match function {
        23 => {
            measured!(T, args, out, when, amortization::balance_after_propagate, [0: "rate", 2: "principal"], [i 1, i 3]; )
        }
        24 => {
            measured!(T, args, out, when, amortization::total_interest_propagate, [0: "rate", 2: "principal"], [i 1]; )
        }
        25 => {
            measured!(T, args, out, when, amortization::total_paid_propagate, [0: "rate", 2: "principal"], [i 1]; )
        }
        26 => {
            measured!(T, args, out, when, depreciation::straight_line_propagate, [0: "cost", 1: "salvage"], [i 2]; )
        }
        27 => {
            measured!(T, args, out, when, depreciation::declining_balance_propagate, [0: "cost", 1: "salvage"], [i 2, i 3]; )
        }
        28 => {
            measured!(T, args, out, when, depreciation::double_declining_balance_propagate, [0: "cost", 1: "salvage"], [i 2, i 3]; )
        }
        _ => {
            measured!(T, args, out, when, depreciation::sum_of_years_digits_propagate, [0: "cost", 1: "salvage"], [i 2, i 3]; )
        }
    }
}
/// Error details: start with all fields zero, then set `status`.
/// `InvalidInput` fills name and reason; `LengthMismatch` fills name, expected and found;
/// `NoValue` and `NoSolution` fill reason. Text is truncated to 27 name bytes or 79
/// reason bytes and terminated by zero. Layout: size 128, offsets 0, 8, 16, 20, 48.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFiniteError {
    /// Expected length, or zero.
    pub expected: u64,
    /// Actual length, or zero.
    pub found: u64,
    /// Status code.
    pub status: i32,
    /// Nul-terminated argument name.
    pub name: [c_char; 28],
    /// Nul-terminated reason.
    pub reason: [c_char; 80],
}
const EMPTY: RmFiniteError = RmFiniteError {
    expected: 0,
    found: 0,
    status: 0,
    name: [0; 28],
    reason: [0; 80],
};
fn text<const N: usize>(out: &mut [c_char; N], value: &str) {
    for (dst, src) in out.iter_mut().take(N - 1).zip(value.bytes()) {
        *dst = c_char::from_ne_bytes([src]);
    }
}
/// Translate a core error using the fill rule of [`RmFiniteError`].
#[must_use]
pub fn error_record(e: &Error) -> RmFiniteError {
    let mut record = RmFiniteError {
        status: error_status(e),
        ..EMPTY
    };
    match e {
        Error::InvalidInput { name, reason } => {
            text(&mut record.name, name);
            text(&mut record.reason, reason);
        }
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => {
            text(&mut record.name, name);
            record.expected = *expected as u64;
            record.found = *found as u64;
        }
        Error::NoValue { reason } | Error::NoSolution { reason } => {
            text(&mut record.reason, reason);
        }
        _ => {}
    }
    record
}
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    error: RmFiniteError,
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), error: EMPTY }) };
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(count as usize, 0.0);
        s.args.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32, when: i32) -> i32 {
    run_with(function, when, call::<T>)
}
/// A call that fills the result vector from the argument list.
type CallFn = fn(u32, i32, &[f64], &mut Vec<f64>) -> Result<(), Fault>;
fn run_with(function: u32, when: i32, f: CallFn) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State { args, out, error } = &mut *s;
        *error = match f(function, when, args, out) {
            Ok(()) => EMPTY,
            Err(Fault::Core(e)) => {
                debug_assert_eq!(error_status(&e), error_record(&e).status);
                error_record(&e)
            }
            Err(Fault::BadCall(reason)) => {
                let mut record = RmFiniteError {
                    status: RM_FINITE_WASM_BAD_CALL,
                    ..EMPTY
                };
                for (dst, src) in record.reason.iter_mut().take(79).zip(reason.bytes()) {
                    *dst = c_char::from_ne_bytes([src]);
                }
                record
            }
        };
        error.status
    })
}
/// Exact simplex solve over the argument buffer: `sense` (0 maximize, 1 minimize), `n`, `m`, then
/// `c` (n), `a` (m*n, row-major), `relations` (m codes: 0 `<=`, 1 `>=`, 2 `=`), `b` (m).
/// Each float is converted to its exact fraction, so the optimum is exact; results come back as
/// `f64`: status (0 optimal, 1 infeasible, 2 unbounded), objective, pivots, alternative optima (0 or 1),
/// then `x` (n), slack (m), dual (m), reduced cost (n).
///
/// # Errors
/// [`Fault::BadCall`] for a malformed buffer; [`Fault::Core`] for a size or overflow error of the core.
pub fn lp_call(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() < 3 {
        return Err(Fault::BadCall("not enough arguments"));
    }
    let sense = match integer(argument(args, 0)?)? {
        0 => Sense::Maximize,
        1 => Sense::Minimize,
        _ => return Err(Fault::BadCall("sense must be 0 or 1")),
    };
    let n = integer(argument(args, 1)?)? as usize;
    let m = integer(argument(args, 2)?)? as usize;
    if n > 64 || m > 64 {
        return Err(Fault::BadCall("n and m are at most 64"));
    }
    let need = 3 + n + n * m + 2 * m;
    if args.len() != need {
        return Err(Fault::BadCall("argument count does not fit n and m"));
    }
    let rest = args
        .get(3..)
        .ok_or(Fault::BadCall("not enough arguments"))?;
    let (c, rest) = rest.split_at(n);
    let (a, rest) = rest.split_at(n * m);
    let (codes, b) = rest.split_at(m);
    let mut relations = Vec::with_capacity(m);
    for &code in codes {
        relations.push(match integer(code)? {
            0 => Relation::Le,
            1 => Relation::Ge,
            2 => Relation::Eq,
            _ => return Err(Fault::BadCall("relation must be 0, 1 or 2")),
        });
    }
    let r = lp_solve_f64(sense, c, a, &relations, b).map_err(Fault::Core)?;
    out.push(match r.status {
        LpStatus::Optimal => 0.0,
        LpStatus::Infeasible => 1.0,
        LpStatus::Unbounded => 2.0,
    });
    out.push(r.objective);
    out.push(f64::from(u32::try_from(r.pivots).unwrap_or(u32::MAX)));
    out.push(f64::from(u8::from(r.alternative_optima)));
    for v in [&r.x, &r.slack, &r.dual, &r.reduced_cost] {
        out.extend_from_slice(v);
    }
    Ok(())
}
fn lp_call_fn(_function: u32, _when: i32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    lp_call(args, out)
}
/// A whole number held in an `f64` (at most 2^53 in size) as an `i64`.
fn whole_part(value: f64) -> Result<i64, Fault> {
    if !value.is_finite() || value.fract() != 0.0 || value.abs() > 9_007_199_254_740_992.0 {
        return Err(Fault::BadCall(
            "a fraction part must be a whole number of at most 2^53",
        ));
    }
    // Read the integer from the bits: no cast is needed.
    let bits = value.to_bits();
    let exp = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    if exp == 0 {
        return Ok(0);
    }
    let mant = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    let shift = exp - 1075;
    let abs = if shift >= 0 {
        mant << shift.unsigned_abs()
    } else {
        mant >> shift.unsigned_abs()
    };
    let abs = i64::try_from(abs).unwrap_or(i64::MAX);
    Ok(if value < 0.0 { -abs } else { abs })
}
type ExactProblem = (
    Sense,
    Vec<Fraction>,
    Vec<Fraction>,
    Vec<Relation>,
    Vec<Fraction>,
);
fn fractions(num: &[f64], den: &[f64]) -> Result<Vec<Fraction>, Fault> {
    num.iter()
        .zip(den)
        .map(|(&p, &q)| {
            Fraction::new(i128::from(whole_part(p)?), i128::from(whole_part(q)?))
                .ok_or(Error::InvalidInput {
                    name: "den",
                    reason: "must not be 0",
                })
                .map_err(Fault::Core)
        })
        .collect()
}
/// Read the exact problem: sense, n, m, c numerators, c denominators, a numerators, a denominators,
/// relation codes, b numerators, b denominators.
fn exact_problem(args: &[f64]) -> Result<(ExactProblem, usize, usize), Fault> {
    if args.len() < 3 {
        return Err(Fault::BadCall("not enough arguments"));
    }
    let sense = match integer(argument(args, 0)?)? {
        0 => Sense::Maximize,
        1 => Sense::Minimize,
        _ => return Err(Fault::BadCall("sense must be 0 or 1")),
    };
    let n = integer(argument(args, 1)?)? as usize;
    let m = integer(argument(args, 2)?)? as usize;
    if n > 64 || m > 64 {
        return Err(Fault::BadCall("n and m are at most 64"));
    }
    if args.len() != 3 + 2 * n + 2 * n * m + 3 * m {
        return Err(Fault::BadCall("argument count does not fit n and m"));
    }
    let rest = args
        .get(3..)
        .ok_or(Fault::BadCall("not enough arguments"))?;
    let (cn, rest) = rest.split_at(n);
    let (cd, rest) = rest.split_at(n);
    let (an, rest) = rest.split_at(n * m);
    let (ad, rest) = rest.split_at(n * m);
    let (codes, rest) = rest.split_at(m);
    let (bn, bd) = rest.split_at(m);
    let mut relations = Vec::with_capacity(m);
    for &code in codes {
        relations.push(match integer(code)? {
            0 => Relation::Le,
            1 => Relation::Ge,
            2 => Relation::Eq,
            _ => return Err(Fault::BadCall("relation must be 0, 1 or 2")),
        });
    }
    Ok((
        (
            sense,
            fractions(cn, cd)?,
            fractions(an, ad)?,
            relations,
            fractions(bn, bd)?,
        ),
        n,
        m,
    ))
}
fn push_frac(out: &mut Vec<f64>, f: &Fraction) -> Result<(), Fault> {
    let narrow = |v: i128| {
        let w = i64::try_from(v).map_err(|_| {
            Fault::Core(Error::NoValue {
                reason: "fraction part above 2^53",
            })
        })?;
        if w.unsigned_abs() > 1 << 53 {
            return Err(Fault::Core(Error::NoValue {
                reason: "fraction part above 2^53",
            }));
        }
        // Exact: the size is at most 2^53, so two 32-bit halves hold it.
        let abs = w.unsigned_abs();
        let hi = f64::from(u32::try_from(abs >> 32).unwrap_or(u32::MAX));
        let lo = f64::from(u32::try_from(abs & 0xFFFF_FFFF).unwrap_or(u32::MAX));
        let mag = hi * 4_294_967_296.0 + lo;
        Ok(if w < 0 { -mag } else { mag })
    };
    out.push(narrow(f.numer())?);
    out.push(narrow(f.denom())?);
    Ok(())
}
fn status_code(s: LpStatus) -> f64 {
    match s {
        LpStatus::Optimal => 0.0,
        LpStatus::Infeasible => 1.0,
        LpStatus::Unbounded => 2.0,
    }
}
/// Exact LP with fractions: results are `[status, pivots, alternative, objective n, d, x.., slack.., dual.., reduced..]`
/// (each fraction two numbers) and only the first three when the status is not optimal.
///
/// # Errors
/// [`Fault::BadCall`] for a malformed buffer or a part above 2^53; [`Fault::Core`] for the core errors.
pub fn lp_exact_call(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let ((sense, c, a, rel, b), n, m) = exact_problem(args)?;
    let mut work = vec![Fraction::ZERO; lp_work_len(m, n)];
    let r = lp_solve(sense, &c, &a, &rel, &b, &mut work).map_err(Fault::Core)?;
    out.push(status_code(r.status));
    out.push(f64::from(u32::try_from(r.pivots).unwrap_or(u32::MAX)));
    out.push(f64::from(u8::from(r.alternative_optima)));
    if r.status == LpStatus::Optimal {
        push_frac(out, &r.objective)?;
        for (v, k) in [(&r.x, n), (&r.slack, m), (&r.dual, m), (&r.reduced_cost, n)] {
            for f in v.iter().take(k) {
                push_frac(out, f)?;
            }
        }
    }
    Ok(())
}
/// Exact LP with every tableau recorded: `[status, pivots, alternative, count, then per tableau
/// phase, entering, leaving (-1 for none), rows, cols, and (rows+1)*(cols+1) fractions as number pairs]`.
///
/// # Errors
/// As [`lp_exact_call`].
pub fn lp_steps_call(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let ((sense, c, a, rel, b), n, m) = exact_problem(args)?;
    let mut work = vec![Fraction::ZERO; lp_work_len(m, n)];
    let mut body: Vec<f64> = Vec::new();
    let mut count = 0.0;
    let mut failure: Option<Fault> = None;
    let r = lp_solve_steps(sense, &c, &a, &rel, &b, &mut work, |t, e, l| {
        if failure.is_some() {
            return;
        }
        let idx =
            |v: Option<usize>| v.map_or(-1.0, |k| f64::from(u32::try_from(k).unwrap_or(u32::MAX)));
        count += 1.0;
        body.push(f64::from(t.phase()));
        body.push(idx(e));
        body.push(idx(l));
        body.push(idx(Some(t.rows())));
        body.push(idx(Some(t.cols())));
        for i in 0..=t.rows() {
            for j in 0..=t.cols() {
                if let Err(f) = push_frac(&mut body, &t.get(i, j)) {
                    failure = Some(f);
                    return;
                }
            }
        }
    })
    .map_err(Fault::Core)?;
    if let Some(f) = failure {
        return Err(f);
    }
    out.push(status_code(r.status));
    out.push(f64::from(u32::try_from(r.pivots).unwrap_or(u32::MAX)));
    out.push(f64::from(u8::from(r.alternative_optima)));
    out.push(count);
    out.extend_from_slice(&body);
    Ok(())
}
fn lp_exact_fn(_function: u32, _when: i32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    lp_exact_call(args, out)
}
fn lp_steps_fn(_function: u32, _when: i32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    lp_steps_call(args, out)
}
macro_rules! export {
    ($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $doc:literal, $body:expr) => {
        #[doc = $doc]
        // SAFETY: this uniquely named ABI export uses only scalar parameters and returns addresses without dereferencing them.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    };
}
// The ABI is wasm32. Native tests retain the same low address bits as the ABI casts.
fn abi_word(value: usize) -> u32 {
    let [a, b, c, d, ..] = value.to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}
export! { rm_finite_wasm_args(count: u32) -> u32, "Zero the argument buffer; its address lasts until the next argument allocation.", abi_word(args_ptr(count) as usize) }
export! { rm_finite_wasm_call(function: u32, when: i32) -> i32, "Run an f64 call and update results and error record.", run::<f64>(function, when) }
export! { rm_finite_wasm_call_f32(function: u32, when: i32) -> i32, "Run an f32 call and widen its results to f64.", run::<f32>(function, when) }
export! { rm_finite_wasm_call_u(function: u32, when: i32) -> i32, "Run an f64 call with measured inputs: arguments, then one standard deviation per real input.", run_with(function, when, measured_call::<f64>) }
export! { rm_finite_wasm_call_f32_u(function: u32, when: i32) -> i32, "Run an f32 call with measured inputs.", run_with(function, when, measured_call::<f32>) }
export! { rm_finite_wasm_lp_solve() -> i32, "Run the exact simplex solve over the argument buffer (see `lp_call`).", run_with(0, 0, lp_call_fn) }
export! { rm_finite_wasm_lp_solve_exact() -> i32, "Run the exact simplex solve with fraction input and output (see `lp_exact_call`).", run_with(0, 0, lp_exact_fn) }
export! { rm_finite_wasm_lp_solve_steps() -> i32, "Run the exact simplex solve and record each tableau (see `lp_steps_call`).", run_with(0, 0, lp_steps_fn) }
export! { rm_finite_wasm_call_dated(function: u32, when: i32) -> i32, "Run an f64 dated cash flow call (see `DATED_NAMES`).", run_with(function, when, dated_call::<f64>) }
export! { rm_finite_wasm_call_whole(function: u32, when: i32) -> i32, "Run an f64 whole-task call (see `WHOLE_NAMES`).", run_with(function, when, whole_call::<f64>) }
export! { rm_finite_wasm_call_whole_f32(function: u32, when: i32) -> i32, "Run an f32 whole-task call.", run_with(function, when, whole_call::<f32>) }
export! { rm_finite_wasm_call_dated_f32(function: u32, when: i32) -> i32, "Run an f32 dated cash flow call.", run_with(function, when, dated_call::<f32>) }
export! { rm_finite_wasm_result_ptr() -> u32, "Result address, valid until the next call.", STATE.with(|s| abi_word(s.borrow().out.as_ptr() as usize)) }
export! { rm_finite_wasm_result_len() -> u32, "Number of f64 results of the last call.", STATE.with(|s| abi_word(s.borrow().out.len())) }
export! { rm_finite_wasm_error_ptr() -> u32, "Address of the last call's 128-byte error record.", STATE.with(|s| abi_word(&raw const s.borrow().error as usize)) }
export! { rm_finite_wasm_function_count() -> u32, "Number of assigned function numbers, including reserved functions.", abi_word(FUNCTION_NAMES.len()) }
export! { rm_finite_wasm_function_name(function: u32) -> u32, "Static nul-terminated function name, or zero for an unknown number.", FUNCTION_NAMES .get(function as usize) .map_or(0, |s| abi_word(s.as_ptr() as usize)) }
export! { rm_finite_wasm_status_name(status: i32) -> u32, "Static nul-terminated status name.", abi_word(if status == RM_FINITE_WASM_BAD_CALL { c"bad_call".as_ptr() } else { rm_finite_status_name(status) } as usize) }
export! { rm_finite_wasm_version() -> u32, "Static nul-terminated core version.", abi_word(rm_finite_version() as usize) }
#[cfg(test)]
mod tests {
    #[test]
    fn error_record_layout() {
        use super::RmFiniteError;
        use core::mem::{offset_of, size_of};

        assert_eq!(size_of::<RmFiniteError>(), 128);
        assert_eq!(offset_of!(RmFiniteError, expected), 0);
        assert_eq!(offset_of!(RmFiniteError, found), 8);
        assert_eq!(offset_of!(RmFiniteError, status), 16);
        assert_eq!(offset_of!(RmFiniteError, name), 20);
        assert_eq!(offset_of!(RmFiniteError, reason), 48);
    }

    use super::*;
    #[test]
    fn errors_and_reset() {
        args_ptr(4);
        STATE.with(|s| s.borrow_mut().args.copy_from_slice(&[-1.0, 1.0, 0.0, 1.0]));
        assert_eq!(run::<f64>(0, 0), 1);
        STATE.with(|s| {
            let s = s.borrow();
            assert_eq!(&s.error.name[..5], &[114, 97, 116, 101, 0]);
            assert_eq!(s.out.as_slice(), &[]);
        });
        assert_eq!(run::<f64>(42, 0), 100);
        args_ptr(3);
        assert_eq!(run::<f64>(0, 0), 100);
        args_ptr(4);
        assert_eq!(run::<f64>(0, 2), 100);
        assert_eq!(run::<f64>(0, 0), 0);
        STATE.with(|s| assert_eq!(s.borrow().error, EMPTY));
    }
    fn assert_scalar_bits<T: Float>(id: u32, code: i32, args: &[f64], expected: f64) {
        let mut out = vec![123.0, 456.0];
        call::<T>(id, code, args, &mut out).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].to_bits(), expected.to_bits(), "function {id}");
        for bad in [&args[..args.len() - 1], &[args, &[0.0]].concat()] {
            assert!(matches!(
                call::<T>(id, code, bad, &mut out),
                Err(Fault::BadCall(_))
            ));
            assert_eq!(out.as_slice(), &[]);
        }
    }
    fn scalar_bits<T: Float>() {
        macro_rules! arg {
            (f $v:expr) => {
                T::from_f64($v)
            };
            (i $v:expr) => {
                integer($v).unwrap()
            };
        }
        for (code, w) in [
            (0, ricemath_finite_math::When::End),
            (1, ricemath_finite_math::When::Begin),
        ] {
            macro_rules! bits {
                ($id:literal, $m:ident::$f:ident, $($k:ident $v:expr),*; $($wh:ident)?) => {{
                    let a = [$($v),*];
                    let expected = ricemath_finite_math::$m::$f($(arg!($k $v),)* $($wh)?).unwrap().to_f64();
                    assert_scalar_bits::<T>($id, code, &a, expected);
                }};
            }
            bits!(0, tvm::fv, f 0.0041, f 120.0, f -100.0, f -200.0; w);
            bits!(1, tvm::pv, f 0.0041, f 120.0, f -100.0, f -200.0; w);
            bits!(2, tvm::pmt, f 0.0041, f 120.0, f 8000.0, f 200.0; w);
            bits!(3, periods_rate::nper, f 0.0051, f -150.0, f 8000.0, f 200.0; w);
            bits!(4, periods_rate::rate, f 120.0, f -100.0, f 8000.0, f 200.0; w);
            bits!(5, payment_parts::ipmt, f 0.0051, i 2.0, f 120.0, f 8000.0, f 200.0; w);
            bits!(6, payment_parts::ppmt, f 0.0051, i 2.0, f 120.0, f 8000.0, f 200.0; w);
            bits!(10, interest::simple_interest, f 1234.5, f 0.051, f 2.3;);
            bits!(11, interest::compound_amount, f 1234.5, f 0.051, i 12.0, f 2.3;);
            bits!(12, interest::continuous_amount, f 1234.5, f 0.051, f 2.3;);
            bits!(13, interest::effective_rate, f 0.051, i 12.0;);
            bits!(14, interest::nominal_rate, f 0.051, i 12.0;);
            bits!(15, interest::time_to_multiple, f 0.051, f 2.3;);
            bits!(16, annuity::annuity_pv, f 0.051, f 12.0, f 123.4; w);
            bits!(17, annuity::annuity_fv, f 0.051, f 12.0, f 123.4; w);
            bits!(18, annuity::growing_annuity_pv, f 0.051, f 0.021, f 12.0, f 123.4;);
            bits!(19, annuity::perpetuity, f 0.051, f 123.4; w);
            bits!(20, annuity::growing_perpetuity, f 0.051, f 0.021, f 123.4;);
            bits!(21, annuity::sinking_fund_payment, f 0.051, f 12.0, f 123.4; w);
            bits!(23, amortization::balance_after, f 0.0051, i 12.0, f 1234.5, i 3.0;);
            bits!(24, amortization::total_interest, f 0.0051, i 12.0, f 1234.5;);
            bits!(25, amortization::total_paid, f 0.0051, i 12.0, f 1234.5;);
            bits!(26, depreciation::straight_line, f 1234.5, f 123.4, i 12.0;);
            bits!(27, depreciation::declining_balance, f 1234.5, f 123.4, i 12.0, i 3.0;);
            bits!(28, depreciation::double_declining_balance, f 1234.5, f 123.4, i 12.0, i 3.0;);
            bits!(29, depreciation::sum_of_years_digits, f 1234.5, f 123.4, i 12.0, i 3.0;);
        }
        let a = [0.051, 0.021, -100.1, 60.2, 70.3];
        let t: Vec<T> = a.iter().map(|&v| T::from_f64(v)).collect();
        let expected = [
            ricemath_finite_math::cash_flows::npv(t[0], &t[2..]),
            ricemath_finite_math::cash_flows::irr(&t[2..]),
            ricemath_finite_math::cash_flows::mirr(&t[2..], t[0], t[1]),
        ];
        for (id, (args, expected)) in [
            (&[a[0], a[2], a[3], a[4]][..], expected[0]),
            (&a[2..], expected[1]),
            (&a[..], expected[2]),
        ]
        .into_iter()
        .enumerate()
        {
            let mut out = Vec::new();
            call::<T>(7 + u32::try_from(id).unwrap(), 99, args, &mut out).unwrap();
            assert_eq!(out[0].to_bits(), expected.unwrap().to_f64().to_bits());
        }
    }
    #[test]
    fn every_scalar_matches_core_bits() {
        scalar_bits::<f64>();
        scalar_bits::<f32>();
    }
    fn integer_boundaries() {
        assert_eq!(integer(0.0).unwrap(), 0);
        assert_eq!(integer(-0.0).unwrap(), 0);
        for exponent in 0..32 {
            let power = 1_u32 << exponent;
            for value in [power - 1, power, power + 1, u32::MAX - power] {
                assert_eq!(integer(f64::from(value)).unwrap(), value);
            }
        }
    }
    #[test]
    fn decoding_and_inventory() {
        let source = include_str!("../../tests/fixtures.rs");
        let names: Vec<_> = source
            .split("const FUNCTIONS: [&str; 42] = [")
            .nth(1)
            .unwrap()
            .split("];")
            .next()
            .unwrap()
            .split('"')
            .skip(1)
            .step_by(2)
            .collect();
        assert_eq!(
            FUNCTION_NAMES.map(|s| s.to_str().unwrap())[..42].to_vec(),
            names
        );
        // Ids 42 to 49 are the bonds and day counts; the fixture list holds the first 42.
        assert_eq!(rm_finite_wasm_function_count(), 50);
        assert_eq!(rm_finite_wasm_function_name(50), 0);
        integer_boundaries();
        assert_eq!(integer(f64::from(u32::MAX)).unwrap(), u32::MAX);
        for bad in [
            -1.0,
            1.5,
            4_294_967_296.0,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ] {
            assert!(matches!(integer(bad), Err(Fault::BadCall(_))));
            assert!(matches!(
                call::<f32>(13, 0, &[0.1, bad], &mut Vec::new()),
                Err(Fault::BadCall(_))
            ));
        }
        for id in [22, u32::MAX].into_iter().chain(30..=42) {
            assert!(matches!(
                call::<f64>(id, 0, &[], &mut Vec::new()),
                Err(Fault::BadCall(_))
            ));
        }
        for (id, args) in [(7, &[][..]), (9, &[][..]), (9, &[0.1][..])] {
            assert!(matches!(
                call::<f64>(id, 0, args, &mut Vec::new()),
                Err(Fault::BadCall(_))
            ));
        }
    }
    fn assert_array_bits<T: Float>(id: u32, args: &[f64], expected: &[T]) {
        let mut out = vec![123.0];
        call::<T>(id, 99, args, &mut out).unwrap();
        assert_eq!(out.len(), expected.len());
        for (actual, expected) in out.iter().zip(expected) {
            assert_eq!(
                actual.to_bits(),
                expected.to_f64().to_bits(),
                "function {id}"
            );
        }
    }
    macro_rules! check {
        ($id:literal, $args:expr, $len:expr, $work:expr, |$a:ident, $o:ident, $w:ident| $core:expr) => {{
            let args = $args;
            let $a: Vec<T> = args.iter().map(|&v| T::from_f64(v)).collect();
            let mut $o = vec![T::ZERO; $len];
            let mut $w = vec![T::ZERO; $work];
            $core.unwrap();
            assert_array_bits::<T>($id, &args, &$o);
        }};
    }
    fn array_bits<T: Float>() {
        use ricemath_finite_math::{linsys, matrix};

        check!(
            30,
            [2., 2., 4., 3., 6., 3., 1., -2., 0.5, 7.],
            4,
            0,
            |a, o, _w| matrix::add(2, 2, &a[2..6], &a[6..], &mut o)
        );
        check!(
            31,
            [
                2., 3., 2., 1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 11., 12.
            ],
            4,
            0,
            |a, o, _w| matrix::multiply(2, 3, 2, &a[3..9], &a[9..], &mut o)
        );
        check!(32, [2., 3., 4., 3., 6., 3.], 4, 8, |a, o, w| matrix::power(
            2,
            &a[2..],
            3,
            &mut o,
            &mut w
        ));
        check!(33, [2., 4., 3., 6., 3.], 1, 4, |a, o, w| {
            linsys::determinant(2, &a[1..], &mut w).map(|v| o[0] = v)
        });
        check!(34, [2., 4., 3., 6., 3., 1., 2.], 2, 4, |a, o, w| {
            linsys::solve(2, &a[1..5], &a[5..], &mut o, &mut w)
        });
        check!(35, [2., 4., 3., 6., 3.], 4, 4, |a, o, w| linsys::inverse(
            2,
            &a[1..],
            &mut o,
            &mut w
        ));
        markov_bits::<T>();
    }
    fn markov_bits<T: Float>() {
        use ricemath_finite_math::{absorbing, markov};
        check!(36, [2., 0.0001, 0.9, 0.1, 0.5, 0.5], 1, 0, |a, o, _w| {
            markov::is_row_stochastic(2, &a[2..], a[1])
                .map(|v| o[0] = if v { T::ONE } else { T::ZERO })
        });
        check!(36, [2., 0.0001, 0.9, 0.2, 0.5, 0.5], 1, 0, |a, o, _w| {
            markov::is_row_stochastic(2, &a[2..], a[1])
                .map(|v| o[0] = if v { T::ONE } else { T::ZERO })
        });
        check!(37, [2., 3., 0.9, 0.1, 0.5, 0.5, 1., 0.], 2, 2, |a, o, w| {
            markov::distribution_after(2, &a[2..6], &a[6..], 3, &mut o, &mut w)
        });
        check!(38, [2., 0.9, 0.1, 0.5, 0.5], 2, 10, |a, o, w| {
            markov::stationary_distribution(2, &a[1..], &mut o, &mut w)
        });
        check!(
            39,
            [3., 0., 0.5, 0., 0.5, 0., 0.5, 0., 0.5, 0.],
            9,
            18,
            |a, o, w| absorbing::fundamental_matrix(3, &a[1..], &mut o, &mut w)
        );
        check!(
            40,
            [3., 0., 0.5, 0., 0.5, 0., 0.5, 0., 0.5, 0.],
            3,
            21,
            |a, o, w| absorbing::expected_steps(3, &a[1..], &mut o, &mut w)
        );
        check!(
            41,
            [
                3., 2., 0., 0.5, 0., 0.5, 0., 0.5, 0., 0.5, 0., 0.5, 0., 0., 0., 0., 0.5
            ],
            6,
            27,
            |a, o, w| absorbing::absorption_probabilities(
                3,
                2,
                &a[2..11],
                &a[11..],
                &mut o,
                &mut w
            )
        );
    }
    fn schedule_and_array_errors<T: Float>() {
        use ricemath_finite_math::{amortization, matrix};
        let mut out = Vec::new();
        let expected: Vec<_> = amortization::schedule(T::from_f64(0.01), 12, T::from_f64(2500.))
            .unwrap()
            .flat_map(|p| [p.payment, p.interest, p.principal, p.balance])
            .map(|v| v.to_f64().to_bits())
            .collect();
        for (k, range) in [(3., 8..12), (0., 0..48)] {
            call::<T>(22, 0, &[0.01, 12., 2500., k], &mut out).unwrap();
            assert_eq!(
                out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                expected[range]
            );
        }
        assert_eq!(out.len(), 48);
        assert_eq!(out[47], 0.);
        let malformed = [2., 2., 1., 2., 3., 1., -2., 0.5, 7.];
        let a: Vec<T> = malformed.iter().map(|&v| T::from_f64(v)).collect();
        let error = matrix::add(2, 2, &a[2..6], &a[6..], &mut [T::ZERO; 4]).unwrap_err();
        STATE.with(|s| s.borrow_mut().args = malformed.to_vec());
        assert_eq!(run::<T>(30, 0), 2);
        STATE.with(|s| {
            let s = s.borrow();
            assert_eq!(s.error, error_record(&error));
            assert_eq!(s.out.as_slice(), &[]);
        });
        for (id, args, status) in [
            (22, vec![0.01, 12., 2500., 13.], 100),
            (22, vec![0.01, 0., 2500., 0.], 1),
            (22, vec![0.01, 100_001., 2500., 0.], 100),
            (34, vec![2., 1., 2., 2., 4., 1., 2.], 3),
            (30, vec![0., 2.], 1),
            (30, vec![2.], 100),
            (32, vec![100_000., 2.], 100),
            (31, vec![4_294_967_295., 4_294_967_295., 2.], 100),
            (38, vec![3000.], 100),
        ] {
            STATE.with(|s| s.borrow_mut().args = args);
            assert_eq!(run::<T>(id, 0), status, "function {id}");
            STATE.with(|s| {
                let s = s.borrow();
                assert_eq!(s.out.as_slice(), &[]);
                if id == 22 && status == 1 {
                    assert_eq!(&s.error.name[..5], &[110, 112, 101, 114, 0]);
                }
            });
        }
        for id in 30..=41 {
            assert!(matches!(
                call::<T>(id, 0, &[], &mut out),
                Err(Fault::BadCall(_))
            ));
            for n in [-1., 1.5, 4_294_967_296., f64::NAN, f64::INFINITY] {
                assert!(matches!(
                    call::<T>(id, 0, &[n, 2., 2.], &mut out),
                    Err(Fault::BadCall(_))
                ));
            }
        }
    }
    #[test]
    fn every_array_matches_core_bits() {
        array_bits::<f64>();
        array_bits::<f32>();
    }
    #[test]
    fn schedules_match_core_and_errors_retain_records() {
        schedule_and_array_errors::<f64>();
        schedule_and_array_errors::<f32>();
    }
}
