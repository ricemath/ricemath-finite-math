# Methods of src/periods_rate.rs

w = 0 for payments at the end of the period, 1 at the start. Money paid out is negative.

## nper

Calculates the number of periods of a series of equal payments.
Equation: nper = ln_1p(-rate (fv + pv)/(pmt (1 + rate w) + pv rate))/ln_1p(rate); rate = 0: -(fv + pv)/pmt.
Steps: check; take the rate = 0 branch or compute the ratio, then the two logarithms; a ratio that gives no
logarithm is `NoValue`.
Source: numpy-financial `nper`.

## rate

Calculates the rate per period from the number of periods and the amounts.
Equation: the root r > -1 of fv + pv (1 + r)^nper + pmt (1 + r w)((1 + r)^nper - 1)/r = 0 with the smallest |r| among
the sign changes on the search grid.
Steps: check; call `solver::nearest_root` on this function (the search is described in cash_flows.md, irr).
`NoSolution` when no sign change exists.
Source: the equation and sign rule of numpy-financial `rate`; the root method differs from it.
