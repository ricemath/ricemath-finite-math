# Ada finite math

`Ricemath_Finite_Math` is the native Ada 2022 package. Instantiate its generic
finance packages with `Float` or `Long_Float`. Errors are result values.
See the [Ada guide](../docs/ada.md) for the complete API and build instructions.

| C header function | Ada call |
| --- | --- |
| `finite_error_kind_name` | `C_Status.Error_Kind_Name (Code)` |
| `finite_status_name` | `C_Status.Status_Name (Status)` |
| `finite_loan_summary` | `Whole_Task.Loan_Summary` |
| `finite_loan_compare` | `Whole_Task.Loan_Compare` |
| `finite_extra_payment_effect` | `Whole_Task.Extra_Payment_Effect` |
| `finite_savings_goal` | `Whole_Task.Savings_Goal` |
| `finite_lp_solve` | `Simplex.From_Float`, `Simplex.Solve`, `Simplex.To_Float` |
| `finite_lp_solve_exact` | `Simplex.Solve` |
| `finite_lp_solve_steps` | `Simplex.Solve` with `On_Step` |

`Whole_Task` takes nominal annual percent rates, frequencies of 1, 2, 3, 4, 6,
12, 26 or 52, and counts from 1 through 10000. Its records contain the individual
results and `Err`. `Loan_Summary` also returns an iterable schedule and the last
payment date. Money stays in the caller's currency without rounding.

`Simplex.Solve` accepts exact fractions. For floating inputs, convert each
coefficient with `From_Float`, check its error, solve, and convert the result
with `To_Float`. `On_Step` receives the exact tableau at each step.

`C_Status` accepts `Interfaces.Integer_32`. `Error_Kind_Name` decodes the low
byte; `Status_Name` takes a plain status. Unknown values return `"unknown"`.
These helpers are for C status interoperability; native Ada errors use `Message`.

Build and run the replay and edge tests:

```sh
gprbuild -j2 -P ada/tests/ricemath_tests.gpr
(cd ada/tests && ../../target/ada/tests/test_runner)
```

`whole_task_checks.adb` replays the generated `tests/fixtures/whole_task.tsv`;
`simplex_checks.adb` already replays `tests/data/simplex_cases.tsv`, including
infeasible and unbounded cases and the step callback.
