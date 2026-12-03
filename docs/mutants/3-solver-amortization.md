Previously not caught: 16; killed by this row: 0; equivalent: 16.

Locations before the arrow refer to commit `26cffbf0fe`; locations after it
refer to the current implementation. Each of the 16 supplied survivors is
observationally equivalent for the supported `f32` and `f64` inputs.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `amortization::payment:48` | `rate > 0` → `rate >= 0` | The preceding zero-rate return excludes both signed zeros, so the comparison has identical results. |
| `amortization::balance:68` | `rate > 0` → `rate >= 0` | The preceding zero-rate return excludes both signed zeros, so the comparison has identical results. |
| `amortization::schedule:132` → `:145` | `rate * principal` → `rate + principal` | After the payment passes `value`, neither expression can overflow: negative rates have magnitude below one, while positive-rate payments dominate the interest product and overflow before a same-sign sum could overflow. |
| `annuity::sinking_fund_payment:160` → `:236` | `x > 0` → `x >= 0` | Only an exponent underflowed to signed zero can change branches after the rate-zero return, and both branches then divide by zero and return the same `NoValue` error. |
| `depreciation::double_declining_balance:132` → `:173` | `candidate < remaining` → `candidate <= remaining` | Equality selects the same positive floating-point value because nonpositive remaining amounts return before this branch. |
| `linsys::eliminate:25` → `:60` | `v.abs() > m` → `v.abs() >= m` | Equal finite magnitudes have identical bits, including the positive zero returned by `abs`, so the maximum and threshold are unchanged. |
| `linsys::eliminate:30` → `pivot_row:18` | `k + 1` → `k * 1` | The loop additionally compares row k with itself before the original iterations, and its strict greater-than comparison cannot update the pivot. |
| `payment_parts::ipmt:59` → `:74` | `rate > 0` → `rate >= 0` | The preceding zero-rate return excludes both signed zeros, so the comparison has identical results. |
| `payment_parts::ppmt:112` → `:142` | `rate > 0` → `rate >= 0` | The preceding zero-rate return excludes both signed zeros, so the comparison has identical results. |
| `solver::refine:29` | `a.abs() > b.abs()` → `>=` | On equality either branch returns the same nonnegative magnitude, including positive zero. |
| `solver::refine:53:16` | `fx < 0` → `fx <= 0` | Zero and NaN residuals return before this comparison, so its truth value is unchanged. |
| `solver::nearest_root:91` | `sign > 0` → `sign >= 0` | The sign loop supplies only +1 and -1, never zero. |
| `solver::nearest_root:94` | `limit * GROWTH` → `limit + GROWTH` | Both positive bounds admit grid index 43 and exclude 44, while the differing negative-bound iteration at index 48 rounds its rate to -1 and breaks before evaluating the residual. |
| `solver::nearest_root:104:60` | `fr < 0` → `fr <= 0` | A zero current residual returns before the sign-change comparison. |
| `solver::nearest_root:104:82` | `f_prev < 0` → `f_prev <= 0` | The initial zero residual returns immediately and every subsequent zero residual breaks before it can become the previous residual. |
| `solver::nearest_root:105` | `r_prev < r` → `r_prev <= r` | A sign change only reaches this branch for distinct grid rates: positive points increase, negative points decrease, and saturation at -1 breaks before residual evaluation. |

The grid facts above hold in both precisions. Positive indices 0 through 43
are evaluated, with index 43 clamped to u = 14. Negative indices 0 through 47
are evaluated in f64, and 0 through 43 in f32. Including the origin gives
93 and 89 evaluations, respectively. These counts follow the specified grid,
not a financial fixture or a duplicated financial formula.

The supplied TIMEOUT is `solver::nearest_root:118`, `u *= GROWTH` →
`u /= GROWTH`. **There is no iteration limit on this while loop.** Division
shrinks u toward a subnormal fixed point, so a constant nonzero residual can
loop indefinitely without reaching either limit. The separate `refine` loop
has a 4000-step limit; that limit does not protect the grid loop. Production
code is unchanged. The new grid test asserts at most 100 residual evaluations,
so an isolated run of this test fails promptly. The full mutation suite can
still time out because other tests enter the unbounded loop independently.
Existing grid tests also contain evaluation bounds.

Given / When / Then evidence:

- Given a zero-rate loan, when its payments, balance and payment parts are
  inspected, then exact amounts are preserved:
  `tests/mutants_3_solver_amortization.rs::zero_rate_loan_preserves_exact_balances_and_parts`.
- Given an upper triangular matrix, when pivoting runs, then the determinant
  and scratch rows remain exact:
  `tests/mutants_3_solver_amortization.rs::pivot_search_starting_at_the_current_row_keeps_the_diagonal`.
- Given a large loan, when the initial payment is constructed, then the finite
  boundary succeeds and an overflowing payment returns `NoValue`:
  `tests/mutants_3_solver_amortization.rs::finite_large_loan_and_overflowing_initial_interest`.
- Given a constant residual, when both grids are exhausted, then their endpoint
  and evaluation counts agree with the grid specification:
  `src/solver.rs::mutants_3_tests::grid_visits_the_positive_limit_and_stops_before_minus_one`.
- Given equal endpoint magnitudes, when the bracket is refined, then the exact
  midpoint root takes one evaluation:
  `src/solver.rs::mutants_3_tests::equal_endpoint_magnitudes_refine_to_the_exact_midpoint`.

Verification results are recorded below after execution. The counts in the
first line concern the supplied 16 survivors; the TIMEOUT is a separate case.

The isolated timeout regression was verified with cargo-mutants 27.1.0 using
`-f src/solver.rs --re 'src/solver.rs:118:15: replace \*= with /=' -- --lib mutants_3_tests::grid_visits_the_positive_limit_and_stops_before_minus_one`:
the unmutated baseline passed and the one mutant was caught (no timeout).
The same mutation timed out at 287 seconds when running the whole test suite,
because a failed bounded test does not stop independently running test cases.

The focused whole-suite sweep of the exact 17 supplied mutations completed:
**16 MISSED, 1 TIMEOUT**, with every MISSED case listed above. The broader
unfiltered command generated 609 mutations and was stopped before completion
because its runtime exceeded the available session budget; no claim is made
that all other mutations were checked. Both runs used two workers to obey the
repository CPU limit. The new focused tests pass in the normal and no_std
configurations and under aarch64 emulation.

The project gate exited 0 and ended with `GATE GREEN`. Its successful rerun
used `XDG_CACHE_HOME="$PWD/target/verification-cache"` and
`GOLANGCI_LINT_CACHE="$PWD/target/verification-cache/golangci-lint"` because
the default staticcheck cache location was read-only. No repository
configuration was changed.
