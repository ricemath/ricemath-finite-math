# pyrmathfinitemath

`pyrmathfinitemath` calculates finite math in Python: loans, cash flows, annuities, depreciation, matrices and Markov chains.
It is for Python users in finance, business and mathematics courses.
It uses the standard finite math formulas.
The sign rule and the `when` rule for payments agree with `numpy-financial`.
Money that you receive is positive, and money that you pay is negative.

## Install

```sh
pip install pyrmathfinitemath
```

- The package needs Python 3.11 or newer.
- Wheels are built for Linux x86_64 and aarch64, with glibc (manylinux) or musl (musllinux).
- Wheels are also built for macOS x86_64 and arm64, and for Windows x86_64.
- A wheel has no runtime dependency.

See also [Install](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/python-install.md),
[Wheels](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/python-wheels.md) and
[Python notes](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/python-notes.md).

For a build from source, see the [Python guide](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/python.md).

## Example

This example calculates a monthly loan payment, a net present value and an internal rate of return.

```python
import pyrmathfinitemath as fm

payment = fm.pmt(0.05 / 12, 360, 200000, 0)
print(f"monthly payment: {payment:.2f}")
print(f"net present value: {fm.npv(0.08, [-100, 39, 59, 55, 20]):.2f}")
print(f"internal rate of return: {fm.irr([-100, 39, 59, 55, 20]):.4f}")
```

Output:

```text
monthly payment: -1073.64
net present value: 45.06
internal rate of return: 0.2809
```

## What you can calculate

Each calculation function in the first six groups uses `f64` numbers.
Each of them also has an `f32` form with the suffix `_f32`, for example `fv_f32`.

| Group | Functions |
|---|---|
| Time value of money | `fv`, `pv`, `pmt`, `nper`, `rate`, `ipmt`, `ppmt` |
| Interest and rates | `simple_interest`, `compound_amount`, `continuous_amount`, `effective_rate`, `nominal_rate`, `time_to_multiple` |
| Annuities and perpetuities | `annuity_pv`, `annuity_fv`, `growing_annuity_pv`, `perpetuity`, `growing_perpetuity`, `sinking_fund_payment` |
| Depreciation | `straight_line`, `declining_balance`, `double_declining_balance`, `sum_of_years_digits` |
| Amortization and cash flows | `balance_after`, `total_interest`, `total_paid`, `schedule`, `npv`, `irr`, `mirr` |
| Matrices and Markov chains | `add`, `multiply`, `power`, `determinant`, `solve`, `inverse`, `is_row_stochastic`, `distribution_after`, `stationary_distribution`, `fundamental_matrix`, `expected_steps`, `absorption_probabilities` |
| Buffer functions (compiled module) | `simple_interest_batch`, `straight_line_batch`, `multiply_into`, `power_into`, `distribution_after_into`, their `_f32` forms, and `batch_kernel` |

- Set the time of each payment with `When.END` (the default) or `When.BEGIN`.
- `schedule` returns a list of `Period` objects.
- A `Period` has `number`, `payment`, `interest`, `principal` and `balance`.
- Give a matrix as a flat sequence in row order.

## Errors and number types

A calculation that fails raises a subclass of `FiniteMathError`.
Each error has `status`, `status_name`, `name` (the argument) and `reason`.

| Exception | Status | Meaning |
|---|---|---|
| `InvalidInputError` | 1 | An input is not in its permitted range. |
| `LengthMismatchError` | 2 | A sequence has the wrong length. This error also has `expected` and `found`. |
| `SingularError` | 3 | A matrix is singular. |
| `NoValueError` | 4 | The formula has no finite result. |
| `NoSolutionError` | 5 | The solver found no solution. |

`LibraryNotFoundError` is an `OSError`.
It occurs only without the compiled module, when the package cannot load the C library.
A wrong argument type or integer range can raise `TypeError`, `ValueError` or `OverflowError`.

- Give real numbers as `float` or `int`.
- Give counts, such as `life` or `periods_per_year`, as `int`.
- Results are Python `float` values, lists of them, `bool` or `Period` objects.
- An `_f32` function rounds its inputs to `f32`. It returns the result as a Python `float`.
- The package does not use a decimal money type, and it does not round to a currency unit.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation-report.json) covers 42 functions in `f64` and `f32`.
It has 3118 `f64` rows (348 error cases) and 3094 `f32` rows (395 error cases).
The reference is mpmath at 80 digits.
The largest error is 7.2 for `f64` and 11.66 for `f32`, both in `distribution_after`.
The unit is `eps * scale`, where `scale` is the condition scale of the case.
These values are maxima over the test cases, not limits for all inputs.

## Rust core

The package calls the Rust crate [ricemath-finite-math](https://crates.io/crates/ricemath-finite-math).

## Licence

`MIT OR Apache-2.0`
