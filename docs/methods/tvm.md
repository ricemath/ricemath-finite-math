# Methods of src/tvm.rs

Symbols: r rate per period (r > -1), n number of periods, p payment per period, w = 0 for payments at the end of a
period (`When::End`) and w = 1 for payments at the start (`When::Begin`), c = 1 + r w. The sign rule is that of
the cash-flow convention: money received is positive, money paid is negative, and the three balance terms sum to
zero: pv (1 + r)^n + p c ((1 + r)^n - 1)/r + fv = 0 (r = 0: pv + p n + fv = 0). Each function checks its inputs
(finite, r > -1), then evaluates a closed form with no loop, using `ln_1p` and `exp_m1` for small r. A result
that is not finite is `Error::NoValue`.

## fv

Calculates the future value of a present value pv and n payments p.
Equation: fv = -(pv (1 + r)^n + p c ((1 + r)^n - 1)/r); r = 0: -(pv + p n).
Symbols and units: amounts in one currency; r per period; n in periods, n >= 0.
Steps: check r, n >= 0, p, pv; if r = 0 return -(pv + p n); else x = n `ln_1p`(r), then
-(pv `exp`(x) + p c `exp_m1`(x)/r).
Range and errors: `InvalidInput` for r <= -1 or not finite, n < 0 or not finite, p or pv not finite; `NoValue` on overflow.
Derivation: the balance equation above is the starting equation. A present value pv grows by (1 + r)^n. A
payment p at the end of period t grows by (1 + r)^(n-t), so the n payments sum to p (1 + (1 + r) + ... +
(1 + r)^(n-1)) = p ((1 + r)^n - 1)/r (geometric sum); payments at the start of a period are worth (1 + r) more,
which is the factor c. Solving the balance equation for fv gives the equation. For r = 0 nothing grows. Also
(1 + r)^n = exp(n ln_1p(r)) and (1 + r)^n - 1 = exp_m1(n ln_1p(r)).

## pv

Calculates the present value of n payments p and a future value fv.
Equation: pv = -(fv + p c ((1 + r)^n - 1)/r)/(1 + r)^n; r = 0: -(fv + p n).
Symbols and units: as fv.
Steps: check r, n >= 0, p, fv; if r = 0 return -(fv + p n); x = n `ln_1p`(r); if x > 0 return
-fv `exp`(-x) + p c `exp_m1`(-x)/r; else -(fv + p c `exp_m1`(x)/r)/`exp`(x). The two forms are equal; the code
picks the one without a large intermediate value.
Range and errors: as fv; n = 0 gives -fv.
Derivation: solve the balance equation of the top of this file for pv, with the geometric sum of fv. Divide by
(1 + r)^n. Since 1/(1 + r)^n = exp(-x), the sum term is p c (1 - exp(-x))/r = -p c exp_m1(-x)/r, which is the first form.

## pmt

Calculates the level payment that takes pv to fv in n periods.
Equation: p = -(fv + pv (1 + r)^n) r / (c ((1 + r)^n - 1)); r = 0: -(fv + pv)/n.
Symbols and units: as fv; here n > 0.
Steps: check r, n > 0, pv, fv; if r = 0 return -(fv + pv)/n; x = n `ln_1p`(r); if x = 0 (the exponent
underflowed) return -(fv + pv)/(c n); if x > 0 return -(fv `exp`(-x) + pv) r/(c (-`exp_m1`(-x))); else
-(fv + pv `exp`(x)) r/(c `exp_m1`(x)).
Range and errors: `InvalidInput` for n <= 0, and as fv; `NoValue` when the result is not finite.
Derivation: solve the balance equation for p: p c ((1 + r)^n - 1)/r = -(fv + pv (1 + r)^n). Divide by
c ((1 + r)^n - 1)/r. For r = 0 the equation is pv + p n + fv = 0. When x underflows, r/exp_m1(x) tends to 1/n
because exp_m1(x) = x + O(x^2) and x = n r (1 + O(r)). The x > 0 form divides the numerator and denominator by
(1 + r)^n.
