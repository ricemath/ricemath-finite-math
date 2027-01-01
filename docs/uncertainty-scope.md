# Uncertainty scope for plain calls

This inventory describes the existing API. It does not add an uncertainty type or change a call.
Both `f64` and `f32` instantiations have the same mathematical domains. Each table name uses
its defining module; root re-exports refer to the same function. C functions in the header
mirror these calls in both precisions; status, version and error-detail routines are helpers.

All real inputs must be finite. Every numeric result must fit the caller's type or the call
returns an error. An error is not a numeric jump, and uncertainty must not cross a domain
boundary without an explicit policy. Integers and `When` are exact selectors, not uncertain
real inputs. `T(m)` denotes the caller-type conversion of the integer frequency.

| Function | Decision | Input limits for a numeric result | Seams and exact selectors |
|---|---|---|---|
| `bonds::bond_duration` | out of scope: the plain call; `bond_duration_u` is the Rust form with a standard deviation (not in the C header) | rate and terms as `bond_price` | exact selectors: frequency, periods |
| `bonds::bond_price` | out of scope: the plain call; `bond_price_u` is the Rust form with a standard deviation (not in the C header) | face > 0; coupon_rate >= 0; redemption >= 0; 0 < next_coupon_fraction <= 1; yield > -frequency | exact selectors: frequency, periods |
| `bonds::bond_yield` | out of scope: the plain call; `bond_yield_u` is the Rust form with a standard deviation (not in the C header) | price > 0; terms as `bond_price` | exact selectors: frequency, periods |
| `bonds::zero_coupon_price` | out of scope: the plain call; `zero_coupon_price_u` is the Rust form with a standard deviation (not in the C header) | face > 0; years >= 0; yield > -frequency | exact selector: frequency |
| `bonds::zero_coupon_yield` | out of scope: the plain call; `zero_coupon_yield_u` is the Rust form with a standard deviation (not in the C header) | price > 0; face > 0; years > 0 | exact selector: frequency |
| `daycount::day_count_factor` | out of scope: dates and the convention are exact integers and selectors, not uncertain reals | valid dates, start not after end | exact selectors: dates, convention |
| `daycount::days_between` | out of scope: exact integer arithmetic on dates | valid dates | exact selectors: dates |
| `daycount::is_leap_year` | out of scope: exact integer rule | any year | exact selector: year |
| `dated::npv_dated` | out of scope: the plain call; `npv_dated_u` is the Rust form with a standard deviation (not in the C header) | rate > -1; times >= 0 | exact selector: none |
| `dated::irr_dated` | out of scope: no uncertain version; `xirr_u` is the first-order form for day numbers | amounts of both signs; times >= 0 | exact selector: none |
| `dated::xnpv` | out of scope: the plain call; `xnpv_u` is the uncertain form with a rate and amounts | rate > -1; day numbers not before the first | exact selectors: day numbers |
| `dated::xnpv_with` | out of scope: the plain call; `xnpv_with_u` is the Rust form with a standard deviation (not in the C header) | rate > -1; year_days > 0 | exact selectors: day numbers |
| `dated::xnpv_dates` | out of scope: the plain call; `xnpv_dates_u` is the Rust form with a standard deviation (not in the C header) | rate > -1; dates not before the first | exact selectors: dates |
| `dated::xirr` | out of scope: the plain call; `xirr_u` is the uncertain form for the amounts | amounts of both signs; guess > -1 | exact selectors: day numbers |
| `dated::xirr_all` | out of scope: it returns many roots; `xirr_u` takes one root nearest to a guess | amounts of both signs; -0.999999 <= low < high <= 1e6 | exact selectors: day numbers |
| `dated::xnpv_u` | out of scope: it is itself the uncertain form (independent inputs, first order) | as `dated::xnpv`; standard deviations at least 0 | exact selectors: day numbers |
| `dated::xirr_u` | out of scope: it is itself the uncertain form (independent amounts, first order) | as `dated::xirr`; standard deviations at least 0 | exact selectors: day numbers |
| `simplex::lp_solve` | out of scope: the exact optimum is a vertex and piecewise linear in the data; a first-order rule through the dual values is left to a later task | 1 <= n, m <= 64; finite data | exact selectors: sense, relations |
| `simplex::lp_solve_steps` | out of scope: teaching tool over `lp_solve` | 1 <= n, m <= 64; finite data | exact selectors: sense, relations |
| `simplex::lp_solve_f64` | out of scope: exact solve of float data, see `lp_solve` | 1 <= n, m <= 64; finite data | exact selectors: sense, relations |
| `simplex::lp_work_len` | out of scope: integer sizes, no uncertain input | 1 <= n, m <= 64; finite data | exact selectors: sense, relations |
| `simplex::new` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::from_int` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::num` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::den` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::to_f64` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::from_f64` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::rows` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::cols` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::phase` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::get` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `simplex::basis` | out of scope: exact fraction or tableau accessor, no uncertain input | see `lp_solve` | none |
| `Float::abs` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::exp` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::exp_m1` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::from_f64` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::from_u32` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::is_finite` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::is_nan` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::ln` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::ln_1p` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::powf` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::sqrt` | out of scope: helper; representation, conversion or timing selector | — | — |
| `Float::to_f64` | out of scope: helper; representation, conversion or timing selector | — | — |
| `absorbing::absorption_probabilities` | out of scope: takes arrays | — | — |
| `absorbing::expected_steps` | out of scope: takes arrays | — | — |
| `absorbing::fundamental_matrix` | out of scope: takes arrays | — | — |
| `amortization::balance_after` | in scope | rate > -1; nper >= 1; 0 <= k <= nper; principal finite | Z, X; k = 0 returns principal, k = nper returns exactly zero; integer k is fixed |
| `amortization::schedule` | out of scope: the plain call; `schedule_u` is the Rust form with a standard deviation (not in the C header) | — | — |
| `amortization::total_interest` | in scope | rate > -1; nper >= 1; principal finite | Z, X; integer nper is fixed |
| `amortization::total_paid` | in scope | rate > -1; nper >= 1; principal finite | Z, X; integer nper is fixed |
| `annuity::annuity_fv` | in scope | rate > -1; nper >= 0; payment finite | Z, W; nper = 0 domain edge |
| `annuity::annuity_pv` | in scope | rate > -1; nper >= 0; payment finite | Z, W; nper = 0 domain edge |
| `annuity::growing_annuity_pv` | in scope | rate > -1; growth > -1; nper >= 0; payment finite | G; nper = 0 domain edge |
| `annuity::growing_perpetuity` | in scope | rate > growth > -1 for a value; payment finite | rate = growth is a pole |
| `annuity::perpetuity` | in scope | rate > 0 for a value; payment finite; -1 < rate <= 0 returns NoValue | W; rate = 0 is a pole |
| `annuity::sinking_fund_payment` | in scope | rate > -1; nper > 0; future_value finite | Z, X, U, W |
| `batch::batch_kernel` | out of scope: helper; representation, conversion or timing selector | — | — |
| `batch::simple_interest_batch` | out of scope: batch function taking arrays | — | — |
| `batch::straight_line_batch` | out of scope: batch function taking arrays | — | — |
| `cash_flows::irr` | out of scope: takes arrays | — | — |
| `cash_flows::mirr` | out of scope: uncertain: list input, use Monte Carlo of the caller | — | — |
| `cash_flows::npv` | out of scope: the plain call; `npv_u` is the Rust form with a standard deviation (not in the C header) | — | — |
| `depreciation::declining_balance` | in scope | cost > 0; 0 <= salvage <= cost; life >= 1; 1 <= period <= life | D0, DH, DU; integer life and period are fixed; `_u`: salvage = 0 has an infinite slope in salvage (life above 1), so an uncertain salvage there is unavailable |
| `depreciation::double_declining_balance` | in scope | cost > 0; 0 <= salvage <= cost; life >= 1; 1 <= period <= life | DC, DZ; life <= 2 consumes the remaining amount; integer life and period are fixed; `_u`: both seams (cap starts, cap ends) are continuous (step 0), the largest std_dev of the sides is used with the near_limit warning |
| `depreciation::straight_line` | in scope | cost > 0; 0 <= salvage <= cost; life >= 1 | no interior seam; integer life is fixed |
| `depreciation::sum_of_years_digits` | in scope | cost > 0; 0 <= salvage <= cost; life >= 1; 1 <= period <= life | no interior seam; integer life and period are fixed |
| `input::factor` | out of scope: helper; representation, conversion or timing selector | — | — |
| `interest::compound_amount` | in scope | m >= 1; years >= 0; annual_rate / T(m) > -1; principal finite | M; no interior real-input seam |
| `interest::continuous_amount` | in scope | years >= 0; principal and annual_rate finite | none inside the domain |
| `interest::effective_rate` | in scope | m >= 1; nominal_rate / T(m) > -1 | M; no interior real-input seam |
| `interest::nominal_rate` | in scope | m >= 1; effective_rate > -1 | M; no interior real-input seam |
| `interest::simple_interest` | in scope | time >= 0; principal and rate finite (rate has no lower bound) | none inside the domain |
| `interest::time_to_multiple` | in scope | rate > -1 and rate != 0; multiple > 0 | rate = 0 is a pole; multiple = 1 gives zero except at the excluded pole |
| `linsys::determinant` | out of scope: takes arrays | — | — |
| `linsys::inverse` | out of scope: takes arrays | — | — |
| `linsys::solve` | out of scope: takes arrays | — | — |
| `markov::distribution_after` | out of scope: takes arrays | — | — |
| `markov::is_row_stochastic` | out of scope: takes arrays | — | — |
| `markov::stationary_distribution` | out of scope: takes arrays | — | — |
| `matrix::add` | out of scope: takes arrays | — | — |
| `matrix::multiply` | out of scope: takes arrays | — | — |
| `matrix::power` | out of scope: takes arrays | — | — |
| `payment_parts::ipmt` | in scope | rate > -1; nper > 0; 1 <= per <= nper; amounts finite | Z, X, W; Begin and per = 1 returns zero |
| `payment_parts::ppmt` | in scope | rate > -1; nper > 0; 1 <= per <= nper; amounts finite | Z, X, E, W; Begin and per = 1 returns pmt |
| `periods_rate::nper` | in scope | rate > -1; amounts finite; at zero rate payment != 0; otherwise denominator != 0 and log argument > -1 | Z, W; denominator = 0 and log argument = -1 are singular boundaries |
| `periods_rate::rate` | in scope | nper > 0; amounts finite; a root must be found on the search grid | R, W; zero residual at r = 0; root collision and loss of bracket |
| `tvm::fv` | in scope | rate > -1; nper >= 0; amounts finite | Z, W; nper = 0 is the one-sided domain edge |
| `tvm::pmt` | in scope | rate > -1; nper > 0; amounts finite | Z, X, U, W |
| `tvm::pv` | in scope | rate > -1; nper >= 0; amounts finite | Z, X, W; nper = 0 is the one-sided domain edge |
| `annuity_u::annuity_pv_u` | in scope | as the plain call | see the plain function |
| `annuity_u::annuity_pv_propagate` | in scope | as the plain call | see the plain function |
| `annuity_u::annuity_fv_u` | in scope | as the plain call | see the plain function |
| `annuity_u::annuity_fv_propagate` | in scope | as the plain call | see the plain function |
| `annuity_u::growing_annuity_pv_u` | in scope | as the plain call | see the plain function |
| `annuity_u::growing_annuity_pv_propagate` | in scope | as the plain call | see the plain function |
| `annuity_u::perpetuity_u` | in scope | as the plain call | see the plain function |
| `annuity_u::perpetuity_propagate` | in scope | as the plain call | see the plain function |
| `annuity_u::growing_perpetuity_u` | in scope | as the plain call | see the plain function |
| `annuity_u::growing_perpetuity_propagate` | in scope | as the plain call | see the plain function |
| `annuity_u::sinking_fund_payment_u` | in scope | as the plain call | see the plain function |
| `annuity_u::sinking_fund_payment_propagate` | in scope | as the plain call | see the plain function |
| `amortization_u::balance_after_u` | in scope | as the plain call | see the plain function |
| `amortization_u::balance_after_propagate` | in scope | as the plain call | see the plain function |
| `amortization_u::total_interest_u` | in scope | as the plain call | see the plain function |
| `amortization_u::total_interest_propagate` | in scope | as the plain call | see the plain function |
| `whole_task::extra_payment_effect` | out of scope: the plain call; `extra_payment_effect_u` is the Rust form with a standard deviation (not in the C header) | as the plain call | exact selectors: payments_per_year, payments |
| `whole_task::loan_compare` | out of scope: the plain call; `loan_compare_u` is the Rust form with a standard deviation (not in the C header) | as the plain call | exact selectors: payments_per_year, payments |
| `whole_task::loan_summary` | out of scope: the plain call; `loan_summary_u` is the Rust form with a standard deviation (not in the C header) | as the plain call | exact selectors: payments_per_year, payments, first_payment |
| `whole_task::savings_goal` | out of scope: the plain call; `savings_goal_u` is the Rust form with a standard deviation (not in the C header) | as the plain call | exact selectors: deposits_per_year, deposits, when |
| `amortization_u::total_paid_u` | in scope | as the plain call | see the plain function |
| `amortization_u::total_paid_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::simple_interest_u` | in scope | as the plain call | see the plain function |
| `finance_u::simple_interest_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::compound_amount_u` | in scope | as the plain call | see the plain function |
| `finance_u::compound_amount_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::continuous_amount_u` | in scope | as the plain call | see the plain function |
| `finance_u::continuous_amount_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::effective_rate_u` | in scope | as the plain call | see the plain function |
| `finance_u::effective_rate_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::nominal_rate_u` | in scope | as the plain call | see the plain function |
| `finance_u::nominal_rate_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::time_to_multiple_u` | in scope | as the plain call | see the plain function |
| `finance_u::time_to_multiple_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::nper_u` | in scope | as the plain call | see the plain function |
| `finance_u::nper_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::rate_u` | in scope | as the plain call | see the plain function |
| `finance_u::rate_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::fv_u` | in scope | as the plain call | see the plain function |
| `finance_u::fv_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::pv_u` | in scope | as the plain call | see the plain function |
| `finance_u::pv_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::pmt_u` | in scope | as the plain call | see the plain function |
| `finance_u::pmt_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::ipmt_u` | in scope | as the plain call | see the plain function |
| `finance_u::ipmt_propagate` | in scope | as the plain call | see the plain function |
| `finance_u::ppmt_u` | in scope | as the plain call | see the plain function |
| `finance_u::ppmt_propagate` | in scope | as the plain call | see the plain function |
| `depreciation_u::straight_line_u` | in scope | as the plain call | see the plain function |
| `depreciation_u::straight_line_propagate` | in scope | as the plain call | see the plain function |
| `depreciation_u::declining_balance_u` | in scope | as the plain call | see the plain function |
| `depreciation_u::declining_balance_propagate` | in scope | as the plain call | see the plain function |
| `depreciation_u::double_declining_balance_u` | in scope | as the plain call | see the plain function |
| `depreciation_u::double_declining_balance_propagate` | in scope | as the plain call | see the plain function |
| `depreciation_u::sum_of_years_digits_u` | in scope | as the plain call | see the plain function |
| `depreciation_u::sum_of_years_digits_propagate` | in scope | as the plain call | see the plain function |
| `uncertain::new` | out of scope: support type of the uncertain calls, not a calculation | n/a | n/a |
| `uncertain::exact` | out of scope: support type of the uncertain calls, not a calculation | n/a | n/a |
| `uncertain::value` | out of scope: support type of the uncertain calls, not a calculation | n/a | n/a |
| `uncertain::std_dev` | out of scope: support type of the uncertain calls, not a calculation | n/a | n/a |
| `rest_u::bond_duration_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::bond_price_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::bond_yield_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::zero_coupon_price_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::zero_coupon_yield_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::npv_dated_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::xnpv_with_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::xnpv_dates_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::schedule_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::npv_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::loan_compare_u` | in scope | as the plain call; standard deviations at least 0 | exact counts; nominal classification only |
| `rest_u::loan_summary_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::extra_payment_effect_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |
| `rest_u::savings_goal_u` | in scope | as the plain call; standard deviations at least 0 | see the plain function |

