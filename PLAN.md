# PLAN: ricemath-finite-math

Status 2026-11-30: all rows of release 0.1 are done; release 0.1.0 is ready for the owner to publish.
Nothing is published; `publish = false` remains in place. Plan source: the owner's `ricemathplan` directory (domains/disc-discrete-esoteric.md
row DISC-10, 08-owner-decisions.md, 04-licensing-and-provenance.md, 14-citations-and-validation.md,
17-quick-wins.md).

## Scope of release 0.1

"Finite math" for business and teaching, for `f32` and `f64` through a sealed `Float` trait:

- Time value of money with the sign rule and the `when` rule of numpy-financial: `fv`, `pv`, `pmt` (seed),
  `nper`, `rate`, `ipmt`, `ppmt`, `npv`, `irr`, `mirr`. Rate 0 is a stated special case of each formula.
- Interest: `simple_interest`, `compound_amount` (m periods a year), `continuous_amount`, `effective_rate`,
  `nominal_rate`, `time_to_multiple` (multiple 2: the doubling time).
- Annuities (textbook sign convention: amounts positive): `annuity_pv`, `annuity_fv` (ordinary and due through
  `When`), `growing_annuity_pv`, `perpetuity`, `growing_perpetuity`, `sinking_fund_payment`.
- Amortization: `schedule` (an iterator of `Period` items with no allocation; the last payment closes the
  balance exactly), `balance_after`, `total_interest`, `total_paid`.
- Depreciation: `straight_line`, `declining_balance`, `double_declining_balance`, `sum_of_years_digits`.
- Small matrices in caller slices: `add`, `multiply`, `power`; `determinant`, `solve`, `inverse`.
- Markov chains: `is_row_stochastic`, `distribution_after`, `stationary_distribution`; absorbing chains in
  canonical form: `fundamental_matrix`, `expected_steps`, `absorption_probabilities`.

This is a floating-point library. It has no decimal money type: a result is a binary float, and the rounding
of an amount to a currency unit is the work of the caller.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate): `rate` and `irr` use the small private solver `src/solver.rs`.

Adjustments to the recommended scope, after a read of the plan and of numpy-financial:

- The domain row DISC-10 names "linear programming small (exact rational simplex = deferred D9)". That D9 is
  an item of the deferred list of the older ricemath plan; decision D9 of 08-owner-decisions.md is a
  different item (no GPL oracles). Linear programming is not in 0.1 either way.
- `ipmt` and `ppmt` take `per: u32` (numpy allows a float); `per` outside `1..=nper` is `InvalidInput`.
- `growing_annuity_pv` only (no growing annuity future value): the future value is `pv * (1 + rate)^nper`.
- numpy_financial is not installed on the generator host, so the time-value functions have no route X.

Later, not in 0.1: calendars (linear programming in exact fractions is done: `docs/expansion/linear-programming-exact-rs.md`); and business-day rules (bond price, yield, duration and day count factors are done: `docs/expansion/bonds-and-day-counts.md`);
 a decimal money type; counting and probability functions (they belong to the
crate `combinatorics` of the discrete shelf and to the statistics shelf); larger linear algebra (the shelf
module `linalg-small`); calculator pages; the platform matrix of the owner decision of 2026-11-28 (a row of
its own after 0.1).

Present binding surfaces (in this repository, beside the core crate): the C library `capi/`, the WebAssembly
module `wasm/`, and the Go (`go/`), Excel (`excel/`, `excel-xll/`), MATLAB (`matlab/`), Perl (`perl/`) and
Python (`python/`) bindings, each with its page under `docs/`.

## Design points

