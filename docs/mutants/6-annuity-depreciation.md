Scope: cargo-mutants 27.1.0 on `src/annuity.rs`, `src/depreciation.rs` and
`src/tvm.rs`: 289 mutants.

## Status of the full scan (D7.9 not yet met)

No full scan with all test binaries has completed. The R2-6 run used six test
binaries and reached 166 of 289: 129 caught, 28 unviable, 0 timeouts, 9 missed.
The R3-3 run (nextest, all test binaries, `-j 2`) needs a filter
`-E 'not test(tracked_text_has_no_absolute_machine_paths)'`: that `fn_docs`
test calls git, and the cargo-mutants scratch copy has no git repository, so
the unfiltered baseline fails. With the filter, the scan ran at about one
mutant per several minutes on the shared two-core host and was stopped before
completion. The full count and score are therefore still open; 123 mutants
have never been tested.

## The nine misses of the R2-6 partial run

| Location | Mutation | Killing test or reason |
|---|---|---|
| `src/annuity.rs:257`, `sinking_fund_payment`, `else if x > T::ZERO` | `>` to `==` | Killed by `positive_exponent_sinking_fund_avoids_target_times_rate_overflow`: for x > 0 the mutant uses `future_value * rate / (c * expm1(x))`, and half the largest target times rate three overflows to `NoValue`. |
| `src/annuity.rs:257` | `>` to `<` | Killed by the same test: the positive exponent goes to the overflowing formula. |
| `src/annuity.rs:257` | `>` to `>=` | Equivalent: the preceding `if x == T::ZERO` branch returns first, so `x >= 0` and `x > 0` select the same branch for every `x` that reaches the comparison. |
| `src/depreciation.rs:14`, `check_asset`, `if salvage > cost` | `>` to `>=` | Killed by `salvage_equal_to_cost_is_valid`: the mutant rejects salvage equal to cost, which must give a zero straight-line expense. |
| `src/depreciation.rs:111`, `declining_balance`, `if salvage > cost / two` | `>` to `==` | Killed by `one_period_declining_balance_equals_cost_minus_salvage`: salvage one unit below cost three then uses `ln(salvage / cost)`, whose rounded ratio loses the one-unit difference. |
| `src/depreciation.rs:111` | `>` to `>=` | See the targeted result below. Only `salvage == cost / 2` changes the branch; then `(salvage - cost) / cost` is exactly `-0.5` and `salvage / cost` is exactly `0.5`, so both branches take the logarithm of exact half-values. |
| `src/depreciation.rs:111` | `/` to `*` | Killed by `one_period_declining_balance_equals_cost_minus_salvage`: `salvage > cost * 2` is never true, so the precise `ln_1p` branch is never used. |
| `src/depreciation.rs:116`, `salvage.ln() - cost.ln()` | `-` to `/` | Killed by `one_period_declining_balance_equals_cost_minus_salvage`: the largest cost with a least-subnormal salvage underflows the ratio, and the quotient of logarithms gives an expense far below cost. |
| `src/depreciation.rs:182`, `double_declining_balance`, `if candidate < remaining` | `<` to `<=` | Equivalent: only `candidate == remaining` changes the branch, and the preceding `remaining <= 0` return excludes zero ties, so either selection has identical positive bits and leaves the same book value (`equal_depreciation_candidate_and_cap_preserve_exact_bits`). |

All killing tests are in `tests/mutants_6_annuity_depreciation.rs`. They check
identities, not typed fixture values: one end-of-period deposit equals its
target, and a one-year life depreciates cost minus salvage in period one.

`Float` is sealed to `f32` and `f64`; no caller can supply a custom comparison
or observe internal branch selection. Nonfinite results have the same error
reason in `src/input.rs::value`.

The earlier note about exponent underflow at the payment comparisons is
obsolete: `sinking_fund_payment` and `pmt` now return
`future_value / (c * nper)` when `x == 0`, and
`underflowed_payment_exponents_return_finite_or_no_value` checks that a finite
limit succeeds.

## Targeted result (R3-3)

A filtered run of the 16 mutants at `annuity.rs:257` and `depreciation.rs:14`,
`:111`, `:116` and `:182`, tested only with `tests/mutants_6_annuity_depreciation.rs`,
gave 9 caught, 5 missed, 1 timeout and 1 unviable. All six killing claims above
are confirmed as caught. The timeout was `depreciation.rs:182` `<` to `<=`
(listed as equivalent above; the 60 s limit on a loaded host, not a
finding); the unviable one was `:111` `/` to `%`. Missed with that single
binary: `annuity.rs:257` `>=` (equivalent, above),
`depreciation.rs:111` `>=` (the tie argument above; not yet confirmed
by a full-suite run), and `depreciation.rs:116` `-` to `+` and
`depreciation.rs:182` `<` to `==` and `>`. The R2-6 run did not report the
last three as missed, so other test binaries catch them.
A complete full-suite scan is still required to state the D7.9 score.
