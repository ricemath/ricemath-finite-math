Previously uncaught: 56; killed by this row: 46; equivalent: 10.

Tests live in `tests/mutants_money.rs`; production source is unchanged.
Exact loan recurrences, compensated integer sums, one-period depreciation,
integer square roots, and two- and three-dimensional systems supply independent expectations.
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

cargo-mutants 27.1.0 checked all eight requested files: 703 mutants,
614 caught, 72 unviable, 16 missed, and the one known timeout.
Two `--iterate` replays with the completed tests caught six more mutants;
the final replay leaves exactly the ten equivalent rows above and that timeout.
Among the original 56 missed mutants, 46 are caught and 10 are equivalent.
Runs used `nice -n 10`, two workers (the repository CPU limit), and a
20-second test timeout to contain the known infinite-loop mutation.
The 15 regression tests pass in under one second, including no_std host mode.
`nice -n 10 tools/gate.sh` passes and ends with `GATE GREEN`;
the microcontroller check is skipped because its target is not installed.
