# Made by r/tools/gen.py. Do not edit.

fv <- function(rate, nper, pmt, pv, when = "end", single = FALSE) {
  if (measured(rate, nper, pmt, pv, when)) return(uncertain('fv', list(rate = rate, nper = nper, pmt = pmt, pv = pv, when = when), c("when"), single))
  r <- run(single, C_w_fv, C_w_fv_f32, num(rate, 'rate'), num(nper, 'nper'), num(pmt, 'pmt'), num(pv, 'pv'), timing(when))
  r
}

pv <- function(rate, nper, pmt, fv, when = "end", single = FALSE) {
  if (measured(rate, nper, pmt, fv, when)) return(uncertain('pv', list(rate = rate, nper = nper, pmt = pmt, fv = fv, when = when), c("when"), single))
  r <- run(single, C_w_pv, C_w_pv_f32, num(rate, 'rate'), num(nper, 'nper'), num(pmt, 'pmt'), num(fv, 'fv'), timing(when))
  r
}

pmt <- function(rate, nper, pv, fv, when = "end", single = FALSE) {
  if (measured(rate, nper, pv, fv, when)) return(uncertain('pmt', list(rate = rate, nper = nper, pv = pv, fv = fv, when = when), c("when"), single))
  r <- run(single, C_w_pmt, C_w_pmt_f32, num(rate, 'rate'), num(nper, 'nper'), num(pv, 'pv'), num(fv, 'fv'), timing(when))
  r
}

nper <- function(rate, pmt, pv, fv, when = "end", single = FALSE) {
  if (measured(rate, pmt, pv, fv, when)) return(uncertain('nper', list(rate = rate, pmt = pmt, pv = pv, fv = fv, when = when), c("when"), single))
  r <- run(single, C_w_nper, C_w_nper_f32, num(rate, 'rate'), num(pmt, 'pmt'), num(pv, 'pv'), num(fv, 'fv'), timing(when))
  r
}

rate <- function(nper, pmt, pv, fv, when = "end", single = FALSE) {
  if (measured(nper, pmt, pv, fv, when)) return(uncertain('rate', list(nper = nper, pmt = pmt, pv = pv, fv = fv, when = when), c("when"), single))
  r <- run(single, C_w_rate, C_w_rate_f32, num(nper, 'nper'), num(pmt, 'pmt'), num(pv, 'pv'), num(fv, 'fv'), timing(when))
  r
}

ipmt <- function(rate, per, nper, pv, fv, when = "end", single = FALSE) {
  if (measured(rate, per, nper, pv, fv, when)) return(uncertain('ipmt', list(rate = rate, per = per, nper = nper, pv = pv, fv = fv, when = when), c("per", "when"), single))
  r <- run(single, C_w_ipmt, C_w_ipmt_f32, num(rate, 'rate'), whole(per, 'per'), num(nper, 'nper'), num(pv, 'pv'), num(fv, 'fv'), timing(when))
  r
}

ppmt <- function(rate, per, nper, pv, fv, when = "end", single = FALSE) {
  if (measured(rate, per, nper, pv, fv, when)) return(uncertain('ppmt', list(rate = rate, per = per, nper = nper, pv = pv, fv = fv, when = when), c("per", "when"), single))
  r <- run(single, C_w_ppmt, C_w_ppmt_f32, num(rate, 'rate'), whole(per, 'per'), num(nper, 'nper'), num(pv, 'pv'), num(fv, 'fv'), timing(when))
  r
}

simple_interest <- function(principal, rate, time, single = FALSE) {
  if (measured(principal, rate, time)) return(uncertain('simple_interest', list(principal = principal, rate = rate, time = time), c(), single))
  r <- run(single, C_w_simple_interest, C_w_simple_interest_f32, num(principal, 'principal'), num(rate, 'rate'), num(time, 'time'))
  r
}

compound_amount <- function(principal, annual_rate, periods_per_year, years, single = FALSE) {
  if (measured(principal, annual_rate, periods_per_year, years)) return(uncertain('compound_amount', list(principal = principal, annual_rate = annual_rate, periods_per_year = periods_per_year, years = years), c("periods_per_year"), single))
  r <- run(single, C_w_compound_amount, C_w_compound_amount_f32, num(principal, 'principal'), num(annual_rate, 'annual_rate'), whole(periods_per_year, 'periods_per_year'), num(years, 'years'))
  r
}

continuous_amount <- function(principal, annual_rate, years, single = FALSE) {
  if (measured(principal, annual_rate, years)) return(uncertain('continuous_amount', list(principal = principal, annual_rate = annual_rate, years = years), c(), single))
  r <- run(single, C_w_continuous_amount, C_w_continuous_amount_f32, num(principal, 'principal'), num(annual_rate, 'annual_rate'), num(years, 'years'))
  r
}