## Reading the seams

Sources: `src/tvm.rs`, `src/periods_rate.rs`, `src/payment_parts.rs`, `src/interest.rs`,
`src/annuity.rs`, `src/amortization.rs`, `src/depreciation.rs`, `src/input.rs`,
`src/float.rs` and `src/solver.rs` (read: direct; locators: named functions above).
No source tables or empirical regime boundaries occur in the scalar formulas.

The step is right limit minus left limit. For illustration, take an output standard deviation
of 1 amount unit, 0.01 period for `nper`, or 0.0001 for a rate. The respective 1% thresholds
are 0.01, 0.0001 and 0.000001. These are stated examples, not promises about a caller's data.
A finite step whose magnitude is at most that threshold is called a **corner** by the pilot
rule, even if both slopes agree. A larger step is a **jump**. At a real clamp the slopes can
differ with a zero step. The actual caller must repeat the comparison for its own std_dev.

* Z: rate equals zero. Closed-form limits agree. `ipmt` returns zero; `ppmt` returns `pmt`.
* X: exponent changes sign (`nper * log1p(rate) = 0`), or positive/negative rate branches in
  payment parts and amortization. They are equivalent real formulas: zero step and equal
  slopes. With zero periods in `pv`, varying rate leaves `-fv` unchanged: both slopes zero.
