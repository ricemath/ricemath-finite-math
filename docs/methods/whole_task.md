# Methods of whole_task

These functions give a whole answer in one record. They call the functions of the crate and write no formula a second time. The rate of one period is `i = rate_percent_per_year / 100 / payments_per_year`. Money is not rounded.

## loan_summary

Calculates the payment, the totals, the first interest and principal, and the date of the last payment of a loan.
Equation: A = P i / (1 - (1+i)^-n), as in schedule; total paid n A; total interest n A - P.
Derivation: the present value of n level payments A at the end of each period is A (1 - (1+i)^-n) / i; setting it equal to P gives A. The first interest is P i and the first principal is A - P i. The dates are 12/n months after the first date (counted from it, with the day cut to the month length), or 14 or 7 days for 26 or 52 payments a year.

## loan_compare

Calculates the payment and the total cost of two loans, and which costs less.
Equation: cost = n A + fees, with A as in loan_summary.
Derivation: the cost is the sum of all payments plus the one-time fees. The sum is not discounted to present value, so a later payment is not made cheaper. The differences are b - a.

## extra_payment_effect

Calculates how many payments, and how much interest, an extra payment saves.
Derivation: with the balance B, the interest of a period is B i. If B + B i is at most A + extra, that is the last payment, of the amount B + B i. Else the new balance is B + B i - A - extra. The loop has at most n steps. The interest saved is the total interest of the plain loan minus the interest charged in the loop.

## savings_goal

Calculates the deposit that reaches a target with a start balance.
Derivation: the start balance grows to S (1+i)^n. The deposits must make up target - S (1+i)^n, which is the future value of an annuity: the deposit comes from sinking_fund_payment. If the start balance alone reaches the target, the deposit is 0. The interest earned is target - S - n D.
