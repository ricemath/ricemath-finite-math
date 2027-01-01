# C library

Include `ricemath_finite_math.h` and link the C library. See the
[C API page](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md)
for installation, functions and error handling.

## Number types

The plain functions use `double`. Names ending in `_f32` take and return
`float` through caller-owned outputs. The existing float calculations keep their
native precision and behavior. For example:

```c
float small;
rm_finite_simple_interest_f32(100.0f, 0.5f, 2.0f, &small, NULL);
/* small = 100.0f */

double value;
rm_ratio principal = {100, 1}, rate = {1, 2}, time = {2, 1};
rm_finite_simple_interest_ratio(principal, rate, time, &value, NULL);
/* value = 100.0 */
rm_finite_simple_interest_i64(100, 1, 2, &value, NULL);
/* value = 200.0 */
```

`rm_ratio` stores a signed 64-bit numerator and denominator. Its denominator
must be nonzero; negative denominators are accepted. Each available ratio form
in the current index has a rounded `double` result. Fractions are rounded once
on input. An integral input must fit exactly in `double`, including a ratio
that reduces to an integer. Thus `9007199254740993` (2^53 + 1) returns an invalid
input error rather than silently changing to a different integer.

The `_i64` form takes `int64_t` for each real parameter and returns the same
result type as `_ratio`. It is needed because C converts an `int64_t` to
`double` without a message, even above 2^53. An `int32_t` converts to `_i64`
without loss. Counts and timing codes keep their existing types. The usual
status, argument position, optional error detail and unchanged scalar output
on failure rules apply. A float result above its finite range returns an error.

The index does not offer exact-result formulas for these C functions yet.
Exact-result forms, when indexed, require `rm_ratio` outputs and checked
64-bit numerator and denominator storage; they must never be substituted with
rounded outputs.

The following indexed forms are excluded from the present C binding:

`bond_duration`, `bond_price`, `bond_yield`, `extra_payment_effect`, `irr`, `irr_dated`, `is_row_stochastic`, `loan_compare`, `loan_summary`, `mirr`, `npv`, `npv_dated`, `savings_goal`, `simple_interest_batch`, `straight_line_batch`, `xnpv_dates`: the present C binding has no matching scalar result or caller work storage.

The complete form-by-form list, including forms disabled in the shared index,
is in [the C number-form table](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-number-forms.tsv).
