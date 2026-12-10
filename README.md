# ricemath-finite-math

This crate calculates the time value of money, compound interest, annuities, amortization and depreciation.
It also solves small matrix problems and Markov chain problems.
It is for engineers, scientists, students and developers.
The cash-flow functions use the sign rules and `when` rules of numpy-financial.
The absorbing Markov chain functions use the notation of Kemeny and Snell.

- `no_std`: the default feature `std` is optional.
- No allocation: matrix functions write into slices that you supply.
- No unsafe code in the default build.
- Each function accepts `f32` or `f64`.
- Same bits on every platform: transcendental math goes through `libm`.
- Results are binary floating-point numbers. The crate has no decimal money type and does not round to a cent.

## Install

```sh
cargo add ricemath-finite-math
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-finite-math = "0.1"
```

For `no_std`, set `default-features = false`.

## Example

Calculate the monthly payment of a loan of 200 000 over 15 years at 7.5 % a year.
Cash that you receive is positive. Cash that you pay is negative. Thus the payment is negative.

```rust
use ricemath_finite_math::{Error, When, pmt};

fn main() -> Result<(), Error> {
    let rate = 0.075_f64 / 12.0; // per month, as a fraction
    let months = 180.0;
    let payment = pmt(rate, months, 200_000.0, 0.0, When::End)?;
    assert!((payment + 1_854.024_720_005_461_9).abs() < 1e-9);
    Ok(())
}
```

## What you can calculate

