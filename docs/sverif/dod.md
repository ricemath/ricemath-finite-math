SVERIF definitions of done, written from the inputs only, 2026-12-06, base e4092d11

## Input limits

These are the original verification input limits. The upstream-source SKIPPED
entry below was superseded by Recheck 3 in `report.md`, which records the
supplied source copy and passing upstream checks. Current finding dispositions
and the remaining full-mutation-run requirement are in `followups.md`.

- SKIPPED: upstream source. `numpy_financial/_financial.py` (sha256 `e385f7ccbd78...` in PROVENANCE.md) and the
  `numpy_financial` package are not on this machine, and no download was tried. The public function list of the
  upstream module is therefore taken from the `numpy_function` fields of spec/ and from PLAN.md. D1.9 names the
  upstream functions known from those two inputs; SVERIF-2 must compare them with the real file.
- Read: PLAN.md (scope, M1 to M12, I1 to I7, rows, later list), AGENTS.md, PROVENANCE.md, all 42 spec/*.yaml
  (the `signature`, `rules`, `k_min`, `formula`, `status` fields), `grep` lines of `pub use` in src/lib.rs, the
  status macros and names of capi/include/ricemath_finite_math.h, names in go/, go/cgo/, python/, wasm/js/.
- Not read: bodies in src/, tests/, capi/tests/, go/*_test.go, python/*/tests/, tools/oracle/. No test was run.
- Routes: O = mpmath 80 digits, S = second mpmath calculation, X = numpy.linalg (matrices only, no X for the
  time-value functions, PLAN.md "Adjustments"), P = property. The check `|y - o| <= k * eps * scale` (M8) uses
  `k_min` of each spec: 26 specs have 16, 12 have 32, 4 have 64.
- Surfaces on the base: Rust, C (`rm_finite_<fn>` and `rm_finite_<fn>_f32`), wasm (`wasm/js/finite-math.js`
  and `.d.ts`), Go pure (`go/`), Go cgo (`go/cgo/`), Python ctypes (`python/ricemath_finite_math/`), pyo3
  (`python/pyo3/`). A surface or function that an open row adds later is not a finding (D5).

## Function list (the scope of PLAN.md, 42 functions)

- tvm: fv, pv, pmt, nper, rate, ipmt, ppmt, npv, irr, mirr (10)
- interest: simple_interest, compound_amount, continuous_amount, effective_rate, nominal_rate, time_to_multiple (6)
- annuity: annuity_pv, annuity_fv, growing_annuity_pv, perpetuity, growing_perpetuity, sinking_fund_payment (6)
- amortization: schedule, balance_after, total_interest, total_paid; types Period, Schedule (4)
- depreciation: straight_line, declining_balance, double_declining_balance, sum_of_years_digits (4)
- matrix: add, multiply, power; linsys: determinant, solve, inverse (6)
- markov: is_row_stochastic, distribution_after, stationary_distribution; absorbing: fundamental_matrix,
  expected_steps, absorption_probabilities (6)
- Types and constants: Float (sealed, f32 and f64), When {End, Begin} with `factor`, Error (5 variants,
  `#[non_exhaustive]`), Period, Schedule.

## Statements

Check codes: CMD = a command output, ORA = a fresh oracle point (route O or S), X = route X, PROP = a property
with the crate's functions, READ = a read of a file or a list.

### D1 Scope complete

