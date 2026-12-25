# Dated cash flows (Rust)

Row: FINITEMATH-DATED-CASH-FLOWS-RS. Later tasks for the other languages read this page.
This is mathematics, not advice. The functions are in the Rust crate only (module
`ricemath_finite_math::dated`); `capi/` and the language folders are not changed. They allocate
nothing: the caller gives the slice `work` (the times in years, as long as `amounts`) and, for
`xirr_all`, the slice `out`.

## New signatures

```rust
pub struct DatedUncertain<T> { pub value: T, pub std_dev: T }
pub fn npv_dated<T: Float>(rate: T, amounts: &[T], times: &[T]) -> Result<T, Error>
pub fn irr_dated<T: Float>(amounts: &[T], times: &[T]) -> Result<T, Error>
pub fn xnpv<T: Float>(rate: T, amounts: &[T], day_numbers: &[i64], work: &mut [T]) -> Result<T, Error>
pub fn xnpv_with<T: Float>(rate: T, amounts: &[T], day_numbers: &[i64], year_days: T, work: &mut [T]) -> Result<T, Error>
pub fn xnpv_dates<T: Float>(rate: T, amounts: &[T], dates: &[Date], work: &mut [T]) -> Result<T, Error>
pub fn xirr<T: Float>(amounts: &[T], day_numbers: &[i64], guess: T, work: &mut [T]) -> Result<T, Error>
pub fn xirr_all<T: Float>(amounts: &[T], day_numbers: &[i64], low: T, high: T, out: &mut [T], work: &mut [T]) -> Result<usize, Error>
pub fn xnpv_u<T: Float>(rate: T, rate_std_dev: T, amounts: &[T], amount_std_devs: &[T], day_numbers: &[i64], work: &mut [T], grad: &mut [T]) -> Result<DatedUncertain<T>, Error>
pub fn xirr_u<T: Float>(amounts: &[T], amount_std_devs: &[T], day_numbers: &[i64], guess: T, work: &mut [T], grad: &mut [T]) -> Result<DatedUncertain<T>, Error>
```

`Date` is `(i32, u32, u32)` of `daycount`. `grad` of `xnpv_u` has length `n + 1` (the rate first);
`grad` of `xirr_u` has length `n`.

## Formulas and rules

- `XNPV = sum P_i (1 + rate)^(-(d_i - d_1) / 365)`; `XIRR` is the rate where it is 0. Source: the
  Microsoft support pages of XNPV and XIRR, read on 2026-12-24 by the author of the task text
  (`read: via` the task); no code of another library was read.
- A day before the first day is an error (`InvalidInput`, name `day_numbers`): the rule of this crate.
- `xirr` needs one amount above 0 and one below 0. It works in `u = ln(1 + rate)`, scans outward from
  the guess in steps of 0.01 (rates within -0.999999 and 1e6) and refines the nearest change of sign
  with the bracketing solver of the crate, in `x = 1 + rate`, to 4 eps relative in `x`. No change of
  sign (or all flows on one day) gives `NoSolution` with the reason "no rate found".
- `xirr_all` scans 2000 equal steps in `u` between the limits; a double root, or two roots in one
  step, can be missed. A short `out` gives `LengthMismatch` (name `out`).
- Uncertainty (derived for this task, no source read): `dXNPV/dP_i = (1 + rate)^(-t_i)`,
  `dXNPV/drate = sum -P_i t_i (1 + rate)^(-t_i - 1)`, `drate/dP_i = -(1 + rate)^(-t_i) / (dXNPV/drate)`.
  The inputs are independent; the standard deviation is the root of the sum of squares.
- Exact arithmetic: the powers have fractional exponents, so there is no exact form.
- Names: the draft `npv_dated` (`docs/sverif/proposed/`, moved to `spec/expansion/`) and the
  `present_value_at_times` of the task text are one function, built as `npv_dated(rate, amounts,
  times)` (times in years). The draft `irr_dated(flows, times)` is built as `irr_dated(amounts, times)`:
  the same solver as `xirr`, started at rate 0, so it gives the root nearest to 0.