- [Loan payment, future value and present value](docs/guide/loan-payment-future-value-present-value.md) (PMT, FV, PV; time value of money).
- [Interest rate and number of periods](docs/guide/interest-rate-and-number-of-periods.md) (RATE, NPER).
- [Loan amortization schedule](docs/guide/loan-amortization-schedule.md) (interest and principal parts, IPMT, PPMT, remaining balance).
- [Net present value and internal rate of return](docs/guide/net-present-value-and-irr.md) (NPV, IRR, MIRR; discounted cash flow).
- [Compound interest and effective annual rate](docs/guide/compound-interest-and-effective-rate.md) (simple and continuous interest, APR to EAR, doubling time).
- [Annuity and perpetuity](docs/guide/annuity-and-perpetuity.md) (ordinary annuity, annuity due, growing annuity, sinking fund).
- [Depreciation](docs/guide/depreciation.md) (straight line, declining balance, double declining balance, sum of the years' digits).
- [Solve a linear system, determinant and inverse](docs/guide/matrix-solve-determinant-inverse.md) (matrix add, multiply, power; elimination with partial pivoting).
- [Markov chain stationary distribution and absorption](docs/guide/markov-chain-stationary-and-absorbing.md) (steady state, fundamental matrix, expected steps).

## Function index

The crate root has 42 public functions. A rate is a decimal fraction (0.05 is 5 %). "Money" is any one
currency unit. `when` is `When::End` (default) or `When::Begin`. Each function returns a `Result`.

Time value of money functions use the cash-flow sign rule (received positive, paid negative). Annuity,
interest and amortization functions use the textbook convention (amounts positive).

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `fv` | future value (money) | rate (per period), nper (periods), pmt (money per period), pv (money), when | numpy-financial sign rule |
| `pv` | present value (money) | rate (per period), nper (periods), pmt (money per period), fv (money), when | numpy-financial sign rule |
| `pmt` | level payment (money per period) | rate (per period), nper (periods, > 0), pv (money), fv (money), when | loan or savings payment |
| `nper` | number of periods (periods) | rate (per period), pmt (money per period), pv, fv (money), when | may be a fraction |
| `rate` | interest rate (fraction per period) | nper (periods), pmt (money per period), pv, fv (money), when | root with the smallest absolute value found on the search grid |
| `ipmt` | interest part of one payment (money) | rate (per period), per (period number), nper (periods), pv, fv (money), when | `per` starts at 1 |
| `ppmt` | principal part of one payment (money) | rate (per period), per (period number), nper (periods), pv, fv (money), when | `per` starts at 1 |
| `npv` | net present value (money) | rate (per period), values (money, one per period) | first value is at time 0 |
| `irr` | internal rate of return (fraction per period) | values (money, one per period) | needs both signs |
| `mirr` | modified internal rate of return (fraction per period) | values (money), finance_rate, reinvest_rate (per period) | needs both signs |
| `simple_interest` | interest earned (money) | principal (money), rate (per time unit), time (same time unit) | principal * rate * time |
| `compound_amount` | principal plus interest (money) | principal (money), annual_rate (per year), periods_per_year (count), years | compounded m times a year |
| `continuous_amount` | principal plus interest (money) | principal (money), annual_rate (per year), years | continuous compounding |
| `effective_rate` | effective annual rate (fraction per year) | nominal_rate (per year), periods_per_year (count) | APR to EAR |
| `nominal_rate` | nominal annual rate (fraction per year) | effective_rate (per year), periods_per_year (count) | EAR to APR |
| `time_to_multiple` | time to reach a multiple (periods) | rate (per period), multiple (ratio) | multiple 2 is the doubling time |
| `annuity_pv` | present value of an annuity (money) | rate (per period), nper (periods), payment (money), when | ordinary or due |
| `annuity_fv` | future value of an annuity (money) | rate (per period), nper (periods), payment (money), when | ordinary or due |
| `growing_annuity_pv` | present value of a growing annuity (money) | rate, growth (per period), nper (periods), payment (money) | first payment at the end of period 1 |
| `perpetuity` | present value of a perpetuity (money) | rate (per period, > 0), payment (money), when | level payments for ever |
| `growing_perpetuity` | present value of a growing perpetuity (money) | rate, growth (per period, rate > growth), payment (money) | growing payments for ever |
| `sinking_fund_payment` | deposit per period (money) | rate (per period), nper (periods, > 0), future_value (money), when | reaches a target amount |
| `schedule` | iterator of `Period` (payment, interest, principal, balance in money) | rate (per period), nper (count), principal (money) | last balance is exactly 0 |
| `balance_after` | remaining loan balance (money) | rate (per period), nper (count), principal (money), k (payments made) | closed form |
| `total_interest` | interest over the whole loan (money) | rate (per period), nper (count), principal (money) | nper * payment - principal |
| `total_paid` | sum of all payments (money) | rate (per period), nper (count), principal (money) | nper * payment |
| `straight_line` | depreciation per period (money) | cost, salvage (money), life (periods) | (cost - salvage) / life |
| `declining_balance` | depreciation of one period (money) | cost, salvage (money), life, period (count) | the rate is not rounded |
| `double_declining_balance` | depreciation of one period (money) | cost, salvage (money), life, period (count) | rate 2 / life, stops at salvage; no change to straight line |
| `sum_of_years_digits` | depreciation of one period (money) | cost, salvage (money), life, period (count) | SYD method |
| `add` | writes `a + b` (units of the entries) to `out` | rows, cols, a, b (row order) | matrix sum |
| `multiply` | writes `a * b` (product of the entry units) to `out` | m, k, p, a (m x k), b (k x p) | matrix product |
| `power` | writes `a^e` (unitless for a transition matrix) to `out` | n, a (n x n), e (exponent), work (2n²) | repeated squaring |
| `determinant` | determinant (entry unit to the power n) | n, a (n x n), work (n²) | partial pivoting; no singularity error |
| `solve` | writes the solution of `a x = b` to `x` (units of b / units of a) | n, a (n x n), b (n), work (n²) | linear system |
| `inverse` | writes the inverse (1 / entry unit) to `out` | n, a (n x n), work (n²) | matrix inverse |
| `is_row_stochastic` | `bool` (no unit) | n, p (n x n probabilities), tol (probability) | entries and row sums within `tol` |
| `distribution_after` | writes state probabilities (no unit) to `out` | n, p (n x n), start (n), steps (count), work (n) | does not check that `p` is stochastic |
| `stationary_distribution` | writes long-run state probabilities (no unit) to `out` | n, p (n x n), work (2n² + n) | steady state; regularity is not checked |
| `fundamental_matrix` | writes `N = (I - Q)^-1` (expected visits, steps) to `out` | t, q (t x t), work (2t²) | absorbing chain, canonical form |
| `expected_steps` | writes expected steps to absorption (steps) to `out` | t, q (t x t), work (2t² + t) | one value per transient state |
| `absorption_probabilities` | writes `B = N R` (probabilities, no unit) to `out` | t, a, q (t x t), r (t x a), work (3t²) | one row per transient state |

The crate root also exports the types `Period`, `Schedule`, `When`, `Error` and the sealed trait `Float`, and
the constant `VERSION`. The module `batch` (not re-exported at the root) has `simple_interest_batch` and
`straight_line_batch`, which take slices and use a scalar kernel.

## Errors and input rules

Every function returns `Error` (non-exhaustive; it implements `Display` and `core::error::Error`):

| Variant | Returned when |
|---|---|
| `InvalidInput { name, reason }` | An input is NaN, infinite or outside its range: for example a rate of -1 or less (where a rate must be greater than -1), a negative `nper`, `salvage > cost`, a cash flow slice that is too short, a dimension of 0. `simple_interest` and `continuous_amount` take any finite rate. |
| `LengthMismatch { name, expected, found }` | A matrix, output or `work` slice does not have the length that the dimensions need. |
| `Singular` | `solve`, `inverse`, `stationary_distribution` and the absorbing chain functions find a pivot of at most `n * EPSILON * max abs(a_ij)`. |
| `NoValue { reason }` | The inputs are valid but there is no finite value: an overflow, `perpetuity` with `rate <= 0`, `growing_perpetuity` with `rate <= growth`, `time_to_multiple` with rate 0. |
| `NoSolution { reason }` | `rate` or `irr` finds no root, or the cash flows of `irr` or `mirr` do not have both signs. |

`rate` and `irr` search a grid; two roots inside one grid cell are not found.

```rust
use ricemath_finite_math::{Error, irr};

fn main() {
    // All cash flows have one sign, so there is no internal rate of return.
    let result = irr(&[100.0_f64, 50.0]);
    assert!(matches!(result, Err(Error::NoSolution { .. })));
}
```

## Number types and no_std

**f32 and f64.** Each function is generic over the sealed trait `Float`. The type of the inputs selects `f32`
or `f64`.

**no_std.** Without the default feature `std`, the crate is `no_std`. It allocates nothing and has no unsafe
code. Matrix functions write into slices that the caller supplies. Transcendental math goes through `libm`.
Thus the results are the same bits on every platform. To remove the feature, set `default-features = false`.

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) covers 42 functions in both types: 3118 `f64`
rows (348 of them error cases) and 3094 `f32` rows (395 error cases), compared with route O (mpmath at 80
digits). The largest error, in units of `eps * scale` (`scale` is the condition scale of the case), is 7.2 for
`f64` and 11.66 for `f32`, both in `distribution_after`. These are maxima over the test cases, not bounds for
all inputs. Route S (a second mpmath calculation), route X (`numpy.linalg`, matrix results only) and route P
(properties) are further checks. [Per-function pages](docs/validation/) give details.

