# Methods of src/amortization.rs

Symbols: r rate per payment period (above -1), n payments, P principal, k payments made, payments at period end.
Each function checks r, n >= 1 and P first.

## schedule

Calculates the table of a loan: for each payment the payment, interest, principal part and balance.
Equation: payment A = P r/(1 - (1 + r)^-n) (r = 0: P/n); interest_k = r B_(k-1); principal_k = A - interest_k;
B_k = P (1 + r)^k ((1 + r)^(n-k) - 1)/((1 + r)^n - 1).
Steps: the iterator keeps the count of finished payments; for each next payment it takes the previous balance,
computes the interest, and takes the balance from the closed form of balance_after. The last item has
principal = B_(n-1), payment = B_(n-1) + interest and balance exactly 0.
Derivation: the payment A is the level payment of annuity_pv, solved for A with pv = P (see annuity.md): the
present value of n payments A at rate r equals P. Each period the interest r B_(k-1) is added and A is paid:
B_k = B_(k-1)(1 + r) - A. Solving this recurrence from B_0 = P gives B_k = P (1 + r)^k - A ((1 + r)^k - 1)/r,
and inserting A gives the closed form above.

## balance_after

Calculates what is still owed after k payments.
Equation: B_k = P (1 + r)^k ((1 + r)^(n-k) - 1)/((1 + r)^n - 1); r = 0: P (n - k)/n; B_n = 0 exactly.
Steps: check inputs (k <= n); return exact 0 at k = n; r = 0 form; else the closed form with `exp_m1`.
Derivation: see schedule (B_k = P (1 + r)^k - A ((1 + r)^k - 1)/r with the level payment A). Put A over a common
denominator to get the form above.

## total_interest

Calculates all the interest paid over the loan.
Equation: n A - P.
Derivation: the payments sum to n A. Of this, P repays the principal (the last balance is 0), the rest is interest.

## total_paid

Calculates all the money paid over the loan.
Equation: n A, with A as in schedule.
Derivation: the n payments are all equal to A; the sum is n A.