* U: a nonzero rate's exponent rounds to zero in `pmt` or `sinking_fund_payment`. This is a
  type-dependent underflow boundary, not another real formula. Its real continuation is Z.
* E: `(1 + rate) - 1 == rate` in negative-rate `ppmt`. Integer exponentiation replaces exp/log;
  both compute the same real power, with zero real step and matching derivatives.
* G: `growth = rate`. The limit is `payment * nper / (1 + rate)`.
* DH: `salvage = cost / 2` changes the logarithm expression, with equal values and derivatives.
* DU: `salvage / cost` underflows to zero; `ln(salvage) - ln(cost)` replaces `ln(ratio)`.
  The real expressions agree. D0: salvage equals zero, a one-sided domain endpoint.
* DC: at each depreciation period j, with pre-period book B and q = 2 / life, the clamp
  changes at `salvage = B * (1 - q)`. Holding earlier unclamped periods fixed, this is
  `cost * (1 - q)^j`. Each j from 1 through the requested period is a seam.
  DZ: later periods return zero once `book <= salvage`, including after a prior clamp.
* W: changing End to Begin is a discrete choice. It can change the value substantially.
  It has no derivative with respect to a timing enum. The derivative columns below vary
  rate on each fixed choice. For `ipmt` and `ppmt`, per = 1 has its own Begin branch.
