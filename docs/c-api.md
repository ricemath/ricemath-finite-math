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

The C library uses `std` for the panic boundary. A `no_std`
build of the C library for microcontrollers is not made yet.

## Names, arguments and results

The name is `rm_finite_<function>` for f64 and ends in `_f32` for f32.
Arguments follow the Rust function's order, with slices represented by pointers
and dimensions or a count. A scalar result becomes an `out` pointer. Array
functions keep their output and work arguments in the order shown below; in
particular, `determinant` takes `work` before `out`.
All 42 functions below return an `int32_t` status, not the mathematical result.
Both precisions append `rm_finite_error_detail *detail` after the listed arguments.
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
| `cash_flows` | `rm_finite_npv` | `T rate, const T *values, size_t count, T *out` |
| `cash_flows` | `rm_finite_irr` | `const T *values, size_t count, T *out` |
| `cash_flows` | `rm_finite_mirr` | `const T *values, size_t count, T finance_rate, T reinvest_rate, T *out` |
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
| `amortization` | `rm_finite_schedule` | `T rate, uint32_t nper, T principal, period *out` |
| `amortization` | `rm_finite_balance_after` | `T rate, uint32_t nper, T principal, uint32_t k, T *out` |
| `amortization` | `rm_finite_total_interest` | `T rate, uint32_t nper, T principal, T *out` |
| `amortization` | `rm_finite_total_paid` | `T rate, uint32_t nper, T principal, T *out` |
| `depreciation` | `rm_finite_straight_line` | `T cost, T salvage, uint32_t life, T *out` |
| `depreciation` | `rm_finite_declining_balance` | `T cost, T salvage, uint32_t life, uint32_t period, T *out` |
| `depreciation` | `rm_finite_double_declining_balance` | `T cost, T salvage, uint32_t life, uint32_t period, T *out` |
| `depreciation` | `rm_finite_sum_of_years_digits` | `T cost, T salvage, uint32_t life, uint32_t period, T *out` |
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

A null required pointer is rejected with kind 6 and its argument position, including for a zero-length array.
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

## Error codes, panics and threads

Each computing function returns an `int32_t` that carries the error kind and
argument position. Details are written to caller storage in the same call;
the library stores no error.

- 0 is ok. Any other code is `kind + 256 * (position + 1)`.
- `kind` is the status number of the table above (1 to 8).
- `position` is the 0-based place of the argument among all C arguments of the
  function, output pointers included. When no argument applies, the position
  part is 0 and the code is the kind alone (singular, no value, no solution,
  panic, unknown error).
- A null pointer gives `6 + 256 * (position + 1)`; the null checks keep their order.
- There is no alias: the name that the core error (or the null or boundary check)
  gives is looked up in the argument list of the function. A name with no match
  gives position part 0.

Examples: `rm_finite_fv(-1, ...)` returns 257 (kind 1, `rate` is argument 0);
`rm_finite_fv` with `when` 9 returns 1281; with a null `out` it returns 1542;
`rm_finite_npv` with a null `values` returns 518; `rm_finite_solve` with a
singular matrix returns 3.

| Functions | Argument list (position 0, 1, 2, ...) |
|---|---|
| `rm_finite_fv`, `_pv`, `_pmt`, `_nper`, `_rate`, `_annuity_pv`, `_annuity_fv`, `_perpetuity`, `_sinking_fund_payment` | The named arguments in header order, then `when`, then `out` |
| `rm_finite_ipmt`, `rm_finite_ppmt` | `rate`, `per`, `nper`, `pv`, `fv`, `when`, `out` |
| Scalar functions without `when` (interest, depreciation, amortization scalars, growing annuity and perpetuity) | The named arguments in header order, then `out` |
| `rm_finite_npv` | `rate`, `values`, `count`, `out` |
| `rm_finite_irr` | `values`, `count`, `out` |
| `rm_finite_mirr` | `values`, `count`, `finance_rate`, `reinvest_rate`, `out` |
| Matrix, linear, Markov and absorbing functions | The header arguments before `detail`, for example `rm_finite_add`: `rows`, `cols`, `a`, `b`, `out` |
| `rm_finite_schedule` | `rate`, `nper`, `principal`, `out` |

Each argument list above is followed by `detail`, which is optional and never
contributes a null-pointer error.