effective_rate <- function(nominal_rate, periods_per_year, single = FALSE) {
  if (measured(nominal_rate, periods_per_year)) return(uncertain('effective_rate', list(nominal_rate = nominal_rate, periods_per_year = periods_per_year), c("periods_per_year"), single))
  r <- run(single, C_w_effective_rate, C_w_effective_rate_f32, num(nominal_rate, 'nominal_rate'), whole(periods_per_year, 'periods_per_year'))
  r
}

nominal_rate <- function(effective_rate, periods_per_year, single = FALSE) {
  if (measured(effective_rate, periods_per_year)) return(uncertain('nominal_rate', list(effective_rate = effective_rate, periods_per_year = periods_per_year), c("periods_per_year"), single))
  r <- run(single, C_w_nominal_rate, C_w_nominal_rate_f32, num(effective_rate, 'effective_rate'), whole(periods_per_year, 'periods_per_year'))
  r
}

time_to_multiple <- function(rate, multiple, single = FALSE) {
  if (measured(rate, multiple)) return(uncertain('time_to_multiple', list(rate = rate, multiple = multiple), c(), single))
  r <- run(single, C_w_time_to_multiple, C_w_time_to_multiple_f32, num(rate, 'rate'), num(multiple, 'multiple'))
  r
}

annuity_pv <- function(rate, nper, payment, when = "end", single = FALSE) {
  if (measured(rate, nper, payment, when)) return(uncertain('annuity_pv', list(rate = rate, nper = nper, payment = payment, when = when), c("when"), single))
  r <- run(single, C_w_annuity_pv, C_w_annuity_pv_f32, num(rate, 'rate'), num(nper, 'nper'), num(payment, 'payment'), timing(when))
  r
}

annuity_fv <- function(rate, nper, payment, when = "end", single = FALSE) {
  if (measured(rate, nper, payment, when)) return(uncertain('annuity_fv', list(rate = rate, nper = nper, payment = payment, when = when), c("when"), single))
  r <- run(single, C_w_annuity_fv, C_w_annuity_fv_f32, num(rate, 'rate'), num(nper, 'nper'), num(payment, 'payment'), timing(when))
  r
}

growing_annuity_pv <- function(rate, growth, nper, payment, single = FALSE) {
  if (measured(rate, growth, nper, payment)) return(uncertain('growing_annuity_pv', list(rate = rate, growth = growth, nper = nper, payment = payment), c(), single))
  r <- run(single, C_w_growing_annuity_pv, C_w_growing_annuity_pv_f32, num(rate, 'rate'), num(growth, 'growth'), num(nper, 'nper'), num(payment, 'payment'))
  r
}

perpetuity <- function(rate, payment, when = "end", single = FALSE) {
  if (measured(rate, payment, when)) return(uncertain('perpetuity', list(rate = rate, payment = payment, when = when), c("when"), single))
  r <- run(single, C_w_perpetuity, C_w_perpetuity_f32, num(rate, 'rate'), num(payment, 'payment'), timing(when))
  r
}

growing_perpetuity <- function(rate, growth, payment, single = FALSE) {
  if (measured(rate, growth, payment)) return(uncertain('growing_perpetuity', list(rate = rate, growth = growth, payment = payment), c(), single))
  r <- run(single, C_w_growing_perpetuity, C_w_growing_perpetuity_f32, num(rate, 'rate'), num(growth, 'growth'), num(payment, 'payment'))
  r
}

sinking_fund_payment <- function(rate, nper, future_value, when = "end", single = FALSE) {
  if (measured(rate, nper, future_value, when)) return(uncertain('sinking_fund_payment', list(rate = rate, nper = nper, future_value = future_value, when = when), c("when"), single))
  r <- run(single, C_w_sinking_fund_payment, C_w_sinking_fund_payment_f32, num(rate, 'rate'), num(nper, 'nper'), num(future_value, 'future_value'), timing(when))
  r
}

straight_line <- function(cost, salvage, life, single = FALSE) {
  if (measured(cost, salvage, life)) return(uncertain('straight_line', list(cost = cost, salvage = salvage, life = life), c("life"), single))
  r <- run(single, C_w_straight_line, C_w_straight_line_f32, num(cost, 'cost'), num(salvage, 'salvage'), whole(life, 'life'))
  r
}

declining_balance <- function(cost, salvage, life, period, single = FALSE) {
  if (measured(cost, salvage, life, period)) return(uncertain('declining_balance', list(cost = cost, salvage = salvage, life = life, period = period), c("life", "period"), single))
  r <- run(single, C_w_declining_balance, C_w_declining_balance_f32, num(cost, 'cost'), num(salvage, 'salvage'), whole(life, 'life'), whole(period, 'period'))
  r
}

