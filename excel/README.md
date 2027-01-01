# Excel Office.js add-in

The `FINITEMATH` namespace calls the wasm wrapper with double precision numbers.
See [installation and the full function reference](../docs/excel.md).

## Loan and savings helpers

These functions use annual rates in **percent**, such as `6` for six percent.
They return rectangular label/value spill ranges. A flag is `1` for true or `0` for false.
Blank cells pad shorter rows. Amounts use the currency units of the inputs without currency rounding.

| Worksheet function                | Arguments                                                                       | Spill rows in order                                                                                                    |
| --------------------------------- | ------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `FINITEMATH.LOAN_SUMMARY`         | principal, rate_percent_per_year, payments_per_year, payments, year, month, day | payment, totalPaid, totalInterest, firstInterest, firstPrincipal, lastPayment                                          |
| `FINITEMATH.LOAN_COMPARE`         | a, b                                                                            | paymentA, paymentB, totalCostA, totalCostB, paymentDifference, costDifference, cheaper                                 |
| `FINITEMATH.EXTRA_PAYMENT_EFFECT` | principal, rate_percent_per_year, payments_per_year, payments, extra_payment    | payment, paymentsBefore, paymentsAfter, paymentsSaved, interestBefore, interestAfter, interestSaved, lastPaymentAmount |
| `FINITEMATH.SAVINGS_GOAL`         | target, start_balance, rate_percent_per_year, deposits_per_year, deposits, when | deposit, totalDeposits, valueOfStart, interestEarned, reachedWithoutDeposits                                           |

`LOAN_SUMMARY` takes the first payment date as separate year, month and day integers.
Its lastPayment row contains the label followed by year, month and day; other rows have two blank trailing cells.
Each loan in `LOAN_COMPARE` is a five-cell row or column: principal, annual percent rate,
payments per year, payment count, fees. Differences are second minus first; cheaper is
`first`, `second` or `equal`. Payment and deposit frequencies are 1, 2, 3, 4, 6, 12, 26 or 52.
Counts are positive integers. `SAVINGS_GOAL` uses timing 0 for period end or 1 for period start.
Domain errors become Excel cell errors through the same engine as the other functions.

For example, `=FINITEMATH.LOAN_SUMMARY(1000,6,12,12,2027,1,31)` spills six rows and four columns.
`=FINITEMATH.SAVINGS_GOAL(10000,0,0,12,40,0)` spills five label/value rows.

## Simplex tableau trace

`=FINITEMATH.LP_SOLVE_STEPS(sense,c,a,relations,b)` accepts the same exact inputs as
`LP_SOLVE_EXACT`: integers or fraction text for coefficients, `max` or `min` for sense,
and `<=`, `=` or `>=` for relations. It collects the wasm tableau callback into a spill range.
The first row is `status`, the status text, `pivots`, the pivot count, `alternativeOptima`,
a 1 or 0 flag, and two blanks. Each subsequent row describes one tableau cell in eight columns:
step (starting at 1), phase, entering, leaving, row, column, numerator, denominator.
Entering, leaving, row and column use zero-based indexes; absent pivots are blank.
Infeasible and unbounded problems retain their status and trace. Invalid inputs use Excel cell errors.

The C helpers `finite_error_kind`, `finite_error_kind_name` and `finite_status_name` have no
worksheet entry points: wasm consumes C status codes and throws exceptions, and the Excel engine
translates those into cell errors with messages. See [language coverage](../docs/language-coverage.md).
