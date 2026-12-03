Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/tvm.rs `pmt`, `if x > T::ZERO` | `>` to `>=` | At `x == 0` both branches have a denominator `c * expm1(±0)` equal to zero, so the result is infinite or NaN and `value` returns `NoValue` in both. |