double_declining_balance <- function(cost, salvage, life, period, single = FALSE) {
  if (measured(cost, salvage, life, period)) return(uncertain('double_declining_balance', list(cost = cost, salvage = salvage, life = life, period = period), c("life", "period"), single))
  r <- run(single, C_w_double_declining_balance, C_w_double_declining_balance_f32, num(cost, 'cost'), num(salvage, 'salvage'), whole(life, 'life'), whole(period, 'period'))
  r
}

sum_of_years_digits <- function(cost, salvage, life, period, single = FALSE) {
  if (measured(cost, salvage, life, period)) return(uncertain('sum_of_years_digits', list(cost = cost, salvage = salvage, life = life, period = period), c("life", "period"), single))
  r <- run(single, C_w_sum_of_years_digits, C_w_sum_of_years_digits_f32, num(cost, 'cost'), num(salvage, 'salvage'), whole(life, 'life'), whole(period, 'period'))
  r
}

balance_after <- function(rate, nper, principal, k, single = FALSE) {
  if (measured(rate, nper, principal, k)) return(uncertain('balance_after', list(rate = rate, nper = nper, principal = principal, k = k), c("nper", "k"), single))
  r <- run(single, C_w_balance_after, C_w_balance_after_f32, num(rate, 'rate'), whole(nper, 'nper'), num(principal, 'principal'), k)
  r
}

total_interest <- function(rate, nper, principal, single = FALSE) {
  if (measured(rate, nper, principal)) return(uncertain('total_interest', list(rate = rate, nper = nper, principal = principal), c("nper"), single))
  r <- run(single, C_w_total_interest, C_w_total_interest_f32, num(rate, 'rate'), whole(nper, 'nper'), num(principal, 'principal'))
  r
}

total_paid <- function(rate, nper, principal, single = FALSE) {
  if (measured(rate, nper, principal)) return(uncertain('total_paid', list(rate = rate, nper = nper, principal = principal), c("nper"), single))
  r <- run(single, C_w_total_paid, C_w_total_paid_f32, num(rate, 'rate'), whole(nper, 'nper'), num(principal, 'principal'))
  r
}

npv <- function(rate, values, single = FALSE) {
  r <- run(single, C_w_npv, C_w_npv_f32, num(rate, 'rate'), vec(values, 'values'))
  r
}

irr <- function(values, single = FALSE) {
  r <- run(single, C_w_irr, C_w_irr_f32, vec(values, 'values'))
  r
}

mirr <- function(values, finance_rate, reinvest_rate, single = FALSE) {
  r <- run(single, C_w_mirr, C_w_mirr_f32, vec(values, 'values'), num(finance_rate, 'finance_rate'), num(reinvest_rate, 'reinvest_rate'))
  r
}

add <- function(a, b, single = FALSE) {
  rows <- nr(a, 'a'); cols <- ncol(a); shape(b, rows, cols, 'b')
  r <- run(single, C_w_add, C_w_add_f32, rows, cols, rows_of(a, 'a'), rows_of(b, 'b'))
  by_row(r, rows, cols)
}

multiply <- function(a, b, single = FALSE) {
  m <- nr(a, 'a'); k <- ncol(a); p <- ncol_of(b, 'b'); shape(b, k, p, 'b')
  r <- run(single, C_w_multiply, C_w_multiply_f32, m, k, p, rows_of(a, 'a'), rows_of(b, 'b'))
  by_row(r, m, p)
}

power <- function(a, e, single = FALSE) {
  n <- square(a, 'a')
  r <- run(single, C_w_power, C_w_power_f32, n, rows_of(a, 'a'), whole(e, 'e'))
  by_row(r, n, n)
}

determinant <- function(a, single = FALSE) {
  n <- square(a, 'a')
  r <- run(single, C_w_determinant, C_w_determinant_f32, n, rows_of(a, 'a'))
  r
}

solve <- function(a, b, single = FALSE) {
  n <- square(a, 'a'); size(b, n, 'b')
  r <- run(single, C_w_solve, C_w_solve_f32, n, rows_of(a, 'a'), vec(b, 'b'))
  r
}

inverse <- function(a, single = FALSE) {
  n <- square(a, 'a')
  r <- run(single, C_w_inverse, C_w_inverse_f32, n, rows_of(a, 'a'))
  by_row(r, n, n)
}

is_row_stochastic <- function(p, tol, single = FALSE) {
  n <- square(p, 'p')
  r <- run(single, C_w_is_row_stochastic, C_w_is_row_stochastic_f32, n, rows_of(p, 'p'), num(tol, 'tol'))
  r == 1L
}