## Measured accuracy

From `tests/dated.rs` against `tests/fixtures/dated.tsv` (`tools/oracle/gen_dated.py`, mpmath at 40
digits, direct sums and bisection; 21 present values and 18 rates, two roots, one error case):

- `xnpv`, `npv_dated`, f64: worst error 4.4 eps times `sum |P_i| x^(-t_i)`; the test allows 64.
- `dXNPV/drate` of `xnpv_u`: inside 64 eps times `sum |P_i t_i| x^(-t_i - 1)`.
- `xirr`, `irr_dated`, f64: worst error 1.7 times `eps * sum |P_i| x^(-t_i) / |dXNPV/dx| * x`, the
  error that the rounding of the sum itself allows; the test allows 64.
- `drate/dP_i` of `xirr_u` (first and last flow): relative error below 1e-14 against a central
  difference of two bisections.
- f32: the present values agree with the f64 oracle to 1.3e-6 of the scale (the inputs are rounded to f32).
- The check example of the Microsoft page: XNPV 2086.6476020315 (page 2086.65), XIRR 0.3733625335
  (page 0.373362535).

## Left out

- `_propagate` (arrays and a correlation matrix) forms: the inputs are slices of any length, and the
  crate's propagation types have a fixed number of inputs. `xnpv_u` and `xirr_u` take independent inputs.
- Uncertain forms of `npv_dated`, `irr_dated`, `xnpv_with`, `xnpv_dates`, `xirr_all`: `xnpv_u` and
  `xirr_u` give the first-order rule for the 365-day form; the others differ only in the time scale or
  return many roots.
- `_f32` copies: every function is generic over `f32` and `f64`.
- The `guess` of `xirr` only chooses which root is nearest; the spreadsheet default of 0.1 is the usual value.

## Languages that have the functions

Task FINITEMATH-DATED-CASH-FLOWS-C-BINDINGS. All the functions above, except `xnpv_dates`, are in
the C library (`double` and `float`, with a status code, an error detail and caller buffers).
`xnpv_dates` takes a Rust date record, so it has no C export; the other languages take their
own date type and give `xnpv` the day number.

- Have them now: C (`capi/tests/dated.c`), C#, Java, Python (ctypes and pyo3), Perl, R
  (`r/tests/testthat/test-dated.R`) and Fortran (`fortran/test/dated.f90`).
- Do not have them yet: MATLAB and Octave (the MEX layer has no 64-bit day vector), COBOL (the call
  table has no 64-bit day array or two-result call), Excel XLL (Excel has `XNPV` and `XIRR`
  itself; the add-in does not copy them). Their pages say so.

Task FINITEMATH-DATED-CASH-FLOWS-NATIVE-PORTS. Native ports and the module of the Excel add-in:

- Have them now, in addition: Go (`go/dated.go`, `go/dated_test.go`), Ada (`ada/src/ricemath_finite_math-dated.ads`,
  `ada/tests/dated_checks.adb`), WebAssembly and JavaScript (`wasm/tests/dated.mjs`) and the Excel add-in
  (`excel/src/dated.ts`, `excel/tests/dated.test.ts`). Go and Ada translate the Rust code; the WebAssembly module
  has two entry points of its own (`rm_finite_wasm_call_dated`), so the 42 function numbers do not change.
- `xnpv_dates` is `XnpvDates` in Go (a `time.Time` is cut to its UTC day) and `xnpv` with `Date` objects in
  JavaScript and Excel (a date serial number). Ada has no function for it: it takes a Rust date record.
- The Excel names are `NPV_AT_TIMES`, `IRR_AT_TIMES`, `NPV_ON_DATES`, `NPV_ON_DATES_YEAR`, `IRR_ON_DATES`,
  `IRR_ON_DATES_ALL`, `NPV_ON_DATES_U` and `IRR_ON_DATES_U`.

