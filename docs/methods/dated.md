# Methods of src/dated.rs

Notation: P_i amount i, t_i its time in years from the first flow, x = 1 + rate. The present value is
sum P_i x^(-t_i), computed as sum P_i exp(-t_i ln x) in the caller's float type. Rates are decimals.

## npv_dated

Calculates the present value of amounts at times given in years.
Equation: sum P_i (1 + rate)^(-t_i); the first time need not be 0.
Steps: check the rate (above -1), the amounts, the length of the times and that each time is >= 0; add the
terms with `ln_1p(rate)`; a sum that is not finite is `NoValue`.
Definition: the present value of a flow at time t is defined as the flow divided by (1 + rate)^t; the function
adds these values.

## xnpv_with

Calculates the present value of amounts on whole day numbers, with a chosen year length.
Equation: sum P_i (1 + rate)^(-(d_i - d_1)/year_days).
Steps: check the rate and amounts; write t_i = (d_i - d_1)/year_days into `work` (a day before the first day, a
span that does not fit an i32 or a `year_days` not above 0 is an error); add the terms as npv_dated.
Definition: the same definition as npv_dated, with the times counted in days divided by `year_days`.

## irr_dated

Calculates the rate at which npv_dated is 0, for times in years.
Equation: the root of sum P_i (1 + rate)^(-t_i) = 0 nearest to rate 0.
Steps: check; the amounts need a flow above 0 and one below 0; if all times are equal, error "no rate found".
Then search in u = ln(1 + rate) from 0 outward in steps of 0.01 inside rates -0.999999 and 1e6, take the first
sign change, and refine it to 1e-14 relative in 1 + rate. A double root gives no sign change and can be missed.

## xirr

Calculates the rate at which xnpv is 0 (the spreadsheet function XIRR), with 365 days a year.
Equation: as irr_dated with t_i = (d_i - d_1)/365.
Steps: write the times as in xnpv; then the search of irr_dated, starting at ln(1 + guess) instead of 0.

## xirr_all

Calculates every rate between `low` and `high` at which xnpv is 0, in rising order.
Steps: as xirr for the times; cut the span of u = ln(1 + rate) between the two limits into 2000 equal steps;
each step with a sign change gives one root, refined to 1e-14 relative in 1 + rate; write the roots to `out`
and return their count. A double root, or two roots in one step, can be missed.