distribution_after <- function(p, start, steps, single = FALSE) {
  n <- square(p, 'p'); size(start, n, 'start')
  r <- run(single, C_w_distribution_after, C_w_distribution_after_f32, n, rows_of(p, 'p'), vec(start, 'start'), whole(steps, 'steps'))
  r
}

stationary_distribution <- function(p, single = FALSE) {
  n <- square(p, 'p')
  r <- run(single, C_w_stationary_distribution, C_w_stationary_distribution_f32, n, rows_of(p, 'p'))
  r
}

fundamental_matrix <- function(q, single = FALSE) {
  t <- square(q, 'q')
  r <- run(single, C_w_fundamental_matrix, C_w_fundamental_matrix_f32, t, rows_of(q, 'q'))
  by_row(r, t, t)
}

expected_steps <- function(q, single = FALSE) {
  t <- square(q, 'q')
  r <- run(single, C_w_expected_steps, C_w_expected_steps_f32, t, rows_of(q, 'q'))
  r
}

absorption_probabilities <- function(q, r, single = FALSE) {
  t <- square(q, 'q'); a <- ncol_of(r, 'r'); shape(r, t, a, 'r')
  res <- run(single, C_w_absorption_probabilities, C_w_absorption_probabilities_f32, t, a, rows_of(q, 'q'), rows_of(r, 'r'))
  by_row(res, t, a)
}

npv_dated <- function(rate, amounts, times, single = FALSE) {
  same_length(amounts, times = times)
  r <- run(single, C_w_npv_dated, C_w_npv_dated_f32, num(rate, 'rate'), vec(amounts, 'amounts'), vec(times, 'times'))
  r
}

irr_dated <- function(amounts, times, single = FALSE) {
  same_length(amounts, times = times)
  r <- run(single, C_w_irr_dated, C_w_irr_dated_f32, vec(amounts, 'amounts'), vec(times, 'times'))
  r
}

xnpv <- function(rate, amounts, day_numbers, single = FALSE) {
  same_length(amounts, day_numbers = day_numbers)
  r <- run(single, C_w_xnpv, C_w_xnpv_f32, num(rate, 'rate'), vec(amounts, 'amounts'), days(day_numbers, 'day_numbers'))
  r
}

xnpv_with <- function(rate, amounts, day_numbers, year_days, single = FALSE) {
  same_length(amounts, day_numbers = day_numbers)
  r <- run(single, C_w_xnpv_with, C_w_xnpv_with_f32, num(rate, 'rate'), vec(amounts, 'amounts'), days(day_numbers, 'day_numbers'), num(year_days, 'year_days'))
  r
}

xirr <- function(amounts, day_numbers, guess = 0.1, single = FALSE) {
  same_length(amounts, day_numbers = day_numbers)
  r <- run(single, C_w_xirr, C_w_xirr_f32, vec(amounts, 'amounts'), days(day_numbers, 'day_numbers'), num(guess, 'guess'))
  r
}

xirr_all <- function(amounts, day_numbers, low, high, max_roots = 20, single = FALSE) {
  same_length(amounts, day_numbers = day_numbers)
  r <- run(single, C_w_xirr_all, C_w_xirr_all_f32, vec(amounts, 'amounts'), days(day_numbers, 'day_numbers'), num(low, 'low'), num(high, 'high'), whole(max_roots, 'max_roots'))
  r
}

xnpv_u <- function(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, single = FALSE) {
  same_length(amounts, amount_std_devs = amount_std_devs, day_numbers = day_numbers)
  r <- run(single, C_w_xnpv_u, C_w_xnpv_u_f32, num(rate, 'rate'), num(rate_std_dev, 'rate_std_dev'), vec(amounts, 'amounts'), vec(amount_std_devs, 'amount_std_devs'), days(day_numbers, 'day_numbers'))
  c(value = r[1], std_dev = r[2])
}

xirr_u <- function(amounts, amount_std_devs, day_numbers, guess = 0.1, single = FALSE) {
  same_length(amounts, amount_std_devs = amount_std_devs, day_numbers = day_numbers)
  r <- run(single, C_w_xirr_u, C_w_xirr_u_f32, vec(amounts, 'amounts'), vec(amount_std_devs, 'amount_std_devs'), days(day_numbers, 'day_numbers'), num(guess, 'guess'))
  c(value = r[1], std_dev = r[2])
}

schedule <- function(rate, nper, principal, single = FALSE) {
  if (measured(rate, nper, principal)) return(uncertain('schedule', list(rate = rate, nper = nper, principal = principal), c(), single))
  r <- run(single, C_w_schedule, C_w_schedule_f32, num(rate, 'rate'), whole(nper, 'nper'), num(principal, 'principal'))
  as.data.frame(r)
}
