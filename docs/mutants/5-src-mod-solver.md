Mutants not caught before this row: 23; killed by this row: 8; listed as equivalent: 15 (the 2 TIMEOUT mutants are counted apart; this row also kills both).

The cargo-mutants tool was not run on the machine of this row; the counts come from reading each changed line in the code.

## Killed (test in `tests/mutants_5_src_mod_solver.rs` unless noted)

| Location | Mutation | Test |
|---|---|---|
| src/batch.rs:24 | `Display::fmt` returns `Ok(Default::default())` | `batch_error_display_names_the_slice_and_both_lengths` |
| src/batch.rs:155 | `b > a` to `b >= a` | `straight_line_batch_accepts_salvage_equal_to_cost` |
| src/payment_parts.rs:151 | `exponent != 0` to `== 0` | `ppmt_negative_exact_rate_grows_by_one_plus_rate_each_period` (periods 2 to 4 give a ratio of 1 instead of 1 + rate) |
| src/solver.rs:118 | `u *= GROWTH` to `u /= GROWTH` | `grid_visits_the_positive_limit_and_stops_before_minus_one` in `src/solver.rs` (call cap of 100 panics) |
| src/simd/mod.rs:7 | `enabled` returns false / true | `kernel_choice_follows_the_environment_variable` (fresh process with variable unset, `scalar`, other) and `tests/batch.rs::kernel_name` |
| src/simd/mod.rs:11 | `!=` to `==`; `&&` to `||` | same test: with `scalar` set, the kernel must be `scalar` on a machine with AVX2 and FMA |
| src/simd/mod.rs:32 | `kernel_name` returns `""` / `"xyzzy"` | same test and `tests/batch.rs::kernel_name` |

## TIMEOUT mutants: is there an iteration limit?

- src/payment_parts.rs:151 (`while exponent != 0` to `== 0`): no limit. For `per = 1` with a negative rate, `When::End`, and `1 + rate` exact, `exponent` is 0, the body never changes it, and the loop does not end. For `per >= 2` the loop is skipped and `growth` stays 1 (wrong value, caught by the new test). No change of the code in this row. Location for the owner: src/payment_parts.rs line 151.
- src/solver.rs:118 (`u *= GROWTH` to `u /= GROWTH`): the `while` loop of `nearest_root` has no iteration counter; it ends only because `u` grows. With `/=`, `u` goes down to 0 and `r` stays 0, so `f` is called forever for a residual with no sign change. Real code is bounded (`u` grows by 1.25 up to 14 or 40). No change of the code in this row. Location for the owner: src/solver.rs line 94. The `refine` loop has a limit of 4000 steps.

## Equivalent mutants

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/amortization.rs:48 | `rate > 0` to `rate >= 0` | `rate == 0` returns at line 44, so the branch never sees 0. |
| src/amortization.rs:68 | `rate > 0` to `rate >= 0` | `rate == 0` returns at line 64, so the branch never sees 0. |
| src/amortization.rs:145 | `rate * principal` to `rate + principal` | The value is only checked for being finite; a sum overflows only if both are at least half of the maximum, which makes the product overflow too, and `payment` (at least `rate * principal` in size for positive rates, and `\|rate\| < 1` otherwise) already failed at line 144 in that case. |
| src/linsys.rs:18 | `k + 1` to `k * 1` | The loop then starts at `i = k` and compares the pivot candidate with itself using a strict `>`, which is false. |
| src/linsys.rs:60 | `v.abs() > m` to `>=` | When equal, both branches give the same value `m`. |
| src/payment_parts.rs:74 | `rate > 0` to `rate >= 0` | `rate == 0` returns at line 65. |
| src/payment_parts.rs:142 | `rate > 0` to `rate >= 0` | `rate == 0` returns at line 135. |
| src/solver.rs:29 | `a.abs() > b.abs()` to `>=` | When the two are equal, both branches give the same value `big`. |
| src/solver.rs:53 | `fx < 0` to `fx <= 0` | `fx == 0` and NaN return at line 50. |
| src/solver.rs:91 | `sign > 0.0` to `>= 0.0` | `sign` is only 1.0 or -1.0. |
| src/solver.rs:94 | `limit * GROWTH` to `limit + GROWTH` | The first grid `u` at or above 14 is 14.69 (bound 17.5 or 15.25, both pass) and on the negative side the first one at or above 40 is 44.84; that point has `exp_m1` rounded to -1 in `f32` and `f64`, so line 96 stops there without a call of `f`, as the lower bound 41.25 does. |
| src/solver.rs:104 col 60 | `fr < 0` to `fr <= 0` | `fr == 0` breaks at line 100. |
| src/solver.rs:104 col 82 | `f_prev < 0` to `<= 0` | `f_prev` is `f0` (non-zero, line 86) or a previous `fr` (non-zero, line 100). |
| src/solver.rs:105 | `r_prev < r` to `<=` | For `r_prev == r` the bracket has equal ends and `refine` returns that same value at its first check, in either order. |
| src/simd/mod.rs:14 | `avx2 && fma` to `avx2 \|\| fma` | The two differ only on a CPU that has exactly one of AVX2 and FMA; a test cannot change this on the machine that runs it. |
