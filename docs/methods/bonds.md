# Methods of src/bonds.rs

Symbols: c coupon rate a year, f coupons a year, n coupons left, F face value, R redemption value, w fraction of a
period from the settlement day to the next coupon (0 < w <= 1), y yield a year compounded f times a year,
v = 1/(1 + y/f). The dirty price is P = sum for i = 0..n-1 of (F c/f) v^(w+i) + R v^(w+n-1). This is mathematics,
not advice; no day counts, call dates or taxes.

## bond_price

Calculates the dirty price, the accrued interest and the clean price at a yield.
Equation: P as above; accrued interest = (F c/f)(1 - w); clean = dirty - accrued.
Steps: check the bond terms and the yield (above -f); sum the coupons in closed form with `exp_m1`; add the
redemption; a result that is not finite is `NoValue`.
Derivation: start from the equation of P, which defines the price as the present value of the flows, each
discounted by v for each period. The coupons form a geometric sum: sum for i = 0..n-1 of (F c/f) v^(w+i) =
(F c/f) v^w (1 - v^n)/(1 - v). With x = ln(1 + y/f), v^k = exp(-k x), and 1 - v^n = -exp_m1(-n x); the
code uses `exp_m1` so that y near 0 keeps its digits. The accrued interest is the part (1 - w) of one coupon,
the part of the period that is already past.

## bond_yield

Calculates the yield at which the dirty price of a bond equals a given price.
Equation: solve bond_price(bond, y).dirty = dirty_price for y.
Steps: check the terms and the price (above 0; the bond needs a coupon or a redemption). The price falls as y
rises, so the root is unique. Bracket the root in x = ln(1 + y/f) from just above -f to x = -80 (as the code
states), and iterate Newton steps on the price (with the first and second derivative in x from the closed
forms) that stay inside the bracket; if a step leaves the bracket, bisect. `NoSolution` when no yield in the
bracket gives the price.

## bond_duration

Calculates Macaulay duration, modified duration, convexity and the price change for 1 basis point.
Equations: Macaulay = sum t_i CF_i v^(t_i f)/P in years, t_i = (w + i)/f (the redemption at t = (w + n - 1)/f);
modified = Macaulay/(1 + y/f); convexity = (1/P) d2P/dy2; price change for 1 bp = first order, for a rise of 0.0001.
Steps: check as bond_price; compute the price, its first and second derivative in x by the closed forms of the
sums (with a series of Bernoulli-number coefficients near y = 0); divide by the price (`NoValue` if the price is 0).

## zero_coupon_price

Calculates the price of a bond with no coupons.
Equation: F (1 + y/f)^(-f t).
Steps: check (F above 0, y above -f, t >= 0); `exp(-f t ln_1p(y/f))` times F.
Derivation: the only flow is F at time t, which is f t periods; discounting by (1 + y/f) per period, as in
bond_price, gives the equation.

## zero_coupon_yield

Calculates the yield of a bond with no coupons.
Equation: y = f ((F/P)^(1/(f t)) - 1).
Steps: check (P, F, t above 0); compute the power with `exp_m1` and multiply by f.
Derivation: solve the equation P = F (1 + y/f)^(-f t) of zero_coupon_price for y.
