Previously uncaught: 56; killed by this row: pending verification; equivalent: pending verification.

Tests live in `tests/mutants_money.rs`; production source is unchanged.
Exact loan recurrences, compensated integer sums, one-period depreciation,
and a two-by-two linear system supply independent expectations.
The tests also check error variants, scratch contents, and signed-zero bits.

## Equivalent survivors

| Location | Mutation | Code fact |
|---|---|---|
| `src/amortization.rs:48:13` | `>` to `>=` | The zero-rate return precedes this branch, so equality cannot reach it. |
| `src/amortization.rs:132:16` | `*` to `+` | This unused check only rejects nonfinite values: an overflowing positive sum requires an overflowing product already rejected by payment validation, and nonpositive principal cannot overflow the sum for rate greater than -1. |
| `src/amortization.rs:68:25` | `>` to `>=` | The zero-rate return precedes this branch, so equality cannot reach it. |
| `src/payment_parts.rs:59:37` | `>` to `>=` | Zero rate returns before the branch, so equality cannot reach it. |
| `src/payment_parts.rs:112:26` | `>` to `>=` | Zero rate returns before the branch, so equality cannot reach it. |
| `src/linsys.rs:30:20` | `+` to `*` | Starting pivot search at k instead of k+1 adds only the current pivot compared with itself, for which the strict greater-than comparison is false. |
| `src/linsys.rs:25:42` | `>` to `>=` | On a tie both alternatives return the same nonnegative absolute value, including positive zero. |
| `src/depreciation.rs:132:26` | `<` to `<=` | Equality selects between the same finite positive candidate and remaining amount. |
| `src/annuity.rs:160:10` | `>` to `>=` | At zero exponent both exponential factors are one and both denominators are signed zero, yielding the same nonfinite-result error. |
| `src/tvm.rs:129:10` | `>` to `>=` | With nonzero rate and positive nper a zero exponent comes only from underflow, and both branches divide by zero and return NoValue. |

## Timeout investigation

`src/matrix.rs:157:20`, `!=` to `==`: the original loop right-shifts a
`u32` exponent and stops after at most 32 iterations; the mutation skips
positive exponents but loops forever for exponent zero because shifting zero
leaves it zero and there is no independent iteration cap.
`matrix_power_zero_and_nonzero_exponents` exercises both cases; the mutation
runner must enforce a timeout for the zero case. No production fix is made.

## Verification

Mutation verification and the repository gate are in progress.