| id | statement | input | check |
|---|---|---|---|
| D1.1 | Each of the 42 functions above is a `pub use` item of src/lib.rs or reachable as `ricemath_finite_math::<module>::<fn>` | PLAN.md L12-23, M11 | CMD `grep -n 'pub use' src/lib.rs`, compare with the list |
| D1.2 | Each function has the signature of its spec `signature` field, generic over `T: Float` | spec/*.yaml `signature` | READ: compare `grep -n 'pub fn' src/*.rs` with the 42 spec fields |
| D1.3 | `Float` is implemented for f32 and f64 only and no other type can implement it (sealed) | PLAN.md M1 | CMD: a doc test or `trybuild`-free check: compile a `impl Float for i32` outside the crate and see it fail |
| D1.4 | `When` has `End` and `Begin`, default `End`; `When::End.factor() == 0` and `When::Begin.factor() == 1` | PLAN.md M2 | CMD: a test line of the public API |
| D1.5 | `Error` has the 5 variants `InvalidInput{name,reason}`, `LengthMismatch{name,expected,found}`, `Singular`, `NoValue{reason}`, `NoSolution{reason}`, implements `Display` and `core::error::Error`, and is `#[non_exhaustive]` | PLAN.md M3 | READ `grep -n 'enum Error' -A12 src/input.rs` and a `Display` call per variant |
| D1.6 | `schedule` returns an iterator of `Period` that yields exactly `nper` items and does not allocate | spec/schedule.yaml `rules`; PLAN.md L18 | CMD: count items for nper 1, 2, 360; build with `--no-default-features` (no `alloc`) |
| D1.7 | `Period` has the fields that the amortization stub doc lists (period, payment, interest, principal, balance) | spec/schedule.yaml `signature` | READ the `pub struct Period` lines |
| D1.8 | No `todo!`, `unimplemented!` or `unsafe` in src/ outside the opt-in `simd` feature; the `status` of every spec is `implemented` | AGENTS.md 3.3-3.4 | CMD `grep -rn 'todo!\|unimplemented!' src`; `grep -L 'status: implemented' spec/*.yaml` (both empty) |
| D1.9 | Each public function of upstream numpy_financial is in scope or in the "later" list: fv, pv, pmt, nper, rate, ipmt, ppmt, npv, irr, mirr are in scope. Upstream names in neither input: none known (the upstream file is not available) | PLAN.md L12; spec `numpy_function` | READ upstream `__all__` when a copy exists; any name outside the 10 is a finding unless in PLAN.md L42-47 |
| D1.10 | Every item of PLAN.md "Later, not in 0.1" is absent from the public API: no LP, bonds, day counts, decimal money type, counting functions | PLAN.md L42-47 | CMD: `grep -n 'pub use' src/lib.rs` has no such name |
| D1.11 | The library has the single dependency `libm`, no dev-dependency, `no_std` with the default feature `std`, no allocation | PLAN.md L28-31; AGENTS.md 1.4 | CMD `cargo tree -e normal,dev --depth 1`; `cargo build --no-default-features` |
| D1.12 | Each of the 42 specs has `types: [f32, f64]` (or the matrix functions for both) and a `fixture` name found in tests/fixtures | spec `types`, `fixture` | CMD `grep -L 'types: \[f32, f64\]' spec/*.yaml`; fixture names against `cut -f1 tests/fixtures/finite.tsv` |
| D1.13 | The crate name is `ricemath-finite-math`, licence `MIT OR Apache-2.0`, `publish = false` | PLAN.md L28-31 | READ Cargo.toml |

### D2 Formula correct

Each statement is checked at new points (not in tests/fixtures/) drawn by SVERIF-2 from the oracle at 80 digits
and compared as `|y - o| <= k_min * eps * scale` (M8), for f64 and for f32 (inputs rounded to f32).

| id | statement | input | check |
|---|---|---|---|
| D2.1 | `fv`, `pv`, `pmt` agree with `fv + pv*(1+r)^n + pmt*(1+r*w)*((1+r)^n-1)/r = 0` for both `when`, within `k_min` | spec/fv.yaml, pv.yaml, pmt.yaml `formula`; M5 | ORA route O, 50 points each |
| D2.2 | `nper` gives `ln((pmt*(1+r*w) - fv*r)/(pmt*(1+r*w) + pv*r)) / ln(1+r)` of the spec; a negative result is valid | spec/nper.yaml `formula`, `rules` | ORA route O |
| D2.3 | `rate` returns a root r > -1 of the TVM equation with the smallest absolute value on the grid; the residual at the result is below the spec bound (route S) | spec/rate.yaml; M6 | ORA route S residual, and PROP `pmt(rate(...)) == pmt_in` |
| D2.4 | `ipmt` and `ppmt` agree with the period-by-period balance (interest = rate times the balance before the period); `ipmt + ppmt == pmt` for each valid `per` | spec/ipmt.yaml, ppmt.yaml | ORA route S and PROP |
| D2.5 | `npv` equals the sum of `v_i/(1+r)^i` with the first value at time 0 (the convention of the spec) | spec/npv.yaml | ORA route O |
| D2.6 | `irr` returns a root of `npv(r, values) = 0`; the residual is below the spec bound | spec/irr.yaml | ORA route S, 30 cash flows with one sign change |
| D2.7 | `mirr` equals `(FV of positives at reinvest_rate / -PV of negatives at finance_rate)^(1/(n-1)) - 1` | spec/mirr.yaml | ORA route O |
| D2.8 | `simple_interest`, `compound_amount`, `continuous_amount` agree with `P*r*t`, `P*(1+j/m)^(m*t)`, `P*exp(r*t)` | spec/simple_interest.yaml and 2 more | ORA route O |
| D2.9 | `effective_rate` is `(1+j/m)^m - 1` and `nominal_rate` is `m*((1+e)^(1/m) - 1)`; each undoes the other | spec/effective_rate.yaml, nominal_rate.yaml | ORA route O, PROP round trip |
| D2.10 | `time_to_multiple` is `ln(multiple)/ln(1+rate)`; multiple 2 gives the doubling time | spec/time_to_multiple.yaml | ORA route O |
| D2.11 | `annuity_pv`, `annuity_fv` (ordinary and due), `growing_annuity_pv`, `perpetuity`, `growing_perpetuity`, `sinking_fund_payment` agree with their spec formulas | spec/annuity_*.yaml etc. | ORA route O, 30 points each |
| D2.12 | `schedule`, `balance_after`, `total_interest`, `total_paid` agree with a period-by-period balance in mpmath (route S) | spec/schedule.yaml, balance_after.yaml | ORA route S |
| D2.13 | The last payment of `schedule` closes the balance: the last `balance` is exactly 0 | PLAN.md L18 | CMD: 100 random loans, last `balance == 0.0` bit for bit |
| D2.14 | `straight_line`, `declining_balance`, `double_declining_balance`, `sum_of_years_digits` agree with their spec formulas | spec/straight_line.yaml etc. | ORA route O |
| D2.15 | `add`, `multiply`, `power` agree with numpy (route X) at new random matrices within the componentwise bound | spec/add.yaml, multiply.yaml, power.yaml | X numpy.linalg |
| D2.16 | `determinant`, `solve`, `inverse` agree with numpy.linalg (route X) and `A*X = I` (route S) | spec/determinant.yaml etc.; M10 | X and ORA S |
| D2.17 | `distribution_after`, `stationary_distribution` agree with `start*P^k` and with `pi*P = pi`, `sum(pi) = 1` | spec/distribution_after.yaml, stationary_distribution.yaml | ORA route S and X |
| D2.18 | `fundamental_matrix` is `(I-Q)^-1`, `expected_steps` is `N*1`, `absorption_probabilities` is `N*R`, each as route X | spec/fundamental_matrix.yaml etc. | X numpy.linalg |
| D2.19 | Each function agrees with the numpy-financial function of its `numpy_function` field at the points where both define a value (sign rule and `when` rule), except the stated differences (`ipmt` for `per` out of range, `rate` and `irr` root choice) | spec `rules`, PROVENANCE.md | route X when numpy_financial exists; else SKIPPED and stated in the SVERIF-2 file |
| D2.20 | Fresh points use the spec `k_min` (16, 32 or 64); original fixture rows use their calibrated `k` (M8), which may be larger. Both are read from `tests/common/mod.rs` and the fixture header | spec `k_min`; M9 | READ `tests/common/mod.rs` tolerance constants against the 42 `k_min` values |
| D2.21 | For f32, formulas with published f64 coefficients compute in f64 and round once; the f32 result is the correctly rounded f64 result within `k_min * eps32 * scale` | PLAN.md M1; owner decision D45 | ORA route O at f32 points |

### D3 Edges

| id | statement | input | check |
|---|---|---|---|
| D3.1 | Each of the float-input functions returns `InvalidInput` (with the input name) for NaN in each float input in turn | PLAN.md I1 | CMD: loop over 42 functions and all float args |
| D3.2 | The same for +inf and -inf in each float input | I1 | CMD loop |
| D3.3 | A rate (`rate`, `growth`, `finance_rate`, `reinvest_rate`, `annual_rate/m`, `nominal_rate/m`) of -1 and of less than -1 gives `InvalidInput`; a rate just above -1 (`-1 + EPSILON`) gives a value or `NoValue`, no panic | I2 | CMD |
| D3.4 | `nper < 0` gives `InvalidInput` in `fv`, `pv`, `annuity_pv`, `annuity_fv`, `growing_annuity_pv`; `nper = 0` gives a value (`fv = -pv`) | I3 | CMD |
| D3.5 | `nper = 0` gives `InvalidInput` in `pmt`, `sinking_fund_payment`, `rate`, `ipmt`, `ppmt` | I3 | CMD |
| D3.6 | `time < 0`, `years < 0`, `multiple <= 0`, `cost <= 0`, `salvage < 0`, `tol < 0` give `InvalidInput`; `salvage > cost` gives `InvalidInput` with name `salvage` | I3, I4 | CMD |
| D3.7 | `periods_per_year = 0`, `life = 0`, `nper = 0` (loan), `per = 0`, `per > nper`, `period = 0`, `period > life`, `k > nper`, a dimension 0 give `InvalidInput` with the stated name | I4 | CMD |
| D3.8 | A value slice shorter than the least length (`npv` 1, `irr` and `mirr` 2) or with a NaN gives `InvalidInput` | I5 | CMD |
| D3.9 | Every matrix function with a slice of the wrong length (one too short, one too long, `work` too short) gives `LengthMismatch` with `expected` and `found` right | I6; spec `rules` | CMD loop over 12 matrix functions |
| D3.10 | `Singular` is reachable from `solve`, `inverse`, `fundamental_matrix` (I-Q singular) and `stationary_distribution` (two closed classes); `determinant` of a singular matrix is 0 or `Singular` as the spec states | I7; spec/determinant.yaml | CMD |
| D3.11 | `NoValue` is reachable from `fv`, `pv`, `pmt`, `annuity_fv`, `compound_amount`, `continuous_amount`, `add` (overflow), `perpetuity` (rate <= 0), `growing_perpetuity` (rate <= growth), `time_to_multiple` (rate = 0), `nper` (pmt = 0 and rate = 0) | PLAN.md L77-78; spec `rules` | CMD |
| D3.12 | `NoSolution` is reachable from `rate` (pmt, pv, fv of one sign), `irr` (no sign change), `mirr` (one sign) | spec `rules` | CMD |
| D3.13 | All 5 variants of `Error` are reachable from a public call | PLAN.md M3 | CMD: one call per variant |
| D3.14 | Rate 0 is a stated special case of each of fv, pv, pmt, nper, ipmt, ppmt, npv, annuity_pv, annuity_fv, sinking_fund_payment, growing_annuity_pv and gives the limit value, with continuity at rate 1e-12, 1e-9, 1e-6 | PLAN.md L13 | ORA route O at r = 0 and at the three small rates |
| D3.15 | `fv`, `pv`, `pmt` do not overflow in the intermediate value when the result is finite (the `exp(-x)` branch for x > 0 of M5) | PLAN.md M5 | ORA: points with `nper*ln(1+r)` of 700 to 800 (f64) and 80 to 90 (f32) |
| D3.16 | The branch switch of M5 at `x = 0` is continuous: results at `x = -1e-300, 0, 1e-300` and at the switch neighbours differ by at most the `k_min` bound | M5 | ORA route O |
| D3.17 | `rate` and `irr` find the root near the grid ends (`u = 14`, `u = -40`) and between the grid steps `1e-3 * 1.25^j`; two roots in one cell give no sign change and the function states it | M6; spec/rate.yaml | ORA: construct 5 cases, check the result or `NoSolution` |
| D3.18 | `rate` and `irr` return the root of smaller `|r|` when two roots exist on two sides | M6 | PROP and ORA route S |
| D3.19 | Subnormal inputs (f64 5e-324 and f32 1e-45) in each float input do not panic; result is a value, `NoValue` or `InvalidInput` | I1 | CMD loop |
| D3.20 | The largest finite value (`f64::MAX`, `f32::MAX`) in each float input does not panic and gives a finite value or `NoValue` | I1; M4 | CMD loop |
| D3.21 | `-0.0` and `+0.0` give the same result in each float input (bit equal, or equal in value where the spec has a sign) | I1 | CMD loop |
| D3.22 | f32 overflow where f64 is finite: with amounts that overflow only f32 (for example a payment near 1e30 at rate 0.1 for 500 periods; unit amounts do not overflow), `fv` with f32 gives `NoValue` and f64 gives a value; no f32 result is `inf` or NaN | M4 | CMD |
| D3.23 | `value(v)` turns a non-finite result into `NoValue` in every scalar function: no scalar function returns `Ok(inf)` or `Ok(NaN)` | PLAN.md M4 | PROP: 10000 random points, 42 functions |
| D3.24 | `schedule` with `nper = 1` yields one item that pays the principal plus one period of interest; the last payment of a loan with rate 0 is `principal/nper` | spec/schedule.yaml | CMD |
| D3.25 | `schedule` with `rate = 0`, rate near -1 and rate 10 gives a last balance of 0 | spec/schedule.yaml; M9 | CMD |
| D3.26 | `balance_after(k = 0)` gives the principal and `balance_after(k = nper)` gives 0 | spec/balance_after.yaml | CMD |
| D3.27 | `is_row_stochastic` with `tol = 0` accepts exact rows and rejects a row sum of `1 +- EPSILON`; a negative entry gives `false` | spec/is_row_stochastic.yaml | CMD |
| D3.28 | `power` with exponent 0 gives the identity, with exponent 1 gives the matrix | spec/power.yaml | CMD |
| D3.29 | `determinant` of an n=1 matrix gives its entry; of a permutation matrix gives +-1; `inverse` of n=1 is `1/a` | I4 | CMD |
| D3.30 | `stationary_distribution` of a 1-state chain gives `[1]`; the identity chain (two closed classes) gives `Singular` | spec/stationary_distribution.yaml | CMD |
| D3.31 | A pivot test of I7 (`|p| <= n*EPSILON*max|a_ij|`) is exact at the border: a matrix with pivot just above gives a value, just below gives `Singular` | I7 | CMD |
| D3.32 | `declining_balance` stops at salvage: the book value never falls below `salvage` and the sum of all periods is `cost - salvage` | spec/declining_balance.yaml | PROP |
| D3.33 | `sum_of_years_digits` with `life = 1` gives `cost - salvage` in period 1 | spec/sum_of_years_digits.yaml | CMD |

### D4 Properties

| id | statement | input | check |
|---|---|---|---|
| D4.1 | Round trip: `pv(r, n, pmt, fv(r, n, pmt, pv0, w), w)` returns `pv0` (the same TVM equation is solved for the other unknown); the result holds within `4*k_min*eps*scale` | spec/pv.yaml; M10 | PROP, 1000 points |
| D4.2 | `pmt` round trip: `fv(r, n, pmt(r, n, pv, fv0, w), pv, w) = fv0` | spec/pmt.yaml | PROP |
| D4.3 | `nper(r, pmt(r, n, pv, fv, w), pv, fv, w) = n` | spec/nper.yaml | PROP |
| D4.4 | `rate(n, pmt(r, n, pv, fv, w), pv, fv, w) = r` when `r` is the root of smallest `|r|` | spec/rate.yaml | PROP |
| D4.5 | `irr(values)` is a root of `npv`: `npv(irr, values) = 0` within the bound; `mirr` with `finance_rate = reinvest_rate = irr` equals `irr` | spec/irr.yaml, mirr.yaml | PROP |
| D4.6 | `effective_rate(nominal_rate(e, m), m) = e`; `nominal_rate` is increasing in `m`'s inverse: `effective_rate(j, m)` rises with `m` for fixed `j > 0` and tends to `exp(j) - 1` | spec/effective_rate.yaml | PROP |
| D4.7 | `compound_amount` rises with `m` for fixed rate and years and stays below `continuous_amount`; at large `m` they agree | spec/compound_amount.yaml, continuous_amount.yaml | PROP |
| D4.8 | `pv` of `annuity_pv` equals `perpetuity(r)*(1 - (1+r)^-n)`; `annuity_pv` tends to `perpetuity` when `n` grows | spec/annuity_pv.yaml, perpetuity.yaml | PROP |
| D4.9 | `annuity_fv = annuity_pv * (1+r)^n`; the due annuity is the ordinary annuity times `(1+r)` | spec/annuity_fv.yaml | PROP |
| D4.10 | `growing_annuity_pv` with `growth = 0` equals `annuity_pv`; `growing_perpetuity = payment/(rate-growth)` | spec/growing_annuity_pv.yaml | PROP |
| D4.11 | `sinking_fund_payment * annuity_fv(1) = target`; `annuity_fv` of the `sinking_fund_payment` is the target | spec/sinking_fund_payment.yaml | PROP |
| D4.12 | Conservation: sum of `principal` over `schedule` equals the principal; sum of `payment` equals `total_paid`; sum of `interest` equals `total_interest`; `total_paid = principal + total_interest` | spec/schedule.yaml, total_paid.yaml | PROP |
| D4.13 | Each item of `schedule`: `balance_k = balance_{k-1} - principal_k` and `interest_k = rate*balance_{k-1}`; `balance_after(k)` equals the `balance` of item `k` | spec/schedule.yaml, balance_after.yaml | PROP |
| D4.14 | `balance` of `schedule` falls with each period for rate >= 0 and payment > 0; `interest` falls and `principal` rises | spec/schedule.yaml | PROP |
| D4.15 | `ipmt(per) + ppmt(per) = pmt` and `sum of ppmt over 1..=n = -(pv + fv-closing part)`, in the sign rule of the spec | spec/ipmt.yaml, ppmt.yaml | PROP |
| D4.16 | Monotonicity: `fv` rises with `nper` for pv < 0, rate > 0; `pv` of positive flows falls as rate rises; `npv` falls as rate rises for positive flows; `time_to_multiple` falls as rate rises | spec `formula` | PROP |
| D4.17 | `time_to_multiple(r, 2)` times `ln(1+r)` equals `ln 2`; the doubling time is about `70/(100 r)` for small `r` (within 5 per cent at r = 0.02) | spec/time_to_multiple.yaml | PROP |
| D4.18 | Depreciation conservation: the sum over all periods of each of the four methods equals `cost - salvage` (declining methods: until salvage is reached) | spec/depreciation specs | PROP |
| D4.19 | `straight_line` is constant in time; `double_declining_balance` equals `declining_balance` with factor 2; `sum_of_years_digits` is falling in `period` | spec/straight_line.yaml etc. | PROP |
| D4.20 | Matrix identities: `A+B = B+A`; `(AB)C = A(BC)`; `A*I = A`; `power(A, a+b) = power(A,a)*power(A,b)` | spec/add.yaml, multiply.yaml, power.yaml | PROP within the componentwise bound |
| D4.21 | `det(AB) = det(A)*det(B)`; `det(A^T) = det(A)`; `det(inverse(A)) = 1/det(A)`; `inverse(inverse(A)) = A` | spec/determinant.yaml, inverse.yaml | PROP |
| D4.22 | `A * solve(A, b) = b` and `A * inverse(A) = I` within the condition bound | spec/solve.yaml | PROP |
| D4.23 | Closure of probability: every row of `distribution_after(P, start, k)` is a distribution (entries >= 0, sum 1) when `P` is row-stochastic and `start` a distribution | spec/distribution_after.yaml | PROP |
| D4.24 | `stationary_distribution` has entries >= 0, sums to 1 and `pi*P = pi` for regular chains; it is the limit of `distribution_after` as `k` grows | spec/stationary_distribution.yaml | PROP |
| D4.25 | Absorbing chains: each row of `absorption_probabilities` sums to 1 (all mass is absorbed); `expected_steps` is >= 1 and equals the row sum of `fundamental_matrix`; `N` has entries >= 0 and diagonal >= 1 | spec/absorbing specs | PROP |
| D4.26 | Symmetry: `npv` is homogeneous of degree 1 under a common scale c of `values`: `npv(r, c*v) = c*npv(r, v)`; `pmt(pv)` is odd in `(pv, fv)`: `pmt(r,n,-pv,-fv) = -pmt(r,n,pv,fv)` | spec/npv.yaml, pmt.yaml | PROP |
| D4.27 | f32 and f64 agree: for each function, the f32 result equals the f64 result at the f32-rounded inputs within `k_min*eps32*scale` | M1, M8 | ORA at 20 points per function |
| D4.28 | A repeated call with the same input gives a bit-equal result (no hidden state), and `schedule` iterated twice gives the same items | M4 | PROP |

### D5 Bindings agree

| id | statement | input | check |
|---|---|---|---|
| D5.1 | C: each of the 42 functions has `rm_finite_<fn>` (f64) and `rm_finite_<fn>_f32` in capi/include/ricemath_finite_math.h (84 names, `schedule` as the C form the header gives) | PLAN.md C-LIBRARY rows; header | CMD `grep -o 'rm_finite_[a-z_0-9]*' header \| sort -u \| wc -l` and compare with the list |
| D5.2 | C maps the 5 core errors to RM_FINITE_INVALID_INPUT 1, LENGTH_MISMATCH 2, SINGULAR 3, NO_VALUE 4, NO_SOLUTION 5, and has NULL_POINTER 6, PANIC 7, UNKNOWN_ERROR 8; status 0 writes `*out`, other statuses leave a scalar `*out` unchanged | header lines 1-12, 44-52 | CMD: one call per code from a C program |
| D5.3 | C: `when` is RM_FINITE_WHEN_END 0 and RM_FINITE_WHEN_BEGIN 1; another value gives `INVALID_INPUT` | header | CMD |
| D5.4 | C: a null pointer for an input or output gives RM_FINITE_NULL_POINTER and no crash | header | CMD |
| D5.5 | wasm: `wasm/js/finite-math.js` and `finite-math.d.ts` expose each of the 42 functions in both float types and an error class with `status` and `code`, mapping the 5 variants | wasm/js/finite-math.d.ts | CMD `grep -c` of exports; Node call per error |
| D5.6 | wasm: the module's C ABI exports match the C status codes | wasm/src/lib.rs | CMD list exports of the `.wasm` |
| D5.7 | Go pure: each of the 42 functions is an exported `func` in go/ (`go/*.go`) for float32 and float64 | go/ | CMD `grep -n '^func [A-Z]' go/*.go` |
| D5.8 | Go pure maps errors to `ErrInvalidInput`, `ErrLengthMismatch`, `ErrSingular`, `ErrNoValue`, `ErrNoSolution` and the typed `InvalidInputError`, `LengthMismatchError`, `NoValueError`, `NoSolutionError`, with `errors.Is` | go/errors.go | CMD: `errors.Is` per variant |
| D5.9 | Go cgo (go/cgo/) exposes each of the 42 functions and maps C status 1 to 8 to Go errors | go/cgo/finitemathcgo.go | CMD `grep -c 'func [A-Z]'` and a call per status |
| D5.10 | Python ctypes: each of the 42 function names and its `_f32` name is in `ricemath_finite_math.__all__`; the 5 error classes `InvalidInputError`, `LengthMismatchError`, `SingularError`, `NoValueError`, `NoSolutionError` derive from `FiniteMathError`; `When` and `Period` exist | python/ricemath_finite_math/__init__.py, `_errors.py` | CMD `python -c` that lists `__all__` |
| D5.11 | Python ctypes: `__init__.pyi` has a stub for each public name | `__init__.pyi` | CMD: names of the stub against `__all__` |
| D5.12 | pyo3: `python/pyo3/ricemath_finite_math_pyo3.pyi` has each of the 42 functions and its `_f32` form, the 5 error classes below `FiniteMathError`, and `When` | pyi file | CMD `grep -n '^def '` count against 84 |
| D5.13 | pyo3 and ctypes give bit-equal results to the Rust core for the same f64 and f32 inputs | pyo3 and ctypes | CMD: 20 fresh points per function |
| D5.14 | Each binding (C, wasm, Go pure, Go cgo, ctypes, pyo3) replays tests/fixtures/finite.tsv and finite_f32.tsv with the route tolerance, so every fixture row passes | PLAN.md C-LIBRARY-6, WASM-4 | CMD: each binding's replay command, count of rows and of failures (0) |
| D5.15 | Each binding returns for each fixture row of kind `err:<Variant>` the mapped error of that variant | fixture column `y` | CMD in the replay |
| D5.16 | A fresh point (not in the fixture) agrees across all bindings within 1 ulp of the Rust result for the 10 scalar TVM functions | D2 points | CMD |
| D5.17 | Matrix functions in each binding check `LengthMismatch` and `Singular` like Rust | I6, I7 | CMD |
| D5.18 | Surfaces that are not on the base (a binding that an open row adds) are not counted; each surface on the base is named in the report of SVERIF-2 | owner 2026-12-06 | READ |
| D5.19 | Thread test: concurrent calls from the C library give equal results | PLAN.md C-LIBRARY-7 | CMD the thread test and a 8-thread loop |

### D6 Docs

| id | statement | input | check |
|---|---|---|---|
| D6.1 | Each of the 42 functions has a doc comment with units, valid range, a citation and the f32 rule, and one `rust` example | PLAN.md M11; AGENTS.md section 5 | READ `grep -c '^/// ' ` per function; `cargo test --doc` passes |
| D6.2 | The doc of each function says which f32 rule applies: f64 compute and round once, or the caller's number type | owner decision D45 | READ: 42 functions |
| D6.3 | The f32 rule agrees with the code: functions that the docs mark "caller's type" give the f32 result of an f32 evaluation; "compute in f64" functions are within `k_min*eps32` of the rounded f64 | owner D45 | ORA f32 points |
| D6.4 | Each spec has at least one citation with `source`, `locator` and `read` (`direct`, `via` or `none`); `via` has a `via` text; a missing locator is `missing` | AGENTS.md section 4 | CMD `python3 tools/check_specs.py` |
| D6.5 | No citation locator is stated for a source that the spec marks `read: none` or `via` unless the `via` text names the file read | AGENTS.md section 4 | READ: the 42 specs |
| D6.6 | README function table, `docs/validation-report.json` and docs/c-api.md, go.md, python.md, wasm.md list the same 42 functions | docs/ | CMD: names in each file against the list |
| D6.7 | A sentence in PLAN.md or the docs that calls a binding "later" while it is in the base is a doc finding, not a code finding | task text | READ |
| D6.8 | The docs state the sign rule (numpy-financial for tvm; textbook, amounts positive, for annuities and schedule) | PLAN.md L12, L16 | READ |
| D6.9 | No file names a build machine, a development branch or an absolute path of a machine | AGENTS.md 1.5 | CMD a search of the tree (without target/) for absolute home-folder paths finds none |
| D6.10 | The doc of `Error` says what each variant means and the doc of `rate` and `irr` states that two roots in one grid cell are not found | M3, M6 | READ |

### D7 Tests mean what they say

| id | statement | input | check |
|---|---|---|---|
| D7.1 | tests/fixtures/finite.tsv and finite_f32.tsv are made by tools/oracle/gen_fixtures.py: `tools/check_fixtures.py` passes against `tests/fixtures/MANIFEST`, and the header names generator, versions, date and precision | AGENTS.md 2.1, 2.4, 2.6 | CMD `python3 tools/check_fixtures.py` |
| D7.2 | No fixture value is computed by the crate: the generator does not import or call the crate (routes O, S, X use mpmath and numpy only) | AGENTS.md 2.5; M10 | READ `grep -n 'import' tools/oracle/gen_fixtures.py` (a line filter) |
| D7.3 | The number of fixture rows per function is at least 20 and has the hard cases of M9: rates near 0 (1e-12, 1e-9), 1200 and 10000 periods, negative rates to -0.9, rate 10, `err:NoValue` | M9 | CMD `cut -f1 tests/fixtures/finite.tsv \| sort \| uniq -c` and a `grep` per case |
| D7.4 | The k of each fixture row is a power of two and at least the `k_min` of its spec, and no row has a k above 4 times the measured numpy error unless a `FIXTURE-TOLERANCE` line is in the history | M9; AGENTS.md 2.3 | CMD: column `k` against the spec values |
| D7.5 | The tolerance constants in tests/common/mod.rs equal M8 (`k * eps * scale`) and no test widens them with a local multiplier | M8; AGENTS.md 2.6 | READ `grep -n 'tol\|EPS\|eps' tests/*.rs` (lines only) |
| D7.6 | Each of the 42 functions has a test file entry (`tests/<module>.rs`) with route O replay, route P property and every error row | spec `validation` | CMD `grep -c` per spec's `test` path; the file exists for each |
| D7.7 | No test has `#[ignore]` without a reason string; `#[ignore = "..."]` is stated | task text | CMD `grep -rn '#\[ignore' tests src` and check each has `= "`; the same for Go `t.Skip`, Python `skip` |
| D7.8 | The gate runs the Rust tests, doc tests, clippy with the lints of the repository, `cargo fmt --check`, the no_std build, and the spec and fixture checks; the last line is `GATE GREEN` | AGENTS.md; task text | CMD `bash tools/gate.sh \| tail -1` |
| D7.9 | The mutation reports in docs/mutants/ show a bar at or above the one stated by the row, and each missed mutant has a reason | docs/mutants/ | READ the summary lines |
| D7.10 | A test that SVERIF-2 breaks on purpose fails: change one coefficient in a copy of `pv` (sign of the `exp(-x)` branch) and the test of `pv` fails; the same for `ipmt`, `irr` and `inverse` | D2, D7 | CMD in a scratch copy, not in the tree |
| D7.11 | The replay tests of each binding read the same fixture files (no copy that can differ): sha256 of any copy equals the MANIFEST | AGENTS.md 2.4 | CMD `sha256sum` |
| D7.12 | The error-variant tests of each binding check the variant, not just "an error" | D5.2 | READ the test names with a line filter (`grep -n 'fn \|def test\|func Test'`) |
