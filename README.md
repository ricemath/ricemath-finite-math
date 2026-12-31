# ricemath-finite-math

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-math/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-math/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-math/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-math/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-math/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-math/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-math/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-math/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-math/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-math/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-math/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-math/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-math/blob/main/vb/README.md)

`ricemath-finite-math` is a library of ready-made calculations for money and for tables of numbers. It helps with the questions that people ask about loans, savings, interest and the value of equipment. It also helps with chances that change over time, such as the share of customers that move between shops. You use it when you write a program and you want correct answers without writing the formulas yourself. Students, teachers, and people who write business or finance software use it. For example, you give the library a loan of 10 000, a yearly rate of 6 % and 60 monthly payments. It tells you the amount of each payment and how much interest you pay in total. The library gives the same answer on every computer.

A result is a calculation and not professional advice. A qualified person must check it before use.

- `no_std`: the default feature `std` is optional.
- No allocation: matrix functions write into slices that you supply.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- Each function accepts `f32` or `f64`.
- Same bits on every platform: transcendental math goes through `libm`.
- Results are binary floating-point numbers. The crate has no decimal money type and does not round to a cent.
- The cash-flow functions use the sign rules and `when` rules of numpy-financial.
- The absorbing Markov chain functions use the notation of Kemeny and Snell.

## Install

Ada programs can use the [Ada port](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/ada.md), built from the source checkout.

Run this command in your project:

```sh
cargo add ricemath-finite-math
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-finite-math = "0.1"
```

