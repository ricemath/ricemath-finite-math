# Methods of src/payment_parts.rs

Sign rule of numpy-financial: money paid out is negative. `per` counts from 1 to `nper`.

## ipmt

Calculates the interest part of payment `per`.
Equation: ipmt = rate fv(rate, per - 1, pmt(rate, nper, pv, fv, when), pv, when); for When::Begin it is 0 for per = 1
and is divided by (1 + rate) for per > 1.
Steps: check; compute the payment with the pmt formula; compute the balance after per - 1 payments with the fv
formula; multiply by the rate; apply the Begin rule.
Source: numpy-financial `ipmt`.

## ppmt

Calculates the principal part of payment `per`.
Equation: ppmt = pmt(rate, nper, pv, fv, when) - ipmt(rate, per, nper, pv, fv, when).
Steps: compute both and subtract.
Source: numpy-financial `ppmt`.
