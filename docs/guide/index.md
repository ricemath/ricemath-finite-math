# How-to guides for ricemath-finite-math

Find the guide page for a finance or matrix calculation: loan payment, NPV, IRR, annuity, depreciation, linear systems and Markov chains. Each page has one runnable example, the inputs with units and ranges, the errors and the measured accuracy.

## Guide pages

Loans and time value of money

- [Loan payment, future value and present value](loan-payment-future-value-present-value.md): compute PMT, FV and PV with the sign rule of numpy-financial.
- [Interest rate and number of periods](interest-rate-and-number-of-periods.md): solve for RATE and NPER from the other loan inputs.
- [Loan amortization schedule](loan-amortization-schedule.md): split each payment into interest and principal and find the remaining balance.

Cash flows and interest

- [Net present value and internal rate of return](net-present-value-and-irr.md): compute NPV, IRR and MIRR of equally spaced cash flows.
- [Compound interest and effective annual rate](compound-interest-and-effective-rate.md): compute simple, compound and continuous interest, APR to EAR and doubling time.
- [Annuity and perpetuity](annuity-and-perpetuity.md): compute annuity values, annuity due, growing annuity, perpetuity and sinking fund deposits.
- [Depreciation](depreciation.md): compute straight line, declining balance, double declining balance and sum of the years' digits expenses.

Matrices and Markov chains

- [Solve a linear system, determinant and inverse](matrix-solve-determinant-inverse.md): solve `A x = b`, and compute determinant, inverse, product and power.
- [Markov chain stationary distribution and absorption](markov-chain-stationary-and-absorbing.md): compute steady state, fundamental matrix, expected steps and absorption probabilities.

Numbers with an uncertainty

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): when to use a measured number, what `std_dev` means, warnings, unavailable outputs and correlated inputs. Read it after the plain pages.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| What is my monthly loan or mortgage payment? | `pmt` | [Loan payment](loan-payment-future-value-present-value.md) |
| What will my savings be worth later? Future value | `fv` | [Loan payment](loan-payment-future-value-present-value.md) |
| What is a stream of payments worth today? Present value | `pv`, `annuity_pv` | [Loan payment](loan-payment-future-value-present-value.md), [Annuity](annuity-and-perpetuity.md) |
| What interest rate does a loan charge? Solve for APR per period | `rate` | [Interest rate and periods](interest-rate-and-number-of-periods.md) |
| How many payments to pay off a loan? Term, months | `nper` | [Interest rate and periods](interest-rate-and-number-of-periods.md) |
| How much of a payment is interest or principal? | `ipmt`, `ppmt`, `schedule` | [Amortization schedule](loan-amortization-schedule.md) |
| How much do I still owe after k payments? Remaining balance | `balance_after` | [Amortization schedule](loan-amortization-schedule.md) |
| Total interest paid over a loan | `total_interest`, `total_paid` | [Amortization schedule](loan-amortization-schedule.md) |
| Is an investment worth it? Discounted cash flow, NPV | `npv` | [NPV and IRR](net-present-value-and-irr.md) |
| What is the return of a cash flow series? IRR, MIRR | `irr`, `mirr` | [NPV and IRR](net-present-value-and-irr.md) |
| Interest without compounding | `simple_interest` | [Compound interest](compound-interest-and-effective-rate.md) |
| Balance with compound or continuous interest | `compound_amount`, `continuous_amount` | [Compound interest](compound-interest-and-effective-rate.md) |
| Convert APR to EAR, or EAR to APR. Nominal and effective rate | `effective_rate`, `nominal_rate` | [Compound interest](compound-interest-and-effective-rate.md) |
| How long to double my money? Rule of 72 | `time_to_multiple` | [Compound interest](compound-interest-and-effective-rate.md) |
| Ordinary annuity or annuity due value | `annuity_pv`, `annuity_fv` | [Annuity](annuity-and-perpetuity.md) |
| Value of payments that grow, or last for ever | `growing_annuity_pv`, `perpetuity`, `growing_perpetuity` | [Annuity](annuity-and-perpetuity.md) |
| How much to deposit each period to reach a target? Sinking fund | `sinking_fund_payment` | [Annuity](annuity-and-perpetuity.md) |
| Yearly expense of an asset. Straight line, DDB, SYD | `straight_line`, `declining_balance`, `double_declining_balance`, `sum_of_years_digits` | [Depreciation](depreciation.md) |
| Solve simultaneous equations. Gaussian elimination | `solve` | [Linear systems](matrix-solve-determinant-inverse.md) |
| Determinant or inverse of a matrix | `determinant`, `inverse` | [Linear systems](matrix-solve-determinant-inverse.md) |
| Add, multiply or power a matrix | `add`, `multiply`, `power` | [Linear systems](matrix-solve-determinant-inverse.md) |
| Long-run or steady state probabilities of a Markov chain | `stationary_distribution` | [Markov chains](markov-chain-stationary-and-absorbing.md) |
| Is my transition matrix valid? Row stochastic | `is_row_stochastic` | [Markov chains](markov-chain-stationary-and-absorbing.md) |
| Probabilities after k steps | `distribution_after` | [Markov chains](markov-chain-stationary-and-absorbing.md) |
| Expected steps to absorption, absorption probability, fundamental matrix | `expected_steps`, `absorption_probabilities`, `fundamental_matrix` | [Markov chains](markov-chain-stationary-and-absorbing.md) |

Every function has a row in the [function index](../../README.md#function-index).

## Pages still to write

None. Every task group of the [README](../../README.md#what-you-can-compute) has a page.