- **Rust version:** 1.85 or newer (edition 2024).
- **Platforms:** the crate has no platform code. The tests run on Linux (x86-64 and aarch64), macOS (Apple arm64) and Windows (x86-64 MSVC). A `no_std` build is checked for `thumbv7em-none-eabihf` and for `wasm32-unknown-unknown`.
- **`no_std`:** set `default-features = false`.
- **SIMD:** the optional feature `simd` is off by default. See [Batch functions and SIMD](#batch-functions-and-simd).
- **Import:** the crate name has underscores in code.

```rust
use ricemath_finite_math::{When, pmt};
```

The release 0.1.2 is on crates.io.

Perl users can install [Math::RiceMath::FiniteMath](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/perl.md) with `cpanm Math::RiceMath::FiniteMath`.

Worked examples from daily work, in Rust and Python, are on the [Worked examples](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/examples.md) page.

## Quick start

Calculate the monthly payment of a loan of 200 000 over 15 years at 7.5 % a year.
Cash that you receive is positive. Cash that you pay is negative. Thus the payment is negative.

```rust
use ricemath_finite_math::{When, pmt};

fn main() {
    let rate = 0.075_f64 / 12.0; // per month, as a fraction
    let payment = pmt(rate, 180.0, 200_000.0, 0.0, When::End)
        .expect("valid inputs");
    println!("monthly payment: {payment}");
}
```

Printed result:

```text
monthly payment: -1854.0247200054766
```

If the inputs have no answer, the function returns an `Error`. This program asks for the internal rate of return of cash flows that have one sign only:

```rust
use ricemath_finite_math::irr;

fn main() {
    match irr(&[100.0_f64, 50.0]) {
        Ok(value) => println!("rate: {value}"),
        Err(error) => println!("error: {error}"),
    }
}
```

Printed result:

```text
error: no solution: cash flows must contain both positive and negative values
```

## Functions

The crate root has 42 public functions. A rate is a decimal fraction (0.05 is 5 %). "Money" is any one
currency unit. `when` is `When::End` (default) or `When::Begin`. Each function returns a `Result`.

Time value of money functions use the cash-flow sign rule (received positive, paid negative). Annuity,
interest and amortization functions use the textbook convention (amounts positive).

Each function works with `f32` and with `f64`. In the signatures, `T` stands for one of these two types.
Each name below links to its section.

- [`fv`](#fv): returns future value (money); inputs rate (per period), nper (periods), pmt (money per period), pv (money), when. Numpy-financial sign rule.
- [`pv`](#pv): returns present value (money); inputs rate (per period), nper (periods), pmt (money per period), fv (money), when. Numpy-financial sign rule.
- [`pmt`](#pmt): returns level payment (money per period); inputs rate (per period), nper (periods, > 0), pv (money), fv (money), when. Loan or savings payment.
- [`nper`](#nper): returns number of periods (periods); inputs rate (per period), pmt (money per period), pv, fv (money), when. May be a fraction.
- [`rate`](#rate): returns interest rate (fraction per period); inputs nper (periods), pmt (money per period), pv, fv (money), when. Root with the smallest absolute value found on the search grid.
- [`ipmt`](#ipmt): returns interest part of one payment (money); inputs rate (per period), per (period number), nper (periods), pv, fv (money), when. `per` starts at 1.
- [`ppmt`](#ppmt): returns principal part of one payment (money); inputs rate (per period), per (period number), nper (periods), pv, fv (money), when. `per` starts at 1.
- [`npv`](#npv): returns net present value (money); inputs rate (per period), values (money, one per period). First value is at time 0.
- [`irr`](#irr): returns internal rate of return (fraction per period); inputs values (money, one per period). Needs both signs.
- [`mirr`](#mirr): returns modified internal rate of return (fraction per period); inputs values (money), finance_rate, reinvest_rate (per period). Needs both signs.
- [`simple_interest`](#simple_interest): returns interest earned (money); inputs principal (money), rate (per time unit), time (same time unit). Principal * rate * time.
- [`compound_amount`](#compound_amount): returns principal plus interest (money); inputs principal (money), annual_rate (per year), periods_per_year (count), years. Compounded m times a year.
- [`continuous_amount`](#continuous_amount): returns principal plus interest (money); inputs principal (money), annual_rate (per year), years. Continuous compounding.
- [`effective_rate`](#effective_rate): returns effective annual rate (fraction per year); inputs nominal_rate (per year), periods_per_year (count). APR to EAR.
- [`nominal_rate`](#nominal_rate): returns nominal annual rate (fraction per year); inputs effective_rate (per year), periods_per_year (count). EAR to APR.
- [`time_to_multiple`](#time_to_multiple): returns time to reach a multiple (periods); inputs rate (per period), multiple (ratio). Multiple 2 is the doubling time.
- [`annuity_pv`](#annuity_pv): returns present value of an annuity (money); inputs rate (per period), nper (periods), payment (money), when. Ordinary or due.
- [`annuity_fv`](#annuity_fv): returns future value of an annuity (money); inputs rate (per period), nper (periods), payment (money), when. Ordinary or due.
- [`growing_annuity_pv`](#growing_annuity_pv): returns present value of a growing annuity (money); inputs rate, growth (per period), nper (periods), payment (money). First payment at the end of period 1.
- [`perpetuity`](#perpetuity): returns present value of a perpetuity (money); inputs rate (per period, > 0), payment (money), when. Level payments for ever.
- [`growing_perpetuity`](#growing_perpetuity): returns present value of a growing perpetuity (money); inputs rate, growth (per period, rate > growth), payment (money). Growing payments for ever.
- [`sinking_fund_payment`](#sinking_fund_payment): returns deposit per period (money); inputs rate (per period), nper (periods, > 0), future_value (money), when. Reaches a target amount.
- [`schedule`](#schedule): returns iterator of `Period` (payment, interest, principal, balance in money); inputs rate (per period), nper (count), principal (money). Last balance is exactly 0.
- [`balance_after`](#balance_after): returns remaining loan balance (money); inputs rate (per period), nper (count), principal (money), k (payments made). Closed form.
- [`total_interest`](#total_interest): returns interest over the whole loan (money); inputs rate (per period), nper (count), principal (money). Nper * payment - principal.
- [`total_paid`](#total_paid): returns sum of all payments (money); inputs rate (per period), nper (count), principal (money). Nper * payment.
- [`straight_line`](#straight_line): returns depreciation per period (money); inputs cost, salvage (money), life (periods). (cost - salvage) / life.
- [`declining_balance`](#declining_balance): returns depreciation of one period (money); inputs cost, salvage (money), life, period (count). The rate is not rounded.
- [`double_declining_balance`](#double_declining_balance): returns depreciation of one period (money); inputs cost, salvage (money), life, period (count). Rate 2 / life, stops at salvage; no change to straight line.
- [`sum_of_years_digits`](#sum_of_years_digits): returns depreciation of one period (money); inputs cost, salvage (money), life, period (count). SYD method.
- [`add`](#add): returns writes `a + b` (units of the entries) to `out`; inputs rows, cols, a, b (row order). Matrix sum.
- [`multiply`](#multiply): returns writes `a * b` (product of the entry units) to `out`; inputs m, k, p, a (m x k), b (k x p). Matrix product.
- [`power`](#power): returns writes `a^e` (unitless for a transition matrix) to `out`; inputs n, a (n x n), e (exponent), work (2n²). Repeated squaring.
- [`determinant`](#determinant): returns determinant (entry unit to the power n); inputs n, a (n x n), work (n²). Partial pivoting; no singularity error.
- [`solve`](#solve): returns writes the solution of `a x = b` to `x` (units of b / units of a); inputs n, a (n x n), b (n), work (n²). Linear system.
- [`inverse`](#inverse): returns writes the inverse (1 / entry unit) to `out`; inputs n, a (n x n), work (n²). Matrix inverse.
- [`is_row_stochastic`](#is_row_stochastic): returns `bool` (no unit); inputs n, p (n x n probabilities), tol (probability). Entries and row sums within `tol`.
- [`distribution_after`](#distribution_after): returns writes state probabilities (no unit) to `out`; inputs n, p (n x n), start (n), steps (count), work (n). Does not check that `p` is stochastic.
- [`stationary_distribution`](#stationary_distribution): returns writes long-run state probabilities (no unit) to `out`; inputs n, p (n x n), work (2n² + n). Steady state; regularity is not checked.
- [`fundamental_matrix`](#fundamental_matrix): returns writes `N = (I - Q)^-1` (expected visits, steps) to `out`; inputs t, q (t x t), work (2t²). Absorbing chain, canonical form.
- [`expected_steps`](#expected_steps): returns writes expected steps to absorption (steps) to `out`; inputs t, q (t x t), work (2t² + t). One value per transient state.
- [`absorption_probabilities`](#absorption_probabilities): returns writes `B = N R` (probabilities, no unit) to `out`; inputs t, a, q (t x t), r (t x a), work (3t²). One row per transient state.

### Guides

These pages show how to choose the function for a question:

- [Loan payment, future value and present value](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/loan-payment-future-value-present-value.md) (PMT, FV, PV; time value of money).
- [Interest rate and number of periods](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/interest-rate-and-number-of-periods.md) (RATE, NPER).
- [Loan amortization schedule](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/loan-amortization-schedule.md) (interest and principal parts, IPMT, PPMT, remaining balance).
- [Net present value and internal rate of return](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/net-present-value-and-irr.md) (NPV, IRR, MIRR; discounted cash flow).
- [Compound interest and effective annual rate](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/compound-interest-and-effective-rate.md) (simple and continuous interest, APR to EAR, doubling time).
- [Annuity and perpetuity](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/annuity-and-perpetuity.md) (ordinary annuity, annuity due, growing annuity, sinking fund).
- [Depreciation](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/depreciation.md) (straight line, declining balance, double declining balance, sum of the years' digits).
- [Solve a linear system, determinant and inverse](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/matrix-solve-determinant-inverse.md) (matrix add, multiply, power; elimination with partial pivoting).
- [Markov chain stationary distribution and absorption](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/markov-chain-stationary-and-absorbing.md) (steady state, fundamental matrix, expected steps).

### `fv`

- **In plain words:** Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
- **Call:**

```rust
pub fn fv<T: Float>(
    rate: T,
    nper: T,
    pmt: T,
    pv: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, 0 or more |
| `pmt` | `T` | money | Payment in each period. Paid is negative, received is positive. | finite |
| `pv` | `T` | money | Present value, at time 0. | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (money): the future value. It follows the sign rule.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::{When, fv};
let value = fv(0.05_f64, 10.0, -100.0, 0.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
1257.7892535548829
```

- **Method:** The closed-form annuity equation of numpy-financial, with a stable form near a rate of 0.

`When` has two values. `When::End` (the default) means that a payment falls at the end of its period. `When::Begin` means that it falls at the start. The type is `Copy` and has `Default`.

### `pv`

- **In plain words:** Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
- **Call:**

```rust
pub fn pv<T: Float>(
    rate: T,
    nper: T,
    pmt: T,
    fv: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, 0 or more |
| `pmt` | `T` | money | Payment in each period. Paid is negative, received is positive. | finite |
| `fv` | `T` | money | Future value, at the end. | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (money): the present value. It follows the sign rule.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::{When, pv};
let value = pv(0.05_f64, 10.0, -100.0, 0.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
772.1734929184812
```

- **Method:** The closed-form annuity equation of numpy-financial, solved for the present value.

### `pmt`

- **In plain words:** Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
- **Call:**

```rust
pub fn pmt<T: Float>(
    rate: T,
    nper: T,
    pv: T,
    fv: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, greater than 0 |
| `pv` | `T` | money | Present value. A loan that you receive is positive. | finite |
| `fv` | `T` | money | Future value, at the end. Use 0 to pay a loan off fully. | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (money per period): the level payment. A payment that you make is negative.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::{When, pmt};
let value = pmt(0.01_f64, 12.0, 1000.0, 0.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
-88.8487886783417
```

- **Method:** The annuity equation of numpy-financial, solved for the payment.

### `nper`

- **In plain words:** Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
- **Call:**

```rust
pub fn nper<T: Float>(
    rate: T,
    pmt: T,
    pv: T,
    fv: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `pmt` | `T` | money | Payment in each period. | finite |
| `pv` | `T` | money | Present value. | finite |
| `fv` | `T` | money | Future value. | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (periods): the number of periods. It can be a fraction.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::{When, nper};
let value = nper(0.01_f64, -100.0, 1000.0, 0.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
10.588644459423234
```

- **Method:** The annuity equation of numpy-financial, solved for the number of periods with a logarithm.

### `rate`

- **In plain words:** Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
- **Call:**

```rust
pub fn rate<T: Float>(
    nper: T,
    pmt: T,
    pv: T,
    fv: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, greater than 0 |
| `pmt` | `T` | money | Payment in each period. | finite |
| `pv` | `T` | money | Present value. | finite |
| `fv` | `T` | money | Future value. | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (fraction per period): the interest rate. If the equation has more than one root, the function returns the root with the smallest absolute value that it finds on its search grid.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoSolution`: The search finds no root on its grid. Two roots inside one grid cell are not found. Correct: Check the signs of `pmt`, `pv` and `fv`. Change the values.

- **Example:**

```rust
use ricemath_finite_math::{When, rate};
let value = rate(12.0_f64, -100.0, 1000.0, 0.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
0.029228540769133695
```

- **Method:** A search for the root of the annuity equation on a grid, then refinement of the root.

### `ipmt`

- **In plain words:** Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
- **Call:**

```rust
pub fn ipmt<T: Float>(
    rate: T,
    per: u32,
    nper: T,
    pv: T,
    fv: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `per` | `u32` | period number | Payment to look at. The first payment is 1. | 1 or more |
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, greater than 0 |
| `pv` | `T` | money | Present value. A loan that you receive is positive. | finite |
| `fv` | `T` | money | Future value, at the end. | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (money): the interest part of payment number `per`. It follows the sign rule.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::{When, ipmt};
let value = ipmt(0.01_f64, 1, 12.0, 1000.0, 0.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
-10
```

- **Method:** The interest on the balance before the payment, from the equations of numpy-financial.

### `ppmt`

- **In plain words:** Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
- **Call:**

```rust
pub fn ppmt<T: Float>(
    rate: T,
    per: u32,
    nper: T,
    pv: T,
    fv: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `per` | `u32` | period number | Payment to look at. The first payment is 1. | 1 or more |
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, greater than 0 |
| `pv` | `T` | money | Present value. A loan that you receive is positive. | finite |
| `fv` | `T` | money | Future value, at the end. | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (money): the principal part of payment number `per`. It follows the sign rule.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::{When, ppmt};
let value = ppmt(0.01_f64, 1, 12.0, 1000.0, 0.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
-78.8487886783417
```

- **Method:** The payment (`pmt`) minus the interest part (`ipmt`).

### `npv`

- **In plain words:** Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
- **Call:**

```rust
pub fn npv<T: Float>(rate: T, values: &[T]) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `values` | `&[T]` | money, one per period | Cash flows. The first value is at time 0. | finite |

- **Result:** `T` (money): the net present value.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::npv;
let value = npv(0.1_f64, &[-1000.0, 300.0, 400.0, 500.0]).unwrap();
println!("{value}");
```

Printed result:

```text
-21.036814425244188
```

- **Method:** The sum of each cash flow divided by `(1 + rate)` to the power of its period number.

### `irr`

- **In plain words:** Tells you the return of a project: the rate at which its payments and receipts cancel out.
- **Call:**

```rust
pub fn irr<T: Float>(values: &[T]) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `&[T]` | money, one per period | Cash flows. They need at least one positive and one negative value. | finite, 2 values or more |

- **Result:** `T` (fraction per period): the internal rate of return.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoSolution`: All cash flows have one sign, or the search finds no root. Two roots inside one grid cell are not found. Correct: Give the function cash flows of both signs.

- **Example:**

```rust
use ricemath_finite_math::irr;
let value = irr(&[-1000.0_f64, 300.0, 400.0, 500.0]).unwrap();
println!("{value}");
```

Printed result:

```text
0.08896339469334993
```

- **Method:** A search for the rate at which the net present value is 0, on a grid, then refinement.

### `mirr`

- **In plain words:** Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
- **Call:**

```rust
pub fn mirr<T: Float>(
    values: &[T],
    finance_rate: T,
    reinvest_rate: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `&[T]` | money, one per period | Cash flows. They need at least one positive and one negative value. | finite, 2 values or more |
| `finance_rate` | `T` | fraction per period | Rate that you pay on the money that you borrow. | finite, greater than -1 |
| `reinvest_rate` | `T` | fraction per period | Rate that you earn on the money that you reinvest. | finite, greater than -1 |

- **Result:** `T` (fraction per period): the modified internal rate of return.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoSolution`: The cash flows do not have both signs. Correct: Give the function cash flows of both signs.

- **Example:**

```rust
use ricemath_finite_math::mirr;
let value =
    mirr(&[-1000.0_f64, 300.0, 400.0, 500.0], 0.08, 0.10).unwrap();
println!("{value}");
```

Printed result:

```text
0.09223177108014065
```

- **Method:** The ratio of the future value of the receipts to the present value of the payments, to the power of 1 over the number of periods, minus 1.

### `simple_interest`

- **In plain words:** Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
- **Call:**

```rust
pub fn simple_interest<T: Float>(
    principal: T,
    rate: T,
    time: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `T` | money | Amount of the loan, or amount at the start. | finite |
| `rate` | `T` | fraction per time unit | Rate for one time unit. | finite, any sign |
| `time` | `T` | time units | Time. Use the same unit as the rate. | finite, 0 or more |

- **Result:** `T` (money): the interest earned.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::simple_interest;
let value = simple_interest(1000.0_f64, 0.05, 2.0).unwrap();
println!("{value}");
```

Printed result:

```text
100
```

- **Method:** Principal times rate times time.

### `compound_amount`

- **In plain words:** Tells you how much money you have after interest is added to the amount again and again.
- **Call:**

```rust
pub fn compound_amount<T: Float>(
    principal: T,
    annual_rate: T,
    periods_per_year: u32,
    years: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `T` | money | Amount of the loan, or amount at the start. | finite |
| `annual_rate` | `T` | fraction per year | Nominal yearly rate. | finite, and `annual_rate / periods_per_year` greater than -1 |
| `periods_per_year` | `u32` | count | How many times a year the interest is added. | 1 or more |
| `years` | `T` | years | Time. | finite, 0 or more |

- **Result:** `T` (money): the principal plus the interest.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::compound_amount;
let value = compound_amount(1000.0_f64, 0.06, 12, 1.0).unwrap();
println!("{value}");
```

Printed result:

```text
1061.6778118644995
```

- **Method:** Principal times `(1 + annual_rate / m)` to the power of `m * years`, where `m` is `periods_per_year`.

### `continuous_amount`

- **In plain words:** Tells you how much money you have when interest is added at every moment.
- **Call:**

```rust
pub fn continuous_amount<T: Float>(
    principal: T,
    annual_rate: T,
    years: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `principal` | `T` | money | Amount of the loan, or amount at the start. | finite |
| `annual_rate` | `T` | fraction per year | Yearly rate. | finite, any sign |
| `years` | `T` | years | Time. | finite, 0 or more |

- **Result:** `T` (money): the principal plus the interest.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::continuous_amount;
let value = continuous_amount(1000.0_f64, 0.06, 1.0).unwrap();
println!("{value}");
```

Printed result:

```text
1061.8365465453596
```

- **Method:** Principal times `e` to the power of `annual_rate * years`.

### `effective_rate`

- **In plain words:** Tells you the real yearly rate that you get when interest is added several times a year.
- **Call:**

```rust
pub fn effective_rate<T: Float>(
    nominal_rate: T,
    periods_per_year: u32,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal_rate` | `T` | fraction per year | Nominal yearly rate (APR). | finite, and `nominal_rate / periods_per_year` greater than -1 |
| `periods_per_year` | `u32` | count | How many times a year the interest is added. | 1 or more |

- **Result:** `T` (fraction per year): the effective annual rate (EAR).

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::effective_rate;
let value = effective_rate(0.06_f64, 12).unwrap();
println!("{value}");
```

Printed result:

```text
0.06167781186449957
```

- **Method:** `(1 + nominal_rate / m)` to the power of `m`, minus 1.

### `nominal_rate`

- **In plain words:** Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
- **Call:**

```rust
pub fn nominal_rate<T: Float>(
    effective_rate: T,
    periods_per_year: u32,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effective_rate` | `T` | fraction per year | Effective annual rate (EAR). | finite, greater than -1 |
| `periods_per_year` | `u32` | count | How many times a year the interest is added. | 1 or more |

- **Result:** `T` (fraction per year): the nominal annual rate (APR).

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::nominal_rate;
let value = nominal_rate(0.061_677_811_864_499_6_f64, 12).unwrap();
println!("{value}");
```

Printed result:

```text
0.06000000000000003
```

- **Method:** `m` times `(1 + effective_rate)` to the power of `1 / m`, minus 1.

### `time_to_multiple`

- **In plain words:** Tells you how long it takes for money to double, triple or grow by any other factor.
- **Call:**

```rust
pub fn time_to_multiple<T: Float>(
    rate: T,
    multiple: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `multiple` | `T` | ratio | How many times the amount must grow. 2 gives the doubling time. | finite, greater than 0 |

- **Result:** `T` (periods): the time to reach the multiple.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The rate is 0, so the amount never grows, or the result is not finite. Correct: Use a rate other than 0.

- **Example:**

```rust
use ricemath_finite_math::time_to_multiple;
let value = time_to_multiple(0.07_f64, 2.0).unwrap();
println!("{value}");
```

Printed result:

```text
10.244768351058719
```

- **Method:** The logarithm of `multiple` divided by the logarithm of `1 + rate`.

### `annuity_pv`

- **In plain words:** Tells you what a series of equal payments is worth today.
- **Call:**

```rust
pub fn annuity_pv<T: Float>(
    rate: T,
    nper: T,
    payment: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, 0 or more |
| `payment` | `T` | money | Level payment in each period (positive). | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (money): the present value of the annuity.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::{When, annuity_pv};
let value = annuity_pv(0.05_f64, 10.0, 100.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
772.1734929184812
```

- **Method:** The textbook formula `payment * (1 - (1 + rate)^-nper) / rate`, times `1 + rate` for `When::Begin`.

### `annuity_fv`

- **In plain words:** Tells you how much a series of equal payments grows to by the end.
- **Call:**

```rust
pub fn annuity_fv<T: Float>(
    rate: T,
    nper: T,
    payment: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, 0 or more |
| `payment` | `T` | money | Level payment in each period (positive). | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (money): the future value of the annuity.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::{When, annuity_fv};
let value = annuity_fv(0.05_f64, 10.0, 100.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
1257.7892535548829
```

- **Method:** The textbook formula `payment * ((1 + rate)^nper - 1) / rate`, times `1 + rate` for `When::Begin`.

### `growing_annuity_pv`

- **In plain words:** Tells you what a series of payments is worth today when each payment is larger than the one before.
- **Call:**

```rust
pub fn growing_annuity_pv<T: Float>(
    rate: T,
    growth: T,
    nper: T,
    payment: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `growth` | `T` | fraction per period | Growth rate of the payment in each period. | finite, greater than -1 |
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, 0 or more |
| `payment` | `T` | money | First payment. It is paid at the end of period 1. | finite |

- **Result:** `T` (money): the present value of the growing annuity.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::growing_annuity_pv;
let value = growing_annuity_pv(0.08_f64, 0.03, 10.0, 100.0).unwrap();
println!("{value}");
```

Printed result:

```text
755.0133691149123
```

- **Method:** The textbook formula of a growing annuity: the first payment times `(1 - ((1 + g) / (1 + r))^nper) / (r - g)`.

### `perpetuity`

- **In plain words:** Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
- **Call:**

```rust
pub fn perpetuity<T: Float>(
    rate: T,
    payment: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. | finite, greater than 0 |
| `payment` | `T` | money | Level payment in each period. | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (money): the present value of the perpetuity.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The rate is 0 or less, so the value is not finite. Correct: Use a rate greater than 0.

- **Example:**

```rust
use ricemath_finite_math::{When, perpetuity};
let value = perpetuity(0.05_f64, 100.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
2000
```

- **Method:** The payment divided by the rate, times `1 + rate` for `When::Begin`.

### `growing_perpetuity`

- **In plain words:** Tells you what a never-ending payment that grows each period is worth today.
- **Call:**

```rust
pub fn growing_perpetuity<T: Float>(
    rate: T,
    growth: T,
    payment: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. | finite, greater than `growth` |
| `growth` | `T` | fraction per period | Growth rate of the payment in each period. | finite, greater than -1 |
| `payment` | `T` | money | First payment. It is paid at the end of period 1. | finite |

- **Result:** `T` (money): the present value of the growing perpetuity.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The rate is not greater than the growth, so the value is not finite. Correct: Use a rate that is greater than the growth.

- **Example:**

```rust
use ricemath_finite_math::growing_perpetuity;
let value = growing_perpetuity(0.08_f64, 0.03, 100.0).unwrap();
println!("{value}");
```

Printed result:

```text
2000
```

- **Method:** The first payment divided by `rate - growth`.

### `sinking_fund_payment`

- **In plain words:** Tells you how much to save in each period to reach a target amount.
- **Call:**

```rust
pub fn sinking_fund_payment<T: Float>(
    rate: T,
    nper: T,
    future_value: T,
    when: When,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `T` | periods | Number of periods. It can be a fraction. | finite, greater than 0 |
| `future_value` | `T` | money | Amount that you want at the end. | finite |
| `when` | `When` | none | `When::End`: payments at the end of each period. `When::Begin`: at the start. | two values |

- **Result:** `T` (money per period): the deposit in each period.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::{When, sinking_fund_payment};
let value =
    sinking_fund_payment(0.05_f64, 10.0, 10_000.0, When::End).unwrap();
println!("{value}");
```

Printed result:

```text
795.0457496545671
```

- **Method:** The target amount times `rate / ((1 + rate)^nper - 1)`, divided by `1 + rate` for `When::Begin`.

### `schedule`

- **In plain words:** Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
- **Call:**

```rust
pub fn schedule<T: Float>(
    rate: T,
    nper: u32,
    principal: T,
) -> Result<Schedule<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `u32` | payments | Number of payments of the loan. | 1 or more |
| `principal` | `T` | money | Amount of the loan, or amount at the start. | finite |

- **Result:** `Schedule<T>`: an iterator that gives one `Period<T>` for each payment. It allocates nothing. The last balance is exactly 0.

`Period<T>` has these fields (`Copy`, `Debug`, `PartialEq`):

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `number` | `u32` | payment number | Period number. The first is 1. |
| `payment` | `T` | money | Payment, with interest and principal. |
| `interest` | `T` | money | Interest charged on the balance before the payment. |
| `principal` | `T` | money | Principal paid back in this period. |
| `balance` | `T` | money | Balance after this payment. |

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::schedule;
for period in schedule(0.01_f64, 3, 1000.0).unwrap() {
    println!("{period:?}");
}
```

Printed result:

```text
Period { number: 1, payment: 340.02211148146927, interest: 10.0, principal: 330.02211148146927, balance: 669.9778885185308 }
Period { number: 2, payment: 340.02211148146927, interest: 6.699778885185308, principal: 333.32233259628396, balance: 336.6555559222468 }
Period { number: 3, payment: 340.02211148146927, interest: 3.366555559222468, principal: 336.6555559222468, balance: 0.0 }
```

- **Method:** The level payment of an amortizing loan; each period uses the balance of the closed form, so rounding does not build up.

### `balance_after`

- **In plain words:** Tells you how much you still owe on a loan after some payments.
- **Call:**

```rust
pub fn balance_after<T: Float>(
    rate: T,
    nper: u32,
    principal: T,
    k: u32,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `u32` | payments | Number of payments of the loan. | 1 or more |
| `principal` | `T` | money | Amount of the loan, or amount at the start. | finite |
| `k` | `u32` | payments | Payments made so far. | 0 to `nper` |

- **Result:** `T` (money): the balance after `k` payments.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::balance_after;
let value = balance_after(0.01_f64, 12, 1000.0, 6).unwrap();
println!("{value}");
```

Printed result:

```text
514.9210645801995
```

- **Method:** The closed form of the balance of an amortizing loan.

### `total_interest`

- **In plain words:** Tells you how much interest you pay over the whole life of a loan.
- **Call:**

```rust
pub fn total_interest<T: Float>(
    rate: T,
    nper: u32,
    principal: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `u32` | payments | Number of payments of the loan. | 1 or more |
| `principal` | `T` | money | Amount of the loan, or amount at the start. | finite |

- **Result:** `T` (money): the interest over the whole loan.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::total_interest;
let value = total_interest(0.01_f64, 12, 1000.0).unwrap();
println!("{value}");
```

Printed result:

```text
66.18546414010052
```

- **Method:** `nper` times the payment, minus the principal.

### `total_paid`

- **In plain words:** Tells you the total of all payments of a loan.
- **Call:**

```rust
pub fn total_paid<T: Float>(
    rate: T,
    nper: u32,
    principal: T,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rate` | `T` | fraction per period | Interest rate of one period. 0.05 is 5 %. | finite, greater than -1 |
| `nper` | `u32` | payments | Number of payments of the loan. | 1 or more |
| `principal` | `T` | money | Amount of the loan, or amount at the start. | finite |

- **Result:** `T` (money): the sum of all payments.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::total_paid;
let value = total_paid(0.01_f64, 12, 1000.0).unwrap();
println!("{value}");
```

Printed result:

```text
1066.1854641401005
```

- **Method:** `nper` times the payment.

### `straight_line`

- **In plain words:** Tells you the loss of value of an asset in each period when it loses the same amount every period.
- **Call:**

```rust
pub fn straight_line<T: Float>(
    cost: T,
    salvage: T,
    life: u32,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `T` | money | Cost of the asset. | finite, greater than 0 |
| `salvage` | `T` | money | Value of the asset at the end of its life. | finite, 0 or more, not more than `cost` |
| `life` | `u32` | periods | Life of the asset, in periods. | 1 or more |

- **Result:** `T` (money): the depreciation in each period.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit (for example `salvage` is more than `cost`, or `period` is more than `life`). Correct: Change that input to a value inside the limit in the Inputs table.

- **Example:**

```rust
use ricemath_finite_math::straight_line;
let value = straight_line(10_000.0_f64, 1000.0, 5).unwrap();
println!("{value}");
```

Printed result:

```text
1800
```

- **Method:** `(cost - salvage) / life`.

### `declining_balance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
- **Call:**

```rust
pub fn declining_balance<T: Float>(
    cost: T,
    salvage: T,
    life: u32,
    period: u32,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `T` | money | Cost of the asset. | finite, greater than 0 |
| `salvage` | `T` | money | Value of the asset at the end of its life. | finite, 0 or more, not more than `cost` |
| `life` | `u32` | periods | Life of the asset, in periods. | 1 or more |
| `period` | `u32` | period number | Period to calculate. The first period is 1. | 1 to `life` |

- **Result:** `T` (money): the depreciation of that period. The rate is not rounded.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit (for example `salvage` is more than `cost`, or `period` is more than `life`). Correct: Change that input to a value inside the limit in the Inputs table.
  - `NoValue`: The inputs are valid, but the result is not a finite number (for example an overflow). Correct: Use smaller values.

- **Example:**

```rust
use ricemath_finite_math::declining_balance;
let value = declining_balance(10_000.0_f64, 1000.0, 5, 1).unwrap();
println!("{value}");
```

Printed result:

```text
3690.4265551980675
```

- **Method:** A fixed rate of `1 - (salvage / cost)^(1 / life)` on the book value of the start of the period.

### `double_declining_balance`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
- **Call:**

```rust
pub fn double_declining_balance<T: Float>(
    cost: T,
    salvage: T,
    life: u32,
    period: u32,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `T` | money | Cost of the asset. | finite, greater than 0 |
| `salvage` | `T` | money | Value of the asset at the end of its life. | finite, 0 or more, not more than `cost` |
| `life` | `u32` | periods | Life of the asset, in periods. | 1 or more |
| `period` | `u32` | period number | Period to calculate. The first period is 1. | 1 to `life` |

- **Result:** `T` (money): the depreciation of that period. It stops at the salvage value.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit (for example `salvage` is more than `cost`, or `period` is more than `life`). Correct: Change that input to a value inside the limit in the Inputs table.

- **Example:**

```rust
use ricemath_finite_math::double_declining_balance;
let value =
    double_declining_balance(10_000.0_f64, 1000.0, 5, 1).unwrap();
println!("{value}");
```

Printed result:

```text
4000
```

- **Method:** A rate of `2 / life` on the book value of the start of the period; the value never goes below `salvage`. There is no switch to straight line.

### `sum_of_years_digits`

- **In plain words:** Tells you the loss of value of an asset in one period when it loses more in the early years.
- **Call:**

```rust
pub fn sum_of_years_digits<T: Float>(
    cost: T,
    salvage: T,
    life: u32,
    period: u32,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cost` | `T` | money | Cost of the asset. | finite, greater than 0 |
| `salvage` | `T` | money | Value of the asset at the end of its life. | finite, 0 or more, not more than `cost` |
| `life` | `u32` | periods | Life of the asset, in periods. | 1 or more |
| `period` | `u32` | period number | Period to calculate. The first period is 1. | 1 to `life` |

- **Result:** `T` (money): the depreciation of that period.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit (for example `salvage` is more than `cost`, or `period` is more than `life`). Correct: Change that input to a value inside the limit in the Inputs table.

- **Example:**

```rust
use ricemath_finite_math::sum_of_years_digits;
let value = sum_of_years_digits(10_000.0_f64, 1000.0, 5, 1).unwrap();
println!("{value}");
```

Printed result:

```text
3000
```

- **Method:** `(cost - salvage)` times `(life - period + 1)` divided by `life * (life + 1) / 2`.

### `add`

- **In plain words:** Adds two tables of numbers, cell by cell.
- **Call:**

```rust
pub fn add<T: Float>(
    rows: usize,
    cols: usize,
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rows` | `usize` | count | Number of rows. | 1 or more |
| `cols` | `usize` | count | Number of columns. | 1 or more |
| `a` | `&[T]` | entry unit | First matrix. | length `rows * cols` |
| `b` | `&[T]` | entry unit | Second matrix. | length `rows * cols` |
| `out` | `&mut [T]` | entry unit | Receives `a + b`. | length `rows * cols` |

- **Result:** Nothing (`()`). The function writes `a + b` to `out`, with the units of the entries. A matrix is a flat slice, row by row: entry (i, j) of an `r x c` matrix is at index `i * c + j`.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.

- **Example:**

```rust
use ricemath_finite_math::add;
let a = [1.0_f64, 2.0, 3.0, 4.0];
let b = [10.0, 20.0, 30.0, 40.0];
let mut out = [0.0; 4];
add(2, 2, &a, &b, &mut out).unwrap();
println!("{out:?}");
```

Printed result:

```text
[11.0, 22.0, 33.0, 44.0]
```

- **Method:** Entry-by-entry sum.

### `multiply`

- **In plain words:** Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
- **Call:**

```rust
pub fn multiply<T: Float>(
    m: usize,
    k: usize,
    p: usize,
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `usize` | count | Rows of `a`. | 1 or more |
| `k` | `usize` | count | Columns of `a` and rows of `b`. | 1 or more |
| `p` | `usize` | count | Columns of `b`. | 1 or more |
| `a` | `&[T]` | entry unit | Matrix `m x k`. | length `m * k` |
| `b` | `&[T]` | entry unit | Matrix `k x p`. | length `k * p` |
| `out` | `&mut [T]` | entry unit | Receives `a * b` (`m x p`). | length `m * p` |

- **Result:** Nothing (`()`). The function writes the product `a * b` to `out`. The unit is the product of the entry units.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.

- **Example:**

```rust
use ricemath_finite_math::multiply;
let a = [1.0_f64, 2.0, 3.0, 4.0];
let b = [5.0, 6.0, 7.0, 8.0];
let mut out = [0.0; 4];
multiply(2, 2, 2, &a, &b, &mut out).unwrap();
println!("{out:?}");
```

Printed result:

```text
[19.0, 22.0, 43.0, 50.0]
```

- **Method:** The row-by-column matrix product.

### `power`

- **In plain words:** Applies a table of numbers to itself several times. Use it to look many steps ahead.
- **Call:**

```rust
pub fn power<T: Float>(
    n: usize,
    a: &[T],
    e: u32,
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Rows and columns of the square matrix. | 1 or more |
| `a` | `&[T]` | entry unit | Square matrix `n x n`. | length `n * n` |
| `e` | `u32` | count | Exponent. | 0 or more |
| `out` | `&mut [T]` | entry unit | Receives `a` to the power `e`. | length `n * n` |
| `work` | `&mut [T]` | scratch | Scratch space. The function overwrites it. | length `2 * n * n` |

- **Result:** Nothing (`()`). The function writes `a^e` to `out`. For a transition matrix the result has no unit.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.

- **Example:**

```rust
use ricemath_finite_math::power;
let a = [1.0_f64, 1.0, 1.0, 0.0];
let mut out = [0.0; 4];
let mut work = [0.0; 8];
power(2, &a, 10, &mut out, &mut work).unwrap();
println!("{out:?}");
```

Printed result:

```text
[89.0, 55.0, 55.0, 34.0]
```

- **Method:** Repeated squaring.

### `determinant`

- **In plain words:** Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
- **Call:**

```rust
pub fn determinant<T: Float>(
    n: usize,
    a: &[T],
    work: &mut [T],
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Rows and columns of the square matrix. | 1 or more |
| `a` | `&[T]` | entry unit | Square matrix `n x n`. | length `n * n` |
| `work` | `&mut [T]` | scratch | Scratch space. The function overwrites it. | length `n * n` |

- **Result:** `T`: the determinant. Its unit is the entry unit to the power `n`.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.
  - `NoValue`: The determinant is not finite (an overflow). A singular matrix gives 0, not an error. Correct: Scale the matrix.

- **Example:**

```rust
use ricemath_finite_math::determinant;
let a = [4.0_f64, 3.0, 6.0, 3.0];
let mut work = [0.0; 4];
let value = determinant(2, &a, &mut work).unwrap();
println!("{value}");
```

Printed result:

```text
-6
```

- **Method:** Gaussian elimination with partial pivoting.

### `solve`

- **In plain words:** Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
- **Call:**

```rust
pub fn solve<T: Float>(
    n: usize,
    a: &[T],
    b: &[T],
    x: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Number of equations and unknowns. | 1 or more |
| `a` | `&[T]` | entry unit | Coefficient matrix `n x n`. | length `n * n` |
| `b` | `&[T]` | unit of b | Right-hand side. | length `n` |
| `x` | `&mut [T]` | entry unit | Receives the solution of `a x = b`. | length `n` |
| `work` | `&mut [T]` | scratch | Scratch space. The function overwrites it. | length `n * n` |

- **Result:** Nothing (`()`). The function writes the solution to `x`. Its unit is the unit of `b` divided by the unit of `a`.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.
  - `Singular`: The matrix is singular: a pivot is at most `n * EPSILON * max abs(a_ij)`. Correct: Check the matrix. A singular matrix has no inverse and no single solution.

- **Example:**

```rust
use ricemath_finite_math::solve;
let a = [2.0_f64, 1.0, 1.0, 3.0];
let b = [3.0, 5.0];
let mut x = [0.0; 2];
let mut work = [0.0; 4];
solve(2, &a, &b, &mut x, &mut work).unwrap();
println!("{x:?}");
```

Printed result:

```text
[0.8, 1.4]
```

- **Method:** Gaussian elimination with partial pivoting.

### `inverse`

- **In plain words:** Finds the table that undoes another table.
- **Call:**

```rust
pub fn inverse<T: Float>(
    n: usize,
    a: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Rows and columns of the square matrix. | 1 or more |
| `a` | `&[T]` | entry unit | Square matrix `n x n`. | length `n * n` |
| `out` | `&mut [T]` | entry unit | Receives the inverse. | length `n * n` |
| `work` | `&mut [T]` | scratch | Scratch space. The function overwrites it. | length `n * n` |

- **Result:** Nothing (`()`). The function writes the inverse to `out`. Its unit is 1 over the entry unit.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.
  - `Singular`: The matrix is singular: a pivot is at most `n * EPSILON * max abs(a_ij)`. Correct: Check the matrix. A singular matrix has no inverse and no single solution.

- **Example:**

```rust
use ricemath_finite_math::inverse;
let a = [4.0_f64, 7.0, 2.0, 6.0];
let mut out = [0.0; 4];
let mut work = [0.0; 4];
inverse(2, &a, &mut out, &mut work).unwrap();
println!("{out:?}");
```

Printed result:

```text
[0.6000000000000001, -0.7000000000000001, -0.2, 0.4]
```

- **Method:** Gauss-Jordan elimination with partial pivoting.

### `is_row_stochastic`

- **In plain words:** Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
- **Call:**

```rust
pub fn is_row_stochastic<T: Float>(
    n: usize,
    p: &[T],
    tol: T,
) -> Result<bool, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Number of states. | 1 or more |
| `p` | `&[T]` | entry unit | Transition matrix `n x n`. Entry (i, j) is the chance to go from state i to state j. | length `n * n`, finite |
| `tol` | `T` | probability | Allowed error. | finite, 0 or more |

- **Result:** `bool`: `true` when each entry is in 0 to 1 and each row sums to 1, within `tol`.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.

- **Example:**

```rust
use ricemath_finite_math::is_row_stochastic;
let p = [0.9_f64, 0.1, 0.5, 0.5];
let value = is_row_stochastic(2, &p, 1e-12).unwrap();
println!("{value}");
```

Printed result:

```text
true
```

- **Method:** A check of each entry and each row sum.

### `distribution_after`

- **In plain words:** Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
- **Call:**

```rust
pub fn distribution_after<T: Float>(
    n: usize,
    p: &[T],
    start: &[T],
    steps: u32,
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Number of states. | 1 or more |
| `p` | `&[T]` | entry unit | Transition matrix `n x n`. Entry (i, j) is the chance to go from state i to state j. | length `n * n`, finite |
| `start` | `&[T]` | probability | Chances of the states at the start. | length `n`, finite |
| `steps` | `u32` | count | Number of steps. | 0 or more |
| `out` | `&mut [T]` | entry unit | Receives the chances after `steps` steps. | length `n` |
| `work` | `&mut [T]` | scratch | Scratch space. The function overwrites it. | length `n` |

- **Result:** Nothing (`()`). The function writes the chances of the states (no unit) to `out`. It does not check that `p` is stochastic.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.

- **Example:**

```rust
use ricemath_finite_math::distribution_after;
let p = [0.9_f64, 0.1, 0.5, 0.5];
let start = [1.0, 0.0];
let mut out = [0.0; 2];
let mut work = [0.0; 2];
distribution_after(2, &p, &start, 3, &mut out, &mut work).unwrap();
println!("{out:?}");
```

Printed result:

```text
[0.8440000000000001, 0.15600000000000003]
```

- **Method:** The start vector times the matrix `p`, `steps` times.

### `stationary_distribution`

- **In plain words:** Tells you the long-term share of time in each state, when the chain runs for a very long time.
- **Call:**

```rust
pub fn stationary_distribution<T: Float>(
    n: usize,
    p: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Number of states. | 1 or more |
| `p` | `&[T]` | entry unit | Transition matrix `n x n`. Entry (i, j) is the chance to go from state i to state j. | length `n * n`, finite |
| `out` | `&mut [T]` | entry unit | Receives the long-run chances. | length `n` |
| `work` | `&mut [T]` | scratch | Scratch space. The function overwrites it. | length `2 * n * n + n` |

- **Result:** Nothing (`()`). The function writes the long-run chances of the states (no unit) to `out`. It does not check that the chain is regular.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.
  - `Singular`: The matrix is singular: a pivot is at most `n * EPSILON * max abs(a_ij)`. Correct: Check the matrix. A singular matrix has no inverse and no single solution.

- **Example:**

```rust
use ricemath_finite_math::stationary_distribution;
let p = [0.9_f64, 0.1, 0.5, 0.5];
let mut out = [0.0; 2];
let mut work = [0.0; 10];
stationary_distribution(2, &p, &mut out, &mut work).unwrap();
println!("{out:?}");
```

Printed result:

```text
[0.8333333333333334, 0.16666666666666663]
```

- **Method:** The solution of `pi P = pi` with the sum of `pi` equal to 1, by elimination with partial pivoting.

### `fundamental_matrix`

- **In plain words:** Tells you how often the chain visits each transient state before it stops.
- **Call:**

```rust
pub fn fundamental_matrix<T: Float>(
    t: usize,
    q: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `usize` | count | Number of transient states. | 1 or more |
| `q` | `&[T]` | entry unit | Chances between the transient states, `t x t`. | length `t * t`, finite |
| `out` | `&mut [T]` | entry unit | Receives `N`. | length `t * t` |
| `work` | `&mut [T]` | scratch | Scratch space. The function overwrites it. | length `2 * t * t` |

- **Result:** Nothing (`()`). The function writes `N = (I - Q)^-1` to `out`: the expected number of visits to each transient state. The chain must be in canonical form.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.
  - `Singular`: The matrix is singular: a pivot is at most `n * EPSILON * max abs(a_ij)`. Correct: Check the matrix. A singular matrix has no inverse and no single solution.

- **Example:**

```rust
use ricemath_finite_math::fundamental_matrix;
let q = [0.0_f64, 0.5, 0.5, 0.0];
let mut out = [0.0; 4];
let mut work = [0.0; 8];
fundamental_matrix(2, &q, &mut out, &mut work).unwrap();
println!("{out:?}");
```

Printed result:

```text
[1.3333333333333333, 0.6666666666666666, 0.6666666666666666, 1.3333333333333333]
```

- **Method:** The inverse of `I - Q` (notation of Kemeny and Snell).

### `expected_steps`

- **In plain words:** Tells you how many steps the chain takes, on average, before it stops, from each transient state.
- **Call:**

```rust
pub fn expected_steps<T: Float>(
    t: usize,
    q: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `usize` | count | Number of transient states. | 1 or more |
| `q` | `&[T]` | entry unit | Chances between the transient states, `t x t`. | length `t * t`, finite |
| `out` | `&mut [T]` | entry unit | Receives one value for each transient state. | length `t` |
| `work` | `&mut [T]` | scratch | Scratch space. The function overwrites it. | length `2 * t * t + t` |

- **Result:** Nothing (`()`). The function writes the expected number of steps to absorption (steps), one value for each transient state, to `out`.

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.
  - `Singular`: The matrix is singular: a pivot is at most `n * EPSILON * max abs(a_ij)`. Correct: Check the matrix. A singular matrix has no inverse and no single solution.

- **Example:**

```rust
use ricemath_finite_math::expected_steps;
let q = [0.0_f64, 0.5, 0.5, 0.0];
let mut out = [0.0; 2];
let mut work = [0.0; 10];
expected_steps(2, &q, &mut out, &mut work).unwrap();
println!("{out:?}");
```

Printed result:

```text
[2.0, 2.0]
```

- **Method:** The row sums of the fundamental matrix: `N` times a column of ones.

### `absorption_probabilities`

- **In plain words:** Tells you the chance that the chain ends in each absorbing state, from each start state.
- **Call:**

```rust
pub fn absorption_probabilities<T: Float>(
    t: usize,
    a: usize,
    q: &[T],
    r: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `usize` | count | Number of transient states. | 1 or more |
| `a` | `usize` | count | Number of absorbing states. | 1 or more |
| `q` | `&[T]` | entry unit | Chances between the transient states, `t x t`. | length `t * t`, finite |
| `r` | `&[T]` | entry unit | Chances from transient to absorbing states, `t x a`. | length `t * a`, finite |
| `out` | `&mut [T]` | entry unit | Receives `B`. | length `t * a` |
| `work` | `&mut [T]` | scratch | Scratch space. The function overwrites it. | length `3 * t * t` |

- **Result:** Nothing (`()`). The function writes `B = N R` to `out`: one row for each transient state, one column for each absorbing state. The values are probabilities (no unit).

- **Errors:**
  - `InvalidInput`: An input is NaN, infinite or outside its limit. The error names the input. Correct: Change that input to a value inside the limit in the Inputs table.
  - `LengthMismatch`: A slice does not have the length that the dimensions need. The error gives the name, the length that is needed and the length that was found. Correct: Give each slice the length in the Inputs table.
  - `Singular`: The matrix is singular: a pivot is at most `n * EPSILON * max abs(a_ij)`. Correct: Check the matrix. A singular matrix has no inverse and no single solution.

- **Example:**

```rust
use ricemath_finite_math::absorption_probabilities;
let q = [0.0_f64, 0.5, 0.5, 0.0];
let r = [0.5, 0.0, 0.0, 0.5];
let mut out = [0.0; 4];
let mut work = [0.0; 12];
absorption_probabilities(2, 2, &q, &r, &mut out, &mut work).unwrap();
println!("{out:?}");
```

Printed result:

```text
[0.6666666666666666, 0.3333333333333333, 0.3333333333333333, 0.6666666666666666]
```

- **Method:** The product of the fundamental matrix `N` and `R`.

### Batch functions and SIMD

The module `batch` is not re-exported at the root. It has `simple_interest_batch` and `straight_line_batch`.
They take slices and write a slice of `Result` values, one per lane. A slice with the wrong length gives
`BatchError::LengthMismatch`. `multiply`, `power` and `distribution_after` use the same kernel. Every result
has the same bits as the scalar functions. Functions that call `libm` (`fv`, `pv`, `pmt`, `npv` and the others)
stay scalar.

The default build uses scalar kernels and forbids unsafe code. Opt in with
`cargo add ricemath-finite-math --features simd`; unsafe code is confined to the SIMD module enabled by this feature.

With `simd`, only the matrix kernel (`multiply`, `power`, `distribution_after`) uses vector code, because the vector code of `simple_interest_batch` and `straight_line_batch` was not faster than the plain loop; those two use the scalar kernel. The vector kernels are: AVX2 on x86-64-v3, chosen at run time; NEON on aarch64; scalar everywhere else, and in
`no_std` without the target feature. Set `RICEMATH_FINITE_MATH_BATCH_KERNEL=scalar` to force the scalar
kernel. Measured numbers are in [docs/benchmarks.md](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/benchmarks.md).

## Errors

Every function returns `Result<_, Error>`. `Error` is non-exhaustive. It implements `Display` and `core::error::Error`.
The root of the crate also exports the types `Period`, `Schedule`, `When` and `Error`, the sealed trait `Float` and the constant `VERSION`.

| Variant | Returned when | What to correct |
|---|---|---|
| `InvalidInput { name, reason }` | An input is NaN, infinite or outside its range: for example a rate of -1 or less (where a rate must be greater than -1), a negative `nper`, `salvage > cost`, a cash flow slice that is too short, a dimension of 0. `simple_interest` and `continuous_amount` take any finite rate. | The input that `name` gives. |
| `LengthMismatch { name, expected, found }` | A matrix, output or `work` slice does not have the length that the dimensions need. | The length of the slice that `name` gives. |
| `Singular` | `solve`, `inverse`, `stationary_distribution` and the absorbing chain functions find a pivot of at most `n * EPSILON * max abs(a_ij)`. | The matrix. |
| `NoValue { reason }` | The inputs are valid but there is no finite value: an overflow, `perpetuity` with `rate <= 0`, `growing_perpetuity` with `rate <= growth`, `time_to_multiple` with rate 0. | The inputs. |
| `NoSolution { reason }` | `rate` or `irr` finds no root, or the cash flows of `irr` or `mirr` do not have both signs. | The cash flows. |

`rate` and `irr` search a grid; two roots inside one grid cell are not found.

## Number types

For each function, `name` takes `f64`, `name_f32` takes `f32` and rounds the result once, `name_u` takes measured
numbers, and `name_ratio` takes integers and exact ratios. For example, `simple_interest(100.0, 0.05, 2.0)` gives
`10.0`; `simple_interest_f32(100.0_f32, 0.05, 2.0)` gives `10.0`; `simple_interest_u` with measured inputs
`100.0`, `0.05` and `2.0` gives nominal value `10.0`; and `simple_interest_ratio(100, (1, 20), 2)` gives `10.0`.
A ratio result is exact when the listed formula uses only addition, subtraction, multiplication, division and whole
powers, with no cases. Otherwise, the ratio inputs are each rounded once to `f64` and the plain function gives the
result. A 64-bit integer that `f64` cannot hold is an error. The list of forms is in `docs/number-forms.tsv`.

**f32 and f64.** Each function is generic over the sealed trait `Float`. The type of the inputs selects `f32`
or `f64`. You cannot implement `Float` for your own type.

**Exact fractions.** The linear programming functions use the shared exact fraction type `ricemath_core::Fraction` (two `i128`, always in lowest terms), exported as `simplex::Fraction`. A value goes directly into the other exact libraries. The old name `Frac` is a deprecated alias. This is a Rust API change for release 0.2.0.

**no_std.** Without the default feature `std`, the crate is `no_std`. It allocates nothing. The default build has no unsafe
code; the optional feature `simd` uses unsafe code in `src/simd/` only. Matrix functions write into slices that the caller supplies. Transcendental math goes through `libm`.
Thus the results are the same bits on every platform. To remove the feature, set `default-features = false`.

**Money.** Results are binary floating-point numbers. The crate has no decimal money type and does not round to a cent.

**`VERSION`.** The constant `ricemath_finite_math::VERSION` holds the version of the crate.

## Accuracy

The test data of the 42 functions of release 0.1 holds 3118 `f64` rows (348 of them error cases) and 3094 `f32` rows
(395 error cases). Each result was compared with a second calculation in Python with the library mpmath at 80 digits.
The largest error, in units of `eps * scale` (`scale` is the condition scale of the case), is 7.2 for
`f64` and 11.66 for `f32`, both in `distribution_after`. These are maxima over the test cases, not bounds for
all inputs. Other checks use a second mpmath calculation, `numpy.linalg` (matrix results only) and
properties of the results (for example that the rows of a transition matrix sum to 1).
[The validation report](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation-report.json) has all rows. [The per-function pages](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/validation/) give details.

## Sources

Methods:

- Closed-form formulas with `ln_1p` and `exp_m1`, so that results stay exact near a rate of 0.
- A search on a grid, then refinement, for `rate` and `irr`.
- Elimination with partial pivoting for `determinant`, `solve`, `inverse` and the Markov chain functions.
- Repeated squaring for `power`.

Sources:

- numpy-financial (NumPy Developers, BSD-3-Clause): the sign rule, the `when` rule and the equations of the ten cash-flow functions. The authors read its source file as text.
- OpenFormula (OASIS) and Gitman, Principles of Managerial Finance: cited by numpy-financial. The authors did not read them.
- Kemeny and Snell, Finite Markov Chains: the notation of the absorbing chain functions. The authors did not read it.
- Standard textbook formulas of finite mathematics: interest, annuity, amortization, depreciation and matrix functions. The authors read no textbook.

[PROVENANCE.md](https://github.com/ricemath/ricemath-finite-math/blob/main/PROVENANCE.md) has the details and a table of each source and what the authors read.
The `spec/` folder holds one specification for each function. [NOTICE](https://github.com/ricemath/ricemath-finite-math/blob/main/NOTICE) lists third-party material.

The [bibliography](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/pages/bibliography.md) names the source of each function.

## Numbers with an uncertainty

The measured-value type (`uncertain::Measured`) is shared by the ricemath libraries; it comes from `ricemath-core`.

You can ignore this section. The plain calls above do all the work and stay as they are. If an input comes from a measurement, give it as a measured number: a value and its `std_dev`. The call has the suffix `_u` and the same inputs in the same order.

```rust
let plain = pmt(0.01, 12.0, 1000.0, 0.0, When::End)?;
let rate = Measured::new(0.01_f64, 0.002)?;
let measured = pmt_u(rate, Measured::exact(12.0), Measured::exact(1000.0), Measured::exact(0.0), When::End)?;
```

The value of `measured` has the same bits as `plain`. Its `std_dev` is the standard deviation of the result. A value near a limit gives a `near_limit` warning. Read the [guide](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

`whole_task::loan_compare_u` takes `LoanTerms<Measured<T>>` for both loans and returns
standard deviations for both payments, both total costs and their differences, in money units.
Rates are measured in percent per year. Counts are exact; `cheaper` is the classification
at the nominal values. The six real values retain the bits of `loan_compare`.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-math/blob/main/CHANGELOG.md) has the full list.

### Unreleased

- The fast SIMD code is optional. You switch it on with the `simd` feature. The default build has no unsafe code. The feature `simd` uses unsafe code in `src/simd/` only.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-08)

- The crate `ricemath-finite-math` is on crates.io. This release keeps the functions of 0.1.0 and has the new version number in the whole package.

### 0.1.0 (2026-12-08)

First release. It works with `f32` and `f64`, needs no allocation, and can run without the standard library (`no_std`).

- Time value of money: `fv`, `pv`, `pmt`, `nper`, `rate`, `ipmt`, `ppmt`. They follow the sign rule and the `when` rule of numpy-financial, with stable forms near a rate of 0.
- Cash flows: `npv`, `irr`, `mirr`.
- Interest: `simple_interest`, `compound_amount`, `continuous_amount`, `effective_rate`, `nominal_rate`, `time_to_multiple`.
- Annuities: `annuity_pv`, `annuity_fv`, `growing_annuity_pv`, `perpetuity`, `growing_perpetuity`, `sinking_fund_payment`.
- Loan tables: `schedule`, `balance_after`, `total_interest`, `total_paid`.
- Depreciation: `straight_line`, `declining_balance`, `double_declining_balance`, `sum_of_years_digits`.
- Matrices: `add`, `multiply`, `power`, `determinant`, `solve`, `inverse`.
- Markov chains: `is_row_stochastic`, `distribution_after`, `stationary_distribution`.
- Absorbing chains: `fundamental_matrix`, `expected_steps`, `absorption_probabilities`.
- All 42 functions are available at the crate root.
- The results agree with a calculation at 80 digits, within the stated error limits.

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-finite-math/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-math/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