| # | Point |
|---|---|
| M1 | A sealed trait `Float`, for `f32` and `f64` only: `abs`, `sqrt`, `ln`, `ln_1p`, `exp`, `exp_m1`, `powf`, conversions, `MAX`. All except `abs` go through `libm`. |
| M2 | `When { End, Begin }`, default `End`; `When::factor` is 0 or 1 (the `w` of numpy-financial). |
| M3 | `Error` (`#[non_exhaustive]`, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `LengthMismatch { name, expected, found }`, `Singular`, `NoValue { reason }`, `NoSolution { reason }`. |
| M4 | Results: a scalar function returns `Result<T, Error>`; `value(v)` turns a non-finite result into `NoValue`. A matrix function writes into `out` (and uses a caller `work` slice of the length its spec states) and returns `Result<(), Error>`. |
| M5 | Stable forms: `(1 + r)^n = exp(n * ln_1p(r))`, `((1 + r)^n - 1) / r = exp_m1(n * ln_1p(r)) / r`; `pv` and `pmt` use `exp(-x)` when `x > 0`, so no intermediate value overflows. The naive form `((1 + r)^n - 1) / r` fails the fixtures (the generator checks that). |
| M6 | `src/solver.rs`: `nearest_root` searches a grid in `u = ln(1 + r)` (0, then `+-1e-3 * 1.25^j` to `u = 14` and `u = -40`), refines the first sign change on each side (Illinois steps with bisection), and returns the root with the smaller `|r|`. `rate` and `irr` return that root. Two roots in one grid cell give no sign change and are not found (stated in the specs). |
| M7 | Matrices: caller slices in row order with a stated dimension (`n`, or `rows, cols`, or `m, k, p`), not const-generic arrays: an absorbing chain has a run-time number of transient states, and a const-generic `N - t` needs unstable Rust. |
| M8 | Fixtures: `tests/fixtures/finite.tsv` (f64) and `finite_f32.tsv` (f32, inputs rounded to f32), columns `function case when args o scale k p_tol x`. The check of route O is `|y - o| <= k * eps * scale`; `scale` is the condition scale (the sum over the float inputs of `|input * d o / d input|` plus `|o|`), or the componentwise bound of a matrix spec. So a row near a cancellation (a loan whose final balance is near 0) has the tolerance that a stable evaluation can reach. |
| M9 | k: a power of two, at least 4 times the largest error of the numpy float evaluation of the stable form (fv, pv, pmt; numpy.linalg for matrices), at least `k_min` of the spec. Hard cases in the fixtures: rates near 0 (1e-12, 1e-9), many periods (1200, 10000), negative rates (to -0.9), large rates (10), overflow (`err:NoValue`). Rows near overflow or underflow are left out (counted in the header). |
| M10 | Routes: O = the closed form in mpmath at 80 digits; S = a second mpmath calculation that does not use the closed form (period-by-period balance, residual of a root, `A * X = I`, `pi * P = pi`), and the generator fails when O and S differ; X = numpy.linalg for the matrix results (no numpy_financial on the host, so no X for the time-value functions); P = the property of each spec, checked in its test file. |
| M11 | One public module per row, declared in the seed. A stub holds only its doc (row, signatures, spec names). Only `fv`, `pv`, `pmt` are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. `src/input.rs` and `src/solver.rs` allow dead code until their users exist; the report row removes those two lines. |
| M12 | No dev-dependency. `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Input rules

| # | Rule | Error |
|---|---|---|
| I1 | Every float input is finite (no NaN, no infinity). | `InvalidInput` with the input name |
| I2 | A rate is greater than -1 (`rate`, `growth`, `finance_rate`, `reinvest_rate`; `annual_rate / m` and `nominal_rate / m`). | `InvalidInput` |
| I3 | `nper >= 0` where the formula has a value at 0 (`fv`, `pv`, annuities); `nper > 0` where it has none (`pmt`, `sinking_fund_payment`); `time`, `years >= 0`; `multiple`, `cost > 0`; `salvage >= 0`; `tol >= 0`. | `InvalidInput` |
| I4 | Integer inputs in range: `periods_per_year >= 1`, `nper >= 1` for a loan, `1 <= per <= nper`, `k <= nper`, `1 <= period <= life`, dimensions `>= 1`; `salvage <= cost`. | `InvalidInput` |
| I5 | A value slice has its least length (`npv` 1, `irr` and `mirr` 2) and only finite values. | `InvalidInput` |
| I6 | Every slice has the length that the stated dimensions need. | `LengthMismatch` |
| I7 | Elimination with partial pivoting finds a pivot `|p| <= n * EPSILON * max |a_ij|`. | `Singular` |

A valid input where the formula has no finite value (an overflow, `rate = 0` in `time_to_multiple`,
`rate <= 0` in `perpetuity`) gives `NoValue`; an equation with no root on the grid gives `NoSolution`.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `tvm` (fv, pv, pmt), solver, oracle, fixtures, stubs, specs, gate | - |
| NPER-AND-RATE | `periods_rate`: nper, rate | - |
| INTEREST-AND-PRINCIPAL-PARTS | `payment_parts`: ipmt, ppmt | - |
| NPV-IRR-AND-MIRR | `cash_flows`: npv, irr, mirr | - |
| INTEREST-AND-RATE-CONVERSIONS | `interest`: six functions | - |
| ANNUITIES-AND-PERPETUITIES | `annuity`: six functions | - |
| AMORTIZATION-SCHEDULE | `amortization`: Period, Schedule, schedule, balance_after, total_interest, total_paid | - |
| DEPRECIATION | `depreciation`: four functions | - |
| MATRIX-ADD-MULTIPLY-POWER | `matrix`: add, multiply, power | - |
| LINEAR-SYSTEMS-DETERMINANT-SOLVE-INVERSE | `linsys`: determinant, solve, inverse | - |
| MARKOV-REGULAR-CHAINS | `markov`: is_row_stochastic, distribution_after, stationary_distribution | linear systems row |
| MARKOV-ABSORBING-CHAINS | `absorbing`: fundamental_matrix, expected_steps, absorption_probabilities | linear systems row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, the two dead-code lines, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | the eleven rows above |
| RELEASE-0-1-DRY-RUN | README function table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 42 functions in f64 and f32, header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec files and creates its own test file, so the nine
rows with no dependency run in parallel without conflicts. A row may not change a fixture: see `AGENTS.md`
section 2 item 3 for the line that the commit message holds when a tolerance cannot be reached.

## Not measured or not done in the seed

- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not installed.
  `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- The route P tolerances of the planned functions are stated in their specs in terms of k, eps and scale; the
  rows check them in their test files.
