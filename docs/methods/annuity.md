# Methods of src/annuity.rs

Symbols: r rate per period, n number of periods, p payment, w = 0 for payments at the end of a period
(`When::End`) and w = 1 for payments at the start (`When::Begin`), g growth per period. Rates are decimals.
Each function checks its inputs, then evaluates a closed form (no loop); the case r = 0 has its own form.

## annuity_pv

Calculates the present value of n equal payments.
Equation: pv = p (1 + r w) (1 - (1 + r)^-n) / r = p (1 + r w) (-exp_m1(-n ln_1p(r))) / r; r = 0: p n.
Steps: check inputs; if r = 0 return p n; else `ln_1p`, `exp_m1`, divide by r, multiply by (1 + r w) p.
Derivation: with v = 1/(1 + r), the payment at the end of period t is worth p v^t. The sum
p (v + v^2 + ... + v^n) = p v (1 - v^n)/(1 - v) (geometric sum). Since 1 - v = r v, this is
p (1 - (1 + r)^-n)/r. Payments one period earlier (w = 1) are worth (1 + r) times more; the code uses
(1 + r w). For r = 0 each payment is worth p, so the sum is n p.

## annuity_fv

Calculates the future value of n equal payments, at the time of the last period.
Equation: fv = p (1 + r w) ((1 + r)^n - 1) / r; r = 0: p n.
Steps: as annuity_pv with `exp_m1(n ln_1p(r))`.
Derivation: a payment at the end of period t has grown by (1 + r)^(n-t) at time n, so the sum is
p (1 + (1 + r) + ... + (1 + r)^(n-1)) = p ((1 + r)^n - 1)/r (geometric sum). The factor (1 + r w) is as in
annuity_pv. For r = 0 the sum is n p.

## growing_annuity_pv

Calculates the present value of n payments that grow by g each period; the first payment p is at the end of
period 1.
Equation: pv = p (1 - ((1 + g)/(1 + r))^n)/(r - g) = p (-exp_m1(n ln_1p((g - r)/(1 + r))))/(r - g); r = g: p n/(1 + r).
Steps: check inputs; if r = g return p n/(1 + r); else the `exp_m1` form above.
Derivation: payment t is p (1 + g)^(t-1) and is worth p (1 + g)^(t-1)/(1 + r)^t. With q = (1 + g)/(1 + r) the sum is
(p/(1 + r)) (1 + q + ... + q^(n-1)) = (p/(1 + r)) (1 - q^n)/(1 - q). Since 1 - q = (r - g)/(1 + r), this is
p (1 - q^n)/(r - g). For r = g, q = 1 and each term is p/(1 + r). Also ln q = ln_1p((g - r)/(1 + r)), which
the code uses.

## perpetuity

Calculates the present value of equal payments that never end.
Equation: pv = p (1 + r w)/r.
Steps: check inputs (r above 0); divide.
Derivation: take annuity_pv and let n grow without bound. For r > 0, (1 + r)^-n tends to 0, so the limit is
p (1 + r w)/r.

## growing_perpetuity

Calculates the present value of payments that grow by g each period and never end; the first is at the end of
period 1.
Equation: pv = p/(r - g).
Steps: check inputs (r above g); divide.
Derivation: take growing_annuity_pv and let n grow. For r > g, q = (1 + g)/(1 + r) is below 1 and q^n tends to 0,
so the limit is p/(r - g).

## sinking_fund_payment

Calculates the equal payment that reaches a future value F after n periods.
Equation: p = F r/((1 + r w)((1 + r)^n - 1)); r = 0: F/n.
Steps: check inputs; if r = 0 return F/n; else `exp_m1(n ln_1p(r))` and divide.
Derivation: solve the equation of annuity_fv for p. For r = 0 the equation is F = n p.
