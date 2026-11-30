# C library

The C library `capi/` is a thin layer over the Rust crate. It has no formula of its
own: each successful result has the bits of the corresponding Rust result for the
same inputs and precision. The library is not published.

## Build and link

Build from the repository root with Cargo and a C toolchain:

```sh
cargo build --release -p ricemath-finite-math-capi
```

Include `ricemath_finite_math.h` in your C99 program. On Linux, link `prog.c`
with the static library (the default output program is `a.out`):

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm
./a.out
```

Or link with the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_finite_math_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

The C library uses `std` for the thread error record and panic boundary. A `no_std`
build of the C library for microcontrollers is not made yet.

## Names, arguments and results

The name is `rm_finite_<function>` for f64 and ends in `_f32` for f32.
Arguments follow the Rust function's order, with slices represented by pointers
and dimensions or a count. A scalar result becomes a final `out` pointer. Array
functions keep their output and work arguments in the order shown below; in
particular, `determinant` takes `work` before `out`.
All 42 functions below return an `int32_t` status, not the mathematical result.
The table describes both precisions: `T` means `double` for the listed name,
`float` for its `_f32` form. `period` means `rm_finite_period` or
`rm_finite_period_f32`, respectively. Include the header for the exact prototypes.

| Rust module | C function (append `_f32` for f32) | Arguments in C order |
|---|---|---|
| `tvm` | `rm_finite_fv` | `T rate, T nper, T pmt, T pv, int32_t when, T *out` |
| `tvm` | `rm_finite_pv` | `T rate, T nper, T pmt, T fv, int32_t when, T *out` |
| `tvm` | `rm_finite_pmt` | `T rate, T nper, T pv, T fv, int32_t when, T *out` |
| `periods_rate` | `rm_finite_nper` | `T rate, T pmt, T pv, T fv, int32_t when, T *out` |
| `periods_rate` | `rm_finite_rate` | `T nper, T pmt, T pv, T fv, int32_t when, T *out` |
| `payment_parts` | `rm_finite_ipmt` | `T rate, uint32_t per, T nper, T pv, T fv, int32_t when, T *out` |
| `payment_parts` | `rm_finite_ppmt` | `T rate, uint32_t per, T nper, T pv, T fv, int32_t when, T *out` |
| `interest` | `rm_finite_simple_interest` | `T principal, T rate, T time, T *out` |
| `interest` | `rm_finite_compound_amount` | `T principal, T annual_rate, uint32_t periods_per_year, T years, T *out` |
| `interest` | `rm_finite_continuous_amount` | `T principal, T annual_rate, T years, T *out` |
| `interest` | `rm_finite_effective_rate` | `T nominal_rate, uint32_t periods_per_year, T *out` |
| `interest` | `rm_finite_nominal_rate` | `T effective_rate, uint32_t periods_per_year, T *out` |
| `interest` | `rm_finite_time_to_multiple` | `T rate, T multiple, T *out` |
| `annuity` | `rm_finite_annuity_pv` | `T rate, T nper, T payment, int32_t when, T *out` |
| `annuity` | `rm_finite_annuity_fv` | `T rate, T nper, T payment, int32_t when, T *out` |
| `annuity` | `rm_finite_growing_annuity_pv` | `T rate, T growth, T nper, T payment, T *out` |
| `annuity` | `rm_finite_perpetuity` | `T rate, T payment, int32_t when, T *out` |
| `annuity` | `rm_finite_growing_perpetuity` | `T rate, T growth, T payment, T *out` |
| `annuity` | `rm_finite_sinking_fund_payment` | `T rate, T nper, T future_value, int32_t when, T *out` |
| `depreciation` | `rm_finite_straight_line` | `T cost, T salvage, uint32_t life, T *out` |
| `depreciation` | `rm_finite_declining_balance` | `T cost, T salvage, uint32_t life, uint32_t period, T *out` |
| `depreciation` | `rm_finite_double_declining_balance` | `T cost, T salvage, uint32_t life, uint32_t period, T *out` |
| `depreciation` | `rm_finite_sum_of_years_digits` | `T cost, T salvage, uint32_t life, uint32_t period, T *out` |
| `amortization` | `rm_finite_balance_after` | `T rate, uint32_t nper, T principal, uint32_t k, T *out` |
| `amortization` | `rm_finite_total_interest` | `T rate, uint32_t nper, T principal, T *out` |
| `amortization` | `rm_finite_total_paid` | `T rate, uint32_t nper, T principal, T *out` |
| `cash_flows` | `rm_finite_npv` | `T rate, const T *values, size_t count, T *out` |
| `cash_flows` | `rm_finite_irr` | `const T *values, size_t count, T *out` |
| `cash_flows` | `rm_finite_mirr` | `const T *values, size_t count, T finance_rate, T reinvest_rate, T *out` |
| `matrix` | `rm_finite_add` | `size_t rows, size_t cols, const T *a, const T *b, T *out` |
| `matrix` | `rm_finite_multiply` | `size_t m, size_t k, size_t p, const T *a, const T *b, T *out` |
| `matrix` | `rm_finite_power` | `size_t n, const T *a, uint32_t e, T *out, T *work` |
| `linsys` | `rm_finite_determinant` | `size_t n, const T *a, T *work, T *out` |
| `linsys` | `rm_finite_solve` | `size_t n, const T *a, const T *b, T *x, T *work` |
| `linsys` | `rm_finite_inverse` | `size_t n, const T *a, T *out, T *work` |
| `markov` | `rm_finite_is_row_stochastic` | `size_t n, const T *p, T tol, int32_t *out` |
| `markov` | `rm_finite_distribution_after` | `size_t n, const T *p, const T *start, uint32_t steps, T *out, T *work` |
| `markov` | `rm_finite_stationary_distribution` | `size_t n, const T *p, T *out, T *work` |
| `absorbing` | `rm_finite_fundamental_matrix` | `size_t t, const T *q, T *out, T *work` |
| `absorbing` | `rm_finite_expected_steps` | `size_t t, const T *q, T *out, T *work` |
| `absorbing` | `rm_finite_absorption_probabilities` | `size_t t, size_t a, const T *q, const T *r, T *out, T *work` |
| `amortization` | `rm_finite_schedule` | `T rate, uint32_t nper, T principal, period *out` |

`size_t` is used for array dimensions and counts. `uint32_t` is used for integer
periods, lifetimes, exponents and step counts. Time-value `nper` is a `T`, while
loan `nper` is a `uint32_t`. `is_row_stochastic` writes an `int32_t`: 1 for true,
0 for false. A false result is still a successful call.

Payment timing uses these `int32_t` codes. Any other code is invalid input.

| Code | Constant | Meaning |
|---:|---|---|
| 0 | `RM_FINITE_WHEN_END` | Payment at the end of each period |
| 1 | `RM_FINITE_WHEN_BEGIN` | Payment at the start of each period |

Time-value cash flows follow the Rust sign rule: money paid and money received
have opposite signs. For example, a positive loan principal gives a negative
payment. Annuities use positive amounts. Inputs obey the Rust function's rules:
float inputs must be finite, and rates must be in the function's domain.

## Status and output rules

| Code | Constant | `rm_finite_status_name` | Meaning |
|---:|---|---|---|
| 0 | `RM_FINITE_OK` | `ok` | Success |
| 1 | `RM_FINITE_INVALID_INPUT` | `invalid_input` | An input is outside its domain |
| 2 | `RM_FINITE_LENGTH_MISMATCH` | `length_mismatch` | Wrong array length (not given by this version) |
| 3 | `RM_FINITE_SINGULAR` | `singular` | Singular matrix |
| 4 | `RM_FINITE_NO_VALUE` | `no_value` | No finite value |
| 5 | `RM_FINITE_NO_SOLUTION` | `no_solution` | No solution found |
| 6 | `RM_FINITE_NULL_POINTER` | `null_pointer` | A required pointer is null |
| 7 | `RM_FINITE_PANIC` | `panic` | The Rust call panicked |
| 8 | `RM_FINITE_UNKNOWN_ERROR` | `unknown_error` | An unrecognized Rust error |

Status 0 writes the result. Any other status leaves a scalar output unchanged;
output and work arrays have unspecified contents after failure. A schedule
writes `nper` records in period order. Each record has `number` (starting at 1),
`payment`, `interest`, `principal` and `balance`. Its last payment closes the
balance exactly. The f64 record has `double` fields; the f32 record has `float`
fields, with `number` a `uint32_t` in both.

A null pointer is rejected with status 6, including for a zero-length array.
A non-null pointer must be aligned and valid for the stated number of elements
in one allocation, with writable output and work storage. Initialize numeric
output and work arrays before the call (zero initialization is sufficient).
An output or work array must not overlap another array or scalar output of the
call. Input arrays may share read-only storage. These storage requirements are
the caller's responsibility; a non-null pointer does not prove valid storage.

## Array lengths

Lengths below count elements, not bytes, and apply to both precisions. Matrices
use row order. The dimensions give the lengths, so `RM_FINITE_LENGTH_MISMATCH`
is not given by this version. There is no separate array-length argument for
matrix functions: the caller must provide the required storage. Dimension
arithmetic overflow or an excessive byte length gives invalid input.
The 12 matrix and Markov functions, three cash-flow functions and schedule need:

| C function | Input lengths | Output lengths | Work length |
|---|---|---|---|
| `rm_finite_npv` | `values`: `count` (at least 1) | `out`: 1 | None |
| `rm_finite_irr` | `values`: `count` (at least 2) | `out`: 1 | None |
| `rm_finite_mirr` | `values`: `count` (at least 2) | `out`: 1 | None |
| `rm_finite_add` | `a`, `b`: `rows * cols` | `out`: `rows * cols` | None |
| `rm_finite_multiply` | `a`: `m * k`; `b`: `k * p` | `out`: `m * p` | None |
| `rm_finite_power` | `a`: `n * n` | `out`: `n * n` | `2 * n * n` |
| `rm_finite_determinant` | `a`: `n * n` | `out`: 1 | `n * n` |
| `rm_finite_solve` | `a`: `n * n`; `b`: `n` | `x`: `n` | `n * n` |
| `rm_finite_inverse` | `a`: `n * n` | `out`: `n * n` | `n * n` |
| `rm_finite_is_row_stochastic` | `p`: `n * n` | `out`: 1 (`int32_t`) | None |
| `rm_finite_distribution_after` | `p`: `n * n`; `start`: `n` | `out`: `n` | `n` |
| `rm_finite_stationary_distribution` | `p`: `n * n` | `out`: `n` | `2 * n * n + n` |
| `rm_finite_fundamental_matrix` | `q`: `t * t` | `out`: `t * t` | `2 * t * t` |
| `rm_finite_expected_steps` | `q`: `t * t` | `out`: `t` | `2 * t * t + t` |
| `rm_finite_absorption_probabilities` | `q`: `t * t`; `r`: `t * a` | `out`: `t * a` | `3 * t * t` |
| `rm_finite_schedule` | No arrays | `out`: `nper` period records | None |

For absorbing chains, `t` is the number of transient states and `a` is the number
of absorbing states; `q` and `r` are the blocks of the canonical transition matrix.

## Error record, panics and threads

`int32_t rm_finite_last_error(rm_finite_error *out)` copies the record of the
last mathematical call of the calling thread. It returns 0 on a successful copy,
or 6 for a null `out`, without changing the record. Read it before the next
mathematical call. A successful mathematical call resets the record to zero.

| `rm_finite_error` field | Type | Content |
|---|---|---|
| `expected` | `uint64_t` | Expected length for a length mismatch, otherwise 0 |
| `found` | `uint64_t` | Found length for a length mismatch, otherwise 0 |
| `status` | `int32_t` | Status of the last mathematical call |
| `name` | `char[28]` | Argument name, cut at 27 bytes and nul-terminated |
| `reason` | `char[80]` | Reason, cut at 79 bytes and nul-terminated |

Unused fields are zero. Invalid input fills `name` and `reason`; no value and
no solution fill `reason`; a null pointer fills `name`. Length mismatch would
fill `name`, `expected` and `found`. Truncation is by bytes, not characters.

`const char *rm_finite_status_name(int32_t status)` returns the name in the status
table, or `unknown` for an unrecognized code. `const char *rm_finite_version(void)`
returns the Rust crate's version. Both return static nul-terminated strings;
do not free them. Neither query changes the calling thread's error record.

The boundary catches unwinding Rust panics and returns status 7; no Rust unwind
crosses into C. An aborting panic or invalid pointer access cannot be recovered
by this mechanism. Output and work arrays remain unspecified after a panic.
Each thread has its own error record; no mutable library state is shared between
threads. Callers must synchronize their own arrays if shared between threads.

## Example

The C99 program [capi/examples/example.c](../capi/examples/example.c) demonstrates
a monthly loan payment, an f32 future value, an internal rate of return, each
period of a loan, a stationary distribution and an invalid-rate error.
The gate compiles and runs it with both the static and shared libraries and
compares their output with the block below.

<!-- expected output of capi/examples/example.c -->
```text
pmt: -91073.64324602428
fv_f32: 15692.9
irr: 0.280948421159961
period 1: 340.022111481469 10 330.022111481469 669.977888518531
period 2: 340.022111481469 6.69977888518531 333.322332596284 336.655555922247
period 3: 340.022111481469 3.36655555922247 336.655555922247 0
stationary_distribution: 0.833333333333333 0.166666666666667
fv error: 1 invalid_input rate: must be finite and greater than -1
```
