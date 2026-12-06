Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| `src/annuity.rs:236`, `sinking_fund_payment`, `if x > T::ZERO` | `>` to `>=` | Only a rounded `x == 0` changes the branch, and both branches divide by a signed zero denominator, producing infinity or NaN that `value` converts to the same `NoValue` error. |
| `src/depreciation.rs:173`, `double_declining_balance`, `if candidate < remaining` | `<` to `<=` | Only `candidate == remaining` changes the branch, and the preceding `remaining <= 0` return excludes zero ties, so either selection has identical positive bits and leaves the same book value. |
| `src/tvm.rs:168`, `pmt`, `if x > T::ZERO` | `>` to `>=` | Only a rounded `x == 0` changes the branch, and both branches divide by a signed zero denominator, producing infinity or NaN that `value` converts to the same `NoValue` error. |

`Float` is sealed to `f32` and `f64`; no caller can supply a custom comparison,
observe internal branch selection, or count arithmetic operations through it.
Nonfinite results have the same error reason in `src/input.rs::value`.
The payment rate-zero return precedes these comparisons, so a nonzero rate and
positive term must underflow their product to reach the changed boundary.

Boundary checks are in `tests/mutants_6_annuity_depreciation.rs`:

- Given signed nonzero subnormal rates and positive terms whose exponents round
  to zero, when either payment is requested, then it returns `NoValue`
  (`underflowed_payment_exponents_return_no_value`).
- Given one period and signed least-subnormal rates, when unit payments are
  requested, then their bits match the exact one-period amounts
  (`nonzero_subnormal_exponents_keep_exact_payment_bits`).
- Given equal depreciation candidate and cap, when the first and subsequent
  periods are requested, then the first expense has the exact cap bits and
  subsequent expenses are positive zero, including a subnormal tie
  (`equal_depreciation_candidate_and_cap_preserve_exact_bits`).

These checks document the public boundary behavior; they cannot distinguish the
three equivalent mutants. No production correction is part of this row.

Existing implementation limitation: at `src/annuity.rs:235` and
`src/tvm.rs:167`, multiplication can underflow the exponent to zero even when
the mathematical payment is finite (for example, a least-subnormal positive
rate, a quarter period, and a unit target or principal); both original and
mutated comparisons then produce `NoValue` rather than a payment near four.
This tests-only row leaves that numerical limitation unchanged.

Validation with cargo-mutants 27.1.0: a run filtered to the three comparison
mutations, using the full Rust test suite, completed with exactly three
`MISSED` results and no timeouts; each result is listed above.
The unfiltered scan and a separate scan using the affected Rust test suites
were attempted but interrupted because they could not finish within the session
budget; no additional misses or timeouts were reported in completed cases.
The full unfiltered scan remains a validation limitation.
All three boundary tests pass in under 0.01 seconds together.