* M: changing integer frequency changes the formula. No real derivative in m is claimed.
  Likewise changing loan counts, k, life or period is a discrete choice; these remain fixed
  during uncertainty propagation, and are not treated as small perturbations.
* R: the root finder tries zero, then `u = +/-0.001 * 1.25^j`, clipped to +14 and -40,
  with `rate = expm1(u)` and stopping before rate rounds to -1. It refines the first bracket
  on each side and chooses the smaller absolute rate (positive side wins a tie).
  Refinement changes between secant and bisection, stops at an exact root, neighbouring
  endpoints, or width <= `4 * EPSILON * max(abs(lo), abs(hi))`, at most 4000 steps.
  These numerical branches have no additional real-formula seam for an isolated root.
  Root creation, bracket loss and equal-magnitude root selection can change the selected
  root or produce NoSolution. At a simple root F, each input slope is `-F_input / F_rate`.
  At F_rate = 0 it can diverge; there is no global finite slope or jump bound.

Floating-point rounding can produce small bit steps at every operation, including U, E and
DU. The 50-digit values below describe real-formula limits, not a bound on those bit steps.
Bit compatibility is checked separately by `tests/plain_api_unchanged.rs` for both types.

At D0, the left side is outside the domain, so a two-sided step and classification do not
exist. For life = 5 and cost = 1000, the right limit at salvage = 0 is 1000 for period 1
and zero for periods 2 through 5; the right slopes are -infinity for period 1 and +infinity
for periods 2 through 5. In general, writing a = (period - 1) / life and b = 1 / life,
the value for positive salvage s is `cost * ((s/cost)^a - (s/cost)^(a+b))`.
This gives every one-sided limit, including life = 1, whose slope is -1. At salvage = cost,
only a left derivative exists. Neither endpoint is a two-sided numeric jump.

