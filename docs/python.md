# Python

## Install

```sh
pip install pyrmathfinitemath
```

The package needs Python 3.11 or newer. Wheels are built for these platforms:

- Linux x86_64 and aarch64, with glibc (manylinux) or musl (musllinux).
- macOS x86_64 and arm64.
- Windows x86_64.

A wheel has no runtime dependency.

To build from source, install a Rust toolchain and maturin. Then run this command
from the repository root:

```sh
cd python && maturin build --release --locked
```

Install the wheel with the command in [pyo3 package](#pyo3-package).

## Status

Parts 1 to 4 of the ctypes binding are done: scalar and cash-flow functions,
matrices and Markov chains, fixture replay, thread tests and a checked example.
The pyo3 package builds an abi3 wheel. The ctypes package has no wheel of its
own.

## Why ctypes

`pyrmathfinitemath` in `python/` uses only the Python standard library at run
time. Users need no compiler once the C shared library has been built for their
platform. The binding calls that library directly and has no formulas of its own.
The compiled pyo3 package is in `python/pyo3/`.

## Setup

From the repository root, build the C library with Cargo:

```sh
cargo build --release -p ricemath-finite-math-capi
PYTHONPATH=python python3 python/examples/example.py
```

Set `PYTHONPATH=python` to import the source package. The default library path is
`target/release/libricemath_finite_math_capi.so` relative to the repository; the
loader uses `.dylib` on macOS and `ricemath_finite_math_capi.dll` on Windows.
To select another built library, set `RICEMATH_FINITE_MATH_LIB` to its path:

```sh
PYTHONPATH=python RICEMATH_FINITE_MATH_LIB=/path/to/libricemath_finite_math_capi.so python3 python/examples/example.py
```

The environment variable selects the library; it does not add the Python package
to the import path. Tests require pytest and lint checks require ruff, but neither
is a runtime dependency.

## API

Each function has an f64 form and an `_f32` twin. Python floats hold the results;
f32 calls round inputs to f32 and widen results exactly back to Python floats.
The table lists Python input arguments; the wrapper owns the C output and work
buffers and the final error-detail struct. See [the C API](c-api.md) for C
prototypes and [the type declarations](../python/pyrmathfinitemath/__init__.pyi)
for Python signatures.

| Python f64 | Python f32 | C f64 / f32 | Python inputs |
|---|---|---|---|
| `fv` | `fv_f32` | `rm_finite_fv` / `rm_finite_fv_f32` | `rate, nper, pmt, pv, when=When.END` |
| `pv` | `pv_f32` | `rm_finite_pv` / `rm_finite_pv_f32` | `rate, nper, pmt, fv, when=When.END` |
| `pmt` | `pmt_f32` | `rm_finite_pmt` / `rm_finite_pmt_f32` | `rate, nper, pv, fv, when=When.END` |
| `nper` | `nper_f32` | `rm_finite_nper` / `rm_finite_nper_f32` | `rate, pmt, pv, fv, when=When.END` |
| `rate` | `rate_f32` | `rm_finite_rate` / `rm_finite_rate_f32` | `nper, pmt, pv, fv, when=When.END` |
| `ipmt` | `ipmt_f32` | `rm_finite_ipmt` / `rm_finite_ipmt_f32` | `rate, per, nper, pv, fv, when=When.END` |
| `ppmt` | `ppmt_f32` | `rm_finite_ppmt` / `rm_finite_ppmt_f32` | `rate, per, nper, pv, fv, when=When.END` |
| `simple_interest` | `simple_interest_f32` | `rm_finite_simple_interest` / `rm_finite_simple_interest_f32` | `principal, rate, time` |
| `compound_amount` | `compound_amount_f32` | `rm_finite_compound_amount` / `rm_finite_compound_amount_f32` | `principal, annual_rate, periods_per_year, years` |
| `continuous_amount` | `continuous_amount_f32` | `rm_finite_continuous_amount` / `rm_finite_continuous_amount_f32` | `principal, annual_rate, years` |
| `effective_rate` | `effective_rate_f32` | `rm_finite_effective_rate` / `rm_finite_effective_rate_f32` | `nominal_rate, periods_per_year` |
| `nominal_rate` | `nominal_rate_f32` | `rm_finite_nominal_rate` / `rm_finite_nominal_rate_f32` | `effective_rate, periods_per_year` |
| `time_to_multiple` | `time_to_multiple_f32` | `rm_finite_time_to_multiple` / `rm_finite_time_to_multiple_f32` | `rate, multiple` |
| `annuity_pv` | `annuity_pv_f32` | `rm_finite_annuity_pv` / `rm_finite_annuity_pv_f32` | `rate, nper, payment, when=When.END` |
| `annuity_fv` | `annuity_fv_f32` | `rm_finite_annuity_fv` / `rm_finite_annuity_fv_f32` | `rate, nper, payment, when=When.END` |
| `growing_annuity_pv` | `growing_annuity_pv_f32` | `rm_finite_growing_annuity_pv` / `rm_finite_growing_annuity_pv_f32` | `rate, growth, nper, payment` |
| `perpetuity` | `perpetuity_f32` | `rm_finite_perpetuity` / `rm_finite_perpetuity_f32` | `rate, payment, when=When.END` |
| `growing_perpetuity` | `growing_perpetuity_f32` | `rm_finite_growing_perpetuity` / `rm_finite_growing_perpetuity_f32` | `rate, growth, payment` |
| `sinking_fund_payment` | `sinking_fund_payment_f32` | `rm_finite_sinking_fund_payment` / `rm_finite_sinking_fund_payment_f32` | `rate, nper, future_value, when=When.END` |
| `straight_line` | `straight_line_f32` | `rm_finite_straight_line` / `rm_finite_straight_line_f32` | `cost, salvage, life` |
| `declining_balance` | `declining_balance_f32` | `rm_finite_declining_balance` / `rm_finite_declining_balance_f32` | `cost, salvage, life, period` |
| `double_declining_balance` | `double_declining_balance_f32` | `rm_finite_double_declining_balance` / `rm_finite_double_declining_balance_f32` | `cost, salvage, life, period` |
| `sum_of_years_digits` | `sum_of_years_digits_f32` | `rm_finite_sum_of_years_digits` / `rm_finite_sum_of_years_digits_f32` | `cost, salvage, life, period` |
| `balance_after` | `balance_after_f32` | `rm_finite_balance_after` / `rm_finite_balance_after_f32` | `rate, nper, principal, k` |
| `total_interest` | `total_interest_f32` | `rm_finite_total_interest` / `rm_finite_total_interest_f32` | `rate, nper, principal` |
| `total_paid` | `total_paid_f32` | `rm_finite_total_paid` / `rm_finite_total_paid_f32` | `rate, nper, principal` |
| `schedule` | `schedule_f32` | `rm_finite_schedule` / `rm_finite_schedule_f32` | `rate, nper, principal` |
| `npv` | `npv_f32` | `rm_finite_npv` / `rm_finite_npv_f32` | `rate, values` |
| `irr` | `irr_f32` | `rm_finite_irr` / `rm_finite_irr_f32` | `values` |
| `mirr` | `mirr_f32` | `rm_finite_mirr` / `rm_finite_mirr_f32` | `values, finance_rate, reinvest_rate` |
| `npv_dated` | `npv_dated_f32` | `rm_finite_npv_dated` / `rm_finite_npv_dated_f32` | `rate, amounts, times` (a date is a `datetime.date` or a whole day number) |
| `irr_dated` | `irr_dated_f32` | `rm_finite_irr_dated` / `rm_finite_irr_dated_f32` | `amounts, times` (a date is a `datetime.date` or a whole day number) |
| `xnpv` | `xnpv_f32` | `rm_finite_xnpv` / `rm_finite_xnpv_f32` | `rate, amounts, dates` (a date is a `datetime.date` or a whole day number) |
| `xnpv_with` | `xnpv_with_f32` | `rm_finite_xnpv_with` / `rm_finite_xnpv_with_f32` | `rate, amounts, dates, year_days` (a date is a `datetime.date` or a whole day number) |
| `xirr` | `xirr_f32` | `rm_finite_xirr` / `rm_finite_xirr_f32` | `amounts, dates, guess=0.1` (a date is a `datetime.date` or a whole day number) |
| `xirr_all` | `xirr_all_f32` | `rm_finite_xirr_all` / `rm_finite_xirr_all_f32` | `amounts, dates, low, high` (a date is a `datetime.date` or a whole day number) |
| `xnpv_u` | `xnpv_u_f32` | `rm_finite_xnpv_u` / `rm_finite_xnpv_u_f32` | `rate, rate_std_dev, amounts, amount_std_devs, dates` (a date is a `datetime.date` or a whole day number) |
| `xirr_u` | `xirr_u_f32` | `rm_finite_xirr_u` / `rm_finite_xirr_u_f32` | `amounts, amount_std_devs, dates, guess=0.1` (a date is a `datetime.date` or a whole day number) |
| `add` | `add_f32` | `rm_finite_add` / `rm_finite_add_f32` | `rows, cols, a, b` |
| `multiply` | `multiply_f32` | `rm_finite_multiply` / `rm_finite_multiply_f32` | `m, k, p, a, b` |
| `power` | `power_f32` | `rm_finite_power` / `rm_finite_power_f32` | `n, a, e` |
| `determinant` | `determinant_f32` | `rm_finite_determinant` / `rm_finite_determinant_f32` | `n, a` |
| `solve` | `solve_f32` | `rm_finite_solve` / `rm_finite_solve_f32` | `n, a, b` |
| `inverse` | `inverse_f32` | `rm_finite_inverse` / `rm_finite_inverse_f32` | `n, a` |
| `is_row_stochastic` | `is_row_stochastic_f32` | `rm_finite_is_row_stochastic` / `rm_finite_is_row_stochastic_f32` | `n, p, tol` |
| `distribution_after` | `distribution_after_f32` | `rm_finite_distribution_after` / `rm_finite_distribution_after_f32` | `n, p, start, steps` |
| `stationary_distribution` | `stationary_distribution_f32` | `rm_finite_stationary_distribution` / `rm_finite_stationary_distribution_f32` | `n, p` |
| `fundamental_matrix` | `fundamental_matrix_f32` | `rm_finite_fundamental_matrix` / `rm_finite_fundamental_matrix_f32` | `t, q` |
| `expected_steps` | `expected_steps_f32` | `rm_finite_expected_steps` / `rm_finite_expected_steps_f32` | `t, q` |
| `absorption_probabilities` | `absorption_probabilities_f32` | `rm_finite_absorption_probabilities` / `rm_finite_absorption_probabilities_f32` | `t, a, q, r` |
| `lp_solve` | `lp_solve_exact`, `lp_solve_steps` | `rm_finite_lp_solve` / `rm_finite_lp_solve_exact` / `rm_finite_lp_solve_steps` | `sense, cost, a, relations, b` |

Linear programming names: `LpResult` is a named tuple with `status`, `x`, `objective`, `slack`, `dual` and `reduced_cost`. `MAXIMIZE`, `MINIMIZE`, `LE`, `EQ` and `GE` are the integer codes for sense and relation.

Other public names:

| Python name | Meaning / C counterpart |
|---|---|
| `When` | `IntEnum`: `END = 0` (default), `BEGIN = 1`; C `RM_FINITE_WHEN_END`, `RM_FINITE_WHEN_BEGIN`. |
| `Period` | Frozen dataclass: `number`, `payment`, `interest`, `principal`, `balance`; C `rm_finite_period` / `rm_finite_period_f32`. |
| `__version__` | Loaded C version string from `rm_finite_version`. |
| `LibraryNotFoundError` | `OSError` raised when the selected shared library cannot be loaded. |
| `FiniteMathError` | Base mathematical error: `status`, `status_name`, `name`, `reason`. |
| `InvalidInputError` | Kind 1, `invalid_input`; the four base fields. |
| `LengthMismatchError` | Kind 2, `length_mismatch`; base fields plus `expected` and `found`, from Python's length check. |
| `SingularError` | Kind 3, `singular`; the four base fields. |
| `NoValueError` | Kind 4, `no_value`; the four base fields. |
| `NoSolutionError` | Kind 5, `no_solution`; the four base fields. |

For mathematical errors, `status` is the decoded integer kind, `status_name` is
its C name, `name` is the argument identified by the code (or an empty string),
and `reason` is the explanation from that call's detail struct. No other error
class has `expected` or `found`. Invalid Python argument types, integer ranges
and timing values can also raise built-in `TypeError`, `ValueError` or
`OverflowError` before C is called.

`NearLimitWarning` is the `UserWarning` that a call with a measured input emits near a limit; see the later section on uncertain inputs.

### Bonds and day counts

Each name has an f64 form. The price, yield, duration, zero-coupon and day count factor functions also have an `_f32` twin.
Dates are `(year, month, day)` tuples. A bad input raises `InvalidInputError`.

| Name | What it gives |
|---|---|
| `bond_price`, `bond_price_f32` | `BondPrice` with dirty, accrued and clean price. |
| `bond_yield`, `bond_yield_f32` | The yield a year, from a dirty price. |
| `bond_duration`, `bond_duration_f32` | `BondDuration` with Macaulay, modified, convexity and the price change for 1 basis point. |
| `zero_coupon_price`, `zero_coupon_price_f32` | The price of a zero-coupon bond. |
| `zero_coupon_yield`, `zero_coupon_yield_f32` | The yield of a zero-coupon bond. |
| `day_count_factor`, `day_count_factor_f32` | `DayCountFactor` with the whole-number fraction and the factor. |
| `days_between` | The number of days between two dates. |
| `is_leap_year` | True for a leap year. |
| `Convention` | The day count rule: 30/360, Actual/360, Actual/365, Actual/Actual and others. |
| `BondPrice`, `BondDuration`, `DayCountFactor` | The result tuples. |

The whole-task functions have no `_f32` twin (the C library has none). They take plain numbers; a caller with measured inputs uses the `_u` functions of the loan functions, for example `total_interest_u`. Each gives a frozen record.

| Python | C | Python inputs | Record |
|---|---|---|---|
| `loan_summary` | `rm_finite_loan_summary` | `principal, rate_percent_per_year, payments_per_year, payments, first_payment` | `LoanSummary` |
| `loan_compare` | `rm_finite_loan_compare` | `a, b` (each a `LoanTerms`) | `LoanComparison` (with `LoanTerms` as input) |
| `extra_payment_effect` | `rm_finite_extra_payment_effect` | `principal, rate_percent_per_year, payments_per_year, payments, extra_payment` | `ExtraPaymentEffect` |
| `savings_goal` | `rm_finite_savings_goal` | `target, start_balance, rate_percent_per_year, deposits_per_year, deposits, when=When.END` | `SavingsGoal` |

The compiled module does not hold these functions yet; with it the package loads them over the C library.

## Arrays

Pass flat sequences in row order; results are new `list[float]` values.
Dimensions follow the C API:

- `add(rows, cols, a, b)` takes `rows * cols` entries in each input.
- `multiply(m, k, p, a, b)` takes `m * k` and `k * p` entries and returns `m * p`.
- Square matrix inputs have `n * n` entries. `solve` takes a right-hand side of
  length `n`; `distribution_after` takes a start vector of length `n`.
- `stationary_distribution`, `distribution_after`, `solve` and `expected_steps`
  return vectors; `determinant` returns a float and `is_row_stochastic` a bool.
- Absorbing chains use canonical form: `q` has `t * t` entries and `r` has
  `t * a` entries. `fundamental_matrix` returns `t * t`, `expected_steps` returns
  `t`, and `absorption_probabilities` returns `t * a` entries.

The wrapper checks exact input lengths and allocates its own work buffers.
It copies input sequences to C arrays without modifying the sequences.
`npv`, `irr` and `mirr` take a sequence of cash flows and return a float;
`schedule` returns a `list[Period]`, including the final zero balance.

## Threads

The C library has no shared mutable state and stores no error data.
A returned code carries `kind + 256 * (position + 1)` when an argument position
is present, or the kind alone otherwise. Positions start at zero. The code can
be decoded on any thread with `rm_finite_error_kind` and the function's argument
names. Each wrapper call creates its own caller-owned `rm_finite_error_detail`
struct and reads it after that call; no call uses stored error data. The reason
comes from that struct. Moving only a code to another thread preserves kind and
position, but supplies no reason.

ctypes releases the Python lock during each C call. Concurrent calls use disjoint
output, work and detail buffers. Callers should keep input sequences unchanged
while a wrapper copies them. `python/tests/test_threads.py` replays every fixture
row four times with eight workers and compares all result bits and error fields
with serial calls, under 20 seconds. It also checks decoding a code on a second
thread after that thread has made a different failing call.

## Equal bits

`python/tests/test_replay.py` reuses native Rust results for every generated
fixture row in f64 and f32. It compares all result bits (f32 widened exactly to
f64), error kinds and argument names through the public Python API, including
matrix results and amortization periods. No row is skipped. This proves that the
binding preserves the core results for those inputs; it does not imply decimal
currency rounding. The Rust fixture checks separately validate the mathematics
against independent oracle calculations.

## pyo3 package

The wheel `pyrmathfinitemath` uses the compiled module `pyrmathfinitemath._native_pyo3`.
`import pyrmathfinitemath` loads that module when it is present and exposes its names;
the ctypes layer stays in the package and is used only when the compiled module is
absent, for example with a self-built C library named by `RICEMATH_FINITE_MATH_LIB`
and `PYTHONPATH=python`. Both layers have the same public names, parameters and
error classes.

The Rust source of the compiled module lives in `python/pyo3/`. It has its own
`Cargo.lock` and is not in the Cargo workspace. Build the wheel from `python/`:

```sh
cd python && maturin build --offline --release
```

This produces an abi3 wheel for Python 3.11 and newer. Install the wheel with
`python3 -m pip install target/wheels/*.whl` (or use the output path reported by
maturin when `CARGO_TARGET_DIR` is set).

The mathematical functions have the same names, parameters and exception classes
as the ctypes package, including their `_f32` forms. Use this module's
`When.END` and `When.BEGIN` for timing arguments. `schedule` returns immutable
`Period` objects with the same fields. The extension calls the Rust core directly.

Buffer functions avoid constructing Python result lists. `simple_interest_batch`
and `straight_line_batch` (and their `_f32` twins) take three input buffers, an
output value buffer and an output status buffer. `multiply_into`, `power_into`
and `distribution_after_into` (and their `_f32` twins) write into caller buffers.
Use native buffer formats `d` for f64, `f` for f32, `I` for unsigned 32-bit life
values and `i` for signed 32-bit statuses. Buffers must be contiguous and output
buffers writable. NumPy arrays work through the buffer protocol; NumPy is not
needed. The standard library's `array.array` also supplies these buffers.
Batch status zero means success; error lanes hold NaN and the error status kind.
`batch_kernel()` reports the selected kernel.

`python/pyo3/tests/test_replay.py` replays every native fixture result in f64 and
f32 through this package. Status, error input name and every result bit must
match, including matrix and schedule outputs. It also replays simple-interest
and straight-line rows as batch lanes. The reference environment variable
`RICEMATH_FINITE_MATH_RESULTS` is required; a missing reference fails the tests.

Run `python/pyo3/bench/overhead.py` with both packages importable and the C library
built. It reports nanoseconds per call, using the median of five repeats:

| function | ctypes ns/call | pyo3 ns/call | ratio |
| --- | ---: | ---: | ---: |
| fv | 8472.455 | 204.114 | 41.508 |
| npv | 4139.351 | 431.681 | 9.589 |
| multiply (4 x 4) | 19000.320 | 1313.546 | 14.465 |
| simple_interest_batch (per lane) | 98.641 | 9.120 | 10.816 |

Machine: x86_64, Python 3.12.3, x86-64-v3 avx2

The batch row compares a Python loop of pyo3 `simple_interest` calls (left)
with one pyo3 batch call over 10 000 lanes (right), both normalized per lane.
The ratio is left divided by right. The numbers vary per machine and the gate
does not compare them. `--quick` uses fewer calls for the output smoke test.

## Uncertain inputs

The plain call above stays the same. A function also takes a measured number in place of a
plain one: any object with numeric `nominal` and `std_dev` attributes, for example from an
uncertainty package. The library does not import or require such a package.

```python
import pyrmathfinitemath as fm

plain = fm.fv(0.05, 10, -100, -1000)  # a plain call: a float
measured = fm.fv(rate, 10, -100, -1000)  # rate is a measured number
```

The two calls side by side: the plain call does not change. It keeps its signature, its
result bits and its error messages. The library looks at `nominal` and `std_dev` only after
the plain path rejects an argument. The measured result has the same nominal bits as the
plain call and is built with the caller's own operators as
`value + sum(g[i] * (x[i] - x[i].nominal))`, so a correlation between inputs is kept across
calls. If the inputs expose `covariance(other)`, the library passes the matching correlation
matrix to the C `_propagate` function. A std_dev or nominal that is out of range raises
`InvalidInputError` naming `std_dev of <input>` or the input. A result near a limit emits
`NearLimitWarning` (a `UserWarning`) naming the input. Integer inputs and `when` are exact.
Arrays (`npv`, `irr`, `mirr`, matrix functions) raise `TypeError` for a measured number.

## Example

[python/examples/example.py](../python/examples/example.py) makes the same
computations as the C example: a monthly loan payment, f32 future value, internal
rate of return, three amortization periods, stationary distribution and an
invalid-rate error. Run it with the Setup command above.
`python/tests/test_example.py` executes it and compares stdout exactly with this
block. The error line reports the decoded kind, its name, argument and reason.

<!-- expected output of python/examples/example.py -->
```text
pmt: -1073.64324602428
fv_f32: 15692.9
irr: 0.280948421159961
period 1: 340.022111481469 10 330.022111481469 669.977888518531
period 2: 340.022111481469 6.69977888518531 333.322332596284 336.655555922247
period 3: 340.022111481469 3.36655555922247 336.655555922247 0
stationary_distribution: 0.833333333333333 0.166666666666667
fv error: 1 invalid_input rate: must be finite and greater than -1
```
