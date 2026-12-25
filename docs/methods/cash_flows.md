# Methods of src/cash_flows.rs

Values are in time order, the first at t = 0. Money paid out is negative.

## npv

Calculates the net present value of a series of cash flows.
Equation: npv = sum over t of values[t]/(1 + rate)^t, the first value at t = 0 as in numpy-financial.
Steps: check (rate above -1, at least 1 finite value); add the terms.
Valid range and errors: see the rustdoc `# Errors`. Source: the equation of numpy-financial `npv`.

## irr

Calculates the rate at which npv is 0.
Equation: the root r > -1 of sum values[t]/(1 + r)^t = 0 with the smallest |r| among the sign changes on the grid.
Steps: check (values need a positive and a negative flow); call `solver::nearest_root` on the npv function. That
search goes out from u = ln(1 + r) = 0 on both sides on a grid 1e-3 * 1.25^j up to u = 14 (positive side) and -40
(negative side), takes the first sign change on each side, refines it with Illinois steps (regula falsi with a
halved end value, with a bisection step every third step when the bracket did not halve) until the bracket is
4 eps wide, and returns the root of smaller |r|. Two roots inside one grid cell are not found. `NoSolution` when
the grid has no sign change.
Source: the equation and the sign rule are in numpy-financial `irr`; its root method is not used.

## mirr

Calculates the modified internal rate of return.
Equation: mirr = (|npv(reinvest_rate, positive values)|/|npv(finance_rate, negative values)|)^(1/(n-1)) (1 + reinvest_rate) - 1,
n = number of values.
Steps: check; split the values by sign (the other part is 0); compute the two npv; one power and one product.
Source: the equation of numpy-financial `mirr`; OpenFormula has the same function (read through numpy-financial only).
