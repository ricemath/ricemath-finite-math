# Bonds and day counts (Rust)

Row: FINITEMATH-BONDS-AND-DAY-COUNTS-RS. Later tasks for the other languages read this page.
This is mathematics, not advice: a contract can have other rules (end-of-month rules, holidays,
ex-coupon periods, call dates, taxes). The functions are in the Rust crate. Languages that have them now: C (`capi/`), Python (ctypes and pyo3),
C#, Java, Go, Ada, JavaScript over WebAssembly (`wasm/`) and the Excel Office add-in (`excel/`). R, Fortran, COBOL, MATLAB, Octave, Perl and the Excel XLL do not have them yet.

## New signatures

Module `ricemath_finite_math::daycount` (a date is `(i32, u32, u32)` = year 1 to 9999, month, day):

```rust
pub type Date = (i32, u32, u32);
#[non_exhaustive] pub enum Convention {
    Thirty360BondBasis, Thirty360European, Actual360, Actual365Fixed, Actual364,
    ActualActualIsda, ActualActualIcma { next_coupon: Date, frequency: u32 },
}
pub struct DayCountFactor<T> { pub numerator: i64, pub denominator: i64, pub factor: T }
pub fn is_leap_year(year: i32) -> bool
pub fn days_between(start: Date, end: Date) -> Result<i64, Error>
pub fn day_count_factor<T: Float>(start: Date, end: Date, convention: Convention)
    -> Result<DayCountFactor<T>, Error>
```

For `ActualActualIsda` the fraction is `(d_common * 366 + d_leap * 365) / (365 * 366)` (exact, one
denominator); for `ActualActualIcma` it is `days(start, end) / (frequency * days(start, next))`.

Module `ricemath_finite_math::bonds`:

```rust
pub struct Bond<T> { pub face: T, pub coupon_rate: T, pub frequency: u32, pub periods: u32,
                     pub redemption: T, pub next_coupon_fraction: T }
pub struct BondPrice<T> { pub dirty: T, pub accrued: T, pub clean: T }
pub struct BondDuration<T> { pub macaulay: T, pub modified: T, pub convexity: T, pub price_change_1bp: T }
pub fn bond_price<T: Float>(bond: &Bond<T>, yield_rate: T) -> Result<BondPrice<T>, Error>
pub fn bond_yield<T: Float>(dirty_price: T, bond: &Bond<T>) -> Result<T, Error>
pub fn bond_duration<T: Float>(bond: &Bond<T>, yield_rate: T) -> Result<BondDuration<T>, Error>
pub fn zero_coupon_price<T: Float>(face: T, yield_rate: T, frequency: u32, years: T) -> Result<T, Error>
pub fn zero_coupon_yield<T: Float>(price: T, face: T, frequency: u32, years: T) -> Result<T, Error>
```

`price_change_1bp = -modified * P * 0.0001` (first order, a rise of the yield by one basis point).
The yield is `y` a year compounded `frequency` times a year; `next_coupon_fraction = w` with `0 < w <= 1`.
No function needs a work buffer: the sums over the coupons have a closed form, so nothing allocates
and the caller gives no memory. No present function is changed.

## Method

With `x = ln(1 + y/f)` the price is `P = C S(x) + R e^(-(w+n-1) x)`, `C = F c / f` and
`S = e^(-w x) n g(-n x) / g(-x)`, `g(z) = expm1(z)/z`. The first and second moments of the
discount times use `d ln S / dx = -w + n/expm1(n x) - 1/expm1(x)`. The difference of the two
`1/expm1` terms cancels near `x = 0`; it is written with `h(z) = 1/expm1(z) - 1/z` and
`k(z) = (h(z) + 1/2)/z`, both from the Bernoulli series for `|z| < 1` (coefficients `B(2j)/(2j)!`,
`j = 1..10`, made with mpmath) and directly for `|z| >= 1`. `bond_yield` brackets the root in `x`
(from `-80`, that is `1 + y/f = e^-80`, which is just above `-f`, and up to `x = 700`), takes Newton
steps (the price is convex and falling in `x`), and bisects when a step leaves the bracket.

## Measured accuracy

Reference: `tests/fixtures/bonds.tsv` and `tests/fixtures/daycount.tsv`, made by
`tools/oracle/gen_bonds.py` (mpmath at 60 digits, a direct sum over the coupons, no closed form;
durations also from numeric derivatives of the price; Python `datetime` and `fractions` for the
dates). `f64`, in units of `eps = 2^-52`, relative error (largest over the rows of the fixture):

| quantity | largest error | bound in the test |
|---|---|---|
| dirty, accrued, clean price | 2.9 eps | 16 eps |
| Macaulay and modified duration | 12 eps | 256 eps |
| convexity | 70 eps | 256 eps |
| price change for 1 basis point | 12 eps | 256 eps |
| zero-coupon price | 3.7 eps | 16 eps |
| bond yield | 1.1 eps * (\|y\| + 1/modified duration) | 16 eps * (\|y\| + 1/modified duration) |
| zero-coupon yield | 0.6 eps * (\|y\| + 1/years) | 16 eps * (\|y\| + 1/years) |

The yield bound is the condition of the problem: a price known to a few eps fixes `y` to
`eps / modified duration`. Day counts: 2000 date pairs (end of February, days 29 to 31 of the
31-day months, 1900 to 2100) and 300 ICMA rows; the whole-number fractions are equal to the
reference (cross products) and the factor is within 4 eps. `f32` has no fixture; a test checks it
against `f64` (price 2e-4, Macaulay 2e-3, relative, on 60 rows).

## Checks

- A yield found from a price gives back the yield (`yield_replay_and_roundtrip_f64`).
- `c = y`, `w = 1`, `R = F` gives `P = F` (`par_bond_has_face_price`).
- One invalid input for each limited argument gives `Error::InvalidInput`
  (`invalid_inputs_are_errors`, `invalid_dates_and_arguments`).

## Left out, with the reason

- Uncertainty forms (`_u`, `_propagate`) of every new function: a first-order rule exists, but each
  needs the partial derivatives of the price by every term; the rows are in
  `docs/uncertainty-scope.md` as out of scope with the reason. A later task can add them. The dates
  and conventions are exact selectors and have none.
- `_f32` functions: the new functions are generic in `T: Float`, so `f32` is a type argument, as in
  the rest of the crate.
- Bindings (`capi/`, the language folders): the next tasks.
- Irregular periods for ICMA, end-of-month rules, holiday calendars, business-day conventions, the
  30/360 ISDA and 30U rules, yield conventions of a market (US Treasury, street): not in the task text.
- Validation pages in `docs/validation/` and `docs/validation-report.json`: those tests are bound to
  `tests/fixtures/finite.tsv`; the specs of the new functions are in `spec/expansion/` and are checked
  by `tools/check_specs.py`.
- The Wikipedia article was not read in this run (offline). The equations come from the task text,
  so the citations are `read: via` with this task and the locator `missing`.
