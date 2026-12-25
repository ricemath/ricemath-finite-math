# Methods of src/interest.rs

Symbols: P principal, j nominal rate a year, m periods a year, t years, i effective rate. Rates are decimals.
All functions check their inputs first (finite values, rate above -1, counts in range; see the `# Errors`
part of each rustdoc) and then run one closed form in the caller's float type.

## simple_interest

Calculates the interest that a principal earns at a fixed rate, with no interest on interest.
Equation: interest = P * rate * time (currency; rate per time unit, time in that unit).
Steps: check the three inputs; multiply; the result is not finite gives `NoValue`.
Definition: simple interest is defined as the product of the principal, the rate and the time.

## compound_amount

Calculates the amount after interest is added m times a year.
Equation: amount = P (1 + j/m)^(m t) = P exp(m t ln_1p(j/m)).
Steps: check inputs; compute `ln_1p(j/m)` (exact near 0), multiply by m t, apply `exp`, multiply by P.
Derivation: start from the definition of compounding: in each period the balance is multiplied by (1 + j/m).
After k periods the balance is P (1 + j/m)^k. With k = m t this is the equation. Write a^k = exp(k ln a) with
a = 1 + j/m, and ln a = ln_1p(j/m); the code uses this form for accuracy when j/m is small.

## continuous_amount

Calculates the amount when interest is added at every instant.
Equation: amount = P exp(rate * t).
Steps: check inputs; multiply rate by t; `exp`; multiply by P.
Derivation: start from compound_amount with j = rate. For m periods a year, amount = P (1 + rate/m)^(m t).
Since (1 + x/m)^m = exp(m ln(1 + x/m)) and m ln(1 + x/m) tends to x when m tends to infinity, the limit is
P exp(rate t). The code evaluates the limit form directly.

## effective_rate

Calculates the yearly rate that gives the same amount as a nominal rate compounded m times a year.
Equation: i = (1 + j/m)^m - 1 = exp_m1(m ln_1p(j/m)).
Steps: check inputs (m at least 1); `ln_1p`; multiply by m; `exp_m1`.
Derivation: after one year the amount is P (1 + j/m)^m (see compound_amount with t = 1). The effective rate i
is defined by P (1 + i) = that amount, so i = (1 + j/m)^m - 1. The code writes it with `exp_m1` and `ln_1p`
to keep the digits when j/m is small.

## nominal_rate

Calculates the nominal rate (compounded m times a year) that gives a stated effective yearly rate.
Equation: j = m ((1 + i)^(1/m) - 1) = m exp_m1(ln_1p(i)/m).
Steps: check inputs (i above -1, m at least 1); `ln_1p(i)`; divide by m; `exp_m1`; multiply by m.
Derivation: solve the equation i = (1 + j/m)^m - 1 of effective_rate for j: (1 + i)^(1/m) = 1 + j/m, so
j = m ((1 + i)^(1/m) - 1).

## time_to_multiple

Calculates the number of periods in which money grows by a given multiple (2 gives the doubling time).
Equation: t = ln(M) / ln_1p(rate), in periods.
Steps: check inputs (rate above -1 and not 0, M above 0); divide two logarithms.
Derivation: the amount after t periods is P (1 + rate)^t. Set it equal to M P and take logarithms:
t ln(1 + rate) = ln M.