To decode a code on any thread, call `int32_t rm_finite_error_kind(int32_t code)`
(`code & 255`), `const char *rm_finite_error_kind_name(int32_t code)` (the static
name of the kind, the same texts as `rm_finite_status_name`, else `unknown`) and
compute the position as `(code >> 8) - 1` when `code >= 256`. A code can pass
from one thread to another, so .NET async code and Java virtual threads cannot
read the wrong error.

The reason text is in the detail struct; the code alone carries kind and position.
The detail struct also has fields for `expected` and `found` counts.
The C boundary makes every array length itself, so a length mismatch does not
occur.

`const char *rm_finite_status_name(int32_t status)` returns the name in the status
table, or `unknown` for an unrecognized code. `const char *rm_finite_version(void)`
returns the Rust crate's version. Both return static nul-terminated strings;
do not free them.

The boundary catches unwinding Rust panics and returns status 7; no Rust unwind
crosses into C. An aborting panic or invalid pointer access cannot be recovered
by this mechanism. Output and work arrays remain unspecified after a panic.
The library has no state, so no mutable library state is shared between
threads. Callers must synchronize their own arrays if shared between threads.

## Error details

All 84 fallible functions take `rm_finite_error_detail *detail` last. Null is
allowed and never causes a null-pointer error. The four functions without this
argument are `rm_finite_error_kind`, `rm_finite_error_kind_name`,
`rm_finite_status_name` and `rm_finite_version`.

```c
typedef struct rm_finite_error_detail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} rm_finite_error_detail;
```

The size is 208 bytes. Offsets in bytes are:

| Member | Offset |
|---|---:|
| `code` | 0 |
| `set` | 4 |
| `expected` | 8 |
| `found` | 16 |
| `index` | 24 |
| `expected_value` | 32 |
| `found_value` | 40 |
| `field` | 48 |
| `reason` | 80 |

`code` is the full return code. A numeric detail is valid only when its bit in
`set` is set; otherwise its value is zero. The bits are:

| Constant | Bit value | Valid member |
|---|---:|---|
| `RM_FINITE_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_FINITE_DETAIL_FOUND` | 2 | `found` |
| `RM_FINITE_DETAIL_INDEX` | 4 | `index` |
| `RM_FINITE_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_FINITE_DETAIL_FOUND_VALUE` | 16 | `found_value` |

`field` and `reason` are nul-terminated UTF-8 strings. Text that exceeds a field
is truncated at a character boundary, leaving room for the terminator. The code
identifies the C argument position; `field` gives the name from the core error,
the argument name for a null pointer, or `when` for an invalid timing code.
A core name absent from the C argument list has no position part in the code.

| Error | Details supplied beyond `code` |
|---|---|
| `InvalidInput` | `field` and `reason` |
| `NoValue`, `NoSolution` | `reason` |
| `Singular` | None |
| `LengthMismatch` | `field`, `expected` and `found`, with their bits set |
| Null pointer | Argument name in `field`; `reason` is `the pointer is null` |
| Panic | `reason` is `the library had an internal error` |

`LengthMismatch` does not occur through C: the C layer makes each array length
from the dimensions (or count). Index and value bits are reserved for future
errors and are currently unset.

For every outcome with non-null `detail`, the library writes the whole struct
once and never reads its previous contents. Success writes all zero bytes,
clearing any previous failure. The caller need not initialize the struct.
Supply aligned, writable storage for one struct, with no overlap with another
argument. Use one struct per call in progress, including concurrent calls;
the library stores no error state and does not check overlap.

## Example

The C99 program [capi/examples/example.c](../capi/examples/example.c) demonstrates
a monthly loan payment, an f32 future value, an internal rate of return, each
period of a loan, a stationary distribution and an invalid-rate error code.
The gate compiles and runs it with both the static and shared libraries and
compares their output with the block below.

<!-- expected output of capi/examples/example.c -->
```text
pmt: -1073.64324602428
fv_f32: 15692.9
irr: 0.280948421159961
period 1: 340.022111481469 10 330.022111481469 669.977888518531
period 2: 340.022111481469 6.69977888518531 333.322332596284 336.655555922247
period 3: 340.022111481469 3.36655555922247 336.655555922247 0
stationary_distribution: 0.833333333333333 0.166666666666667
fv error: code 257 kind invalid_input position 0
fv detail: rate: must be finite and greater than -1
```