## Batch API and SIMD

`simple_interest_batch` and `straight_line_batch` take slices and write a slice of `Result` values, one per
lane. A slice with the wrong length gives `BatchError::LengthMismatch`. `multiply`, `power` and
`distribution_after` use the same kernel. Every result has the same bits as the scalar functions. Functions
that call `libm` (`fv`, `pv`, `pmt`, `npv` and the others) stay scalar.

The default build uses scalar kernels and forbids unsafe code. Opt in with
`cargo add ricemath-finite-math --features simd`; unsafe code is confined to the SIMD module enabled by this feature.

With `simd`, the kernels are: AVX2 on x86-64-v3, chosen at run time; NEON on aarch64; scalar everywhere else, and in
`no_std` without the target feature. Set `RICEMATH_FINITE_MATH_BATCH_KERNEL=scalar` to force the scalar
kernel. Measured numbers are in [docs/benchmarks.md](docs/benchmarks.md).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python. Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate for C. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over this crate for WebAssembly and JavaScript. Status: complete, not yet published. The JavaScript package is @ricemath/finite-math: install it with `npm install @ricemath/finite-math`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go. Status: complete, not yet published. See [docs/go.md](docs/go.md).

Install line: `go get ricemath.com/finite-math@latest`. Package page: https://pkg.go.dev/ricemath.com/finite-math

### Perl

The repository of this crate also contains a complete port for Perl. Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel (Office add-in). Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave. Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

| Source | Used for | Read state recorded by the crate |
|---|---|---|
| numpy-financial (NumPy Developers), `numpy_financial/_financial.py`, BSD-3-Clause | `fv`, `pv`, `pmt`, `nper`, `rate`, `ipmt`, `ppmt`, `npv`, `irr`, `mirr` | direct |
| Wheeler, Rathke and Weir (Eds.) (2009), OpenDocument v1.2 Part 2: OpenFormula, Pre-Draft 12, OASIS | `fv`, `pv`, `pmt`, `nper`, `rate`, `ipmt`, `ppmt`, `mirr` | via numpy-financial; not read |
| L. J. Gitman, Principles of Managerial Finance, Brief, 3rd ed., Addison-Wesley, 2003 | `npv`, `irr` | via numpy-financial; not read |
| Kemeny and Snell, Finite Markov Chains, Van Nostrand, 1960 | Markov chain functions | none (not read) |
| Standard textbook formulas of finite mathematics | interest, annuity, amortization, depreciation and matrix functions | none (no textbook read) |

The `spec/` folder holds one specification per function, and `NOTICE` lists third-party material.

The `spec/` folder holds one specification for each function. `NOTICE` lists third-party material.

Licence: `MIT OR Apache-2.0`.