## Calculated limits and slopes

Regenerate this section with `python3 tools/oracle/gen_uncertainty_seams.py`.
The calculation uses mpmath at 50 decimal digits. Tables display 18 significant digits.
Unless stated otherwise: principal/cost = 1000, payment = -100 for time-value calls and
+100 for annuities, fv = 0, nper = 12, End timing, growth = 0.03, life = 5, per = 2,
and k = 4. Slopes vary the named real coordinate, with all other inputs fixed.

<!-- seams:start -->
| Function / seam | Coordinate | Step | Left slope | Right slope | Result |
|---|---|---|---|---|---|
| fv Z/X | rate = 0 | 0.0 | -5400.0 | -5400.0 | corner |
| pv Z/X | rate = 0 | 0.0 | -7800.0 | -7800.0 | corner |
| pmt Z/X/U | rate = 0 | 0.0 | -541.666666666666667 | -541.666666666666667 | corner |
| annuity_pv Z | rate = 0 | 0.0 | -7800.0 | -7800.0 | corner |
| annuity_fv Z | rate = 0 | 0.0 | 6600.0 | 6600.0 | corner |
| sinking_fund_payment Z/X/U | rate = 0 | 0.0 | -458.333333333333333 | -458.333333333333333 | corner |
| ipmt Z/X | rate = 0 | 0.0 | -916.666666666666667 | -916.666666666666667 | corner |
| ppmt Z/X/E | rate = 0 | 0.0 | 375.0 | 375.0 | corner |
| balance_after Z/X | rate = 0 | 0.0 | -1333.33333333333333 | -1333.33333333333333 | corner |
| total_paid Z/X | rate = 0 | 0.0 | 6500.0 | 6500.0 | corner |
| total_interest Z/X | rate = 0 | 0.0 | 6500.0 | 6500.0 | corner |
| nper Z | rate = 0 | 0.0 | 55.0 | 55.0 | corner |
| rate R (isolated root) | fv = 0; pv = 1200; rate = 0 | 0.0 | -0.000128205128205128205 | -0.000128205128205128205 | corner |
| growing_annuity_pv G | rate = growth = 0.03 | 0.0 | -7352.248091243284 | -7352.248091243284 | corner |
| declining_balance DH | salvage = 500 | 0.0 | -0.258066401285709577 | -0.258066401285709577 | corner |
| double_declining_balance DC, period 1 | salvage = 600.0 | 0.0 | 0.0 | -1.0 | corner |
| double_declining_balance DZ, period 2 | salvage = 600.0 | 0.0 | -1.0 | 0.0 | corner |
| double_declining_balance DC, period 2 | salvage = 360.0 | 0.0 | 0.0 | -1.0 | corner |
| double_declining_balance DZ, period 3 | salvage = 360.0 | 0.0 | -1.0 | 0.0 | corner |
| double_declining_balance DC, period 3 | salvage = 216.0 | 0.0 | 0.0 | -1.0 | corner |
| double_declining_balance DZ, period 4 | salvage = 216.0 | 0.0 | -1.0 | 0.0 | corner |
| double_declining_balance DC, period 4 | salvage = 129.6 | 0.0 | 0.0 | -1.0 | corner |
| double_declining_balance DZ, period 5 | salvage = 129.6 | 0.0 | -1.0 | 0.0 | corner |
| double_declining_balance DC, period 5 | salvage = 77.76 | 0.0 | 0.0 | -1.0 | corner |
| fv W | End -> Begin; rate = 0.03 | 42.5760886846178945 | -8548.21682484651775 | -6887.13617997718306 | jump |
| pv W | End -> Begin; rate = 0.03 | 29.8620119807026946 | -5941.95971216477398 | -5124.81810417296071 | jump |
| pmt W | End -> Begin; rate = 0.03 | 2.92608015940669007 | -599.700045194027916 | -487.53790279657435 | jump |
| nper W | End -> Begin; rate = 0.03 | -0.419685370067267448 | 86.9637955947057478 | 67.3888531814957383 | jump |
| annuity_pv W | End -> Begin; rate = 0.03 | 29.8620119807026946 | -5941.95971216477398 | -5124.81810417296071 | jump |
| annuity_fv W | End -> Begin; rate = 0.03 | 42.5760886846178945 | 8062.58962384682919 | 9723.67026871616388 | jump |
| perpetuity W | End -> Begin; rate = 0.03 | 100.0 | -111111.111111111111 | -111111.111111111111 | jump |
| sinking_fund_payment W | End -> Begin; rate = 0.03 | -2.05229375163969977 | -400.299954805972084 | -455.05800633718001 | jump |
| ipmt per=2 W | End -> Begin; rate = 0.03 | 0.812217595217799298 | -941.546913171216137 | -887.837857602546434 | jump |
| ppmt per=2 W | End -> Begin; rate = 0.03 | 2.11386256418889077 | 341.846867977188221 | 400.299954805972084 | jump |
| ipmt per=1 W | End -> Begin; rate = 0.03 | 30.0 | -1000.0 | 0.0 | jump |
| ppmt per=1 W | End -> Begin; rate = 0.03 | -27.0739198405933099 | 400.299954805972084 | -487.53790279657435 | jump |
| rate W | End -> Begin; slopes vary pv | 0.00580298959314324818 | -0.000167153837841776803 | -0.000203311826572428681 | jump |
| compound_amount M | m: 1 -> 12; rate = 0.03 | 6.92474708357703185 | 16610.8064486933469 | 17149.3542216030641 | jump |
| effective_rate M | m: 1 -> 12; rate = 0.03 | 0.000415956913507320092 | 1.0 | 1.02784634106085518 | jump |
| nominal_rate M | m: 1 -> 12; rate = 0.03 | -0.00040476273235680024 | 1.0 | 0.973268223079906408 | jump |
| rate R selection tie | pmt = -2; nper=2, pv=1, fv=2.99 | 0.2 | 9.5 | -10.5 | jump |
<!-- seams:end -->

## Ada

Every function with an uncertainty form (`_u` or `_propagate`) in the C header has a `Measured`
overload in `ada/`. There is no exception today. `tests/ada_uncertain_coverage.rs` checks this
in the gate; a function that cannot have a form goes in its short reasoned list.

## Release notes

The plain Rust and C signatures and scalar result bits are pinned before uncertainty work.
The benchmark measures the central time-value calls `fv`, `pv` and `pmt`. No usage telemetry
is collected, so these are representative common calls rather than a measured popularity ranking.

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

