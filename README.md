# ricemath-finite-math

Finite mathematics for business and teaching, in Rust for `f32` and `f64`: the time value of money with the
sign rule and the `when` rule of numpy-financial (future value, present value, payment, number of periods,
rate, interest and principal parts, net present value, internal rates of return), interest and rate
conversions, annuities and perpetuities, an amortization schedule, depreciation, small matrices and Markov
chains. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all transcendental
math through `libm`).

This is a floating-point library. It has no decimal money type: a result is a binary float, and the rounding
of an amount to a currency unit (a cent) is the work of the caller.

## Status: release 0.1 ready for the owner

All release 0.1 functions are implemented and validated. Nothing is on crates.io yet;
the crate keeps `publish = false`. The owner performs the first publish using the
[release checklist](docs/release-checklist-0.1.md).

Every function is checked against its closed form at 80 digits (mpmath), against a second calculation that
does not use the closed form (the period-by-period cash flows, a residual, a product check), against
numpy.linalg for the matrix results, and by properties (inverse functions, sums of parts).

## Functions

Measured maxima from [the validation report](docs/validation-report.json), in units of
`eps * scale`: `|y - o| / (eps * scale)`, where `o` is the route O reference.
These are errors over the fixture cases, not bounds for arbitrary inputs.

| Function | Module | numpy-financial function | Largest O error, f64 | Largest O error, f32 |
|---|---|---|---:|---:|
| `fv` | `tvm` | `fv` | 5.689e-01 | 4.257e-01 |
| `pv` | `tvm` | `pv` | 6.400e-01 | 5.840e-01 |
| `pmt` | `tvm` | `pmt` | 6.570e-01 | 5.030e-01 |
| `nper` | `periods_rate` | `nper` | 4.702e-01 | 5.113e-01 |
| `rate` | `periods_rate` | `rate` | 2.745e-01 | 2.976e-01 |
| `ipmt` | `payment_parts` | `ipmt` | 4.939e-01 | 6.941e-01 |
| `ppmt` | `payment_parts` | `ppmt` | 4.144e-01 | 4.795e-01 |
| `npv` | `cash_flows` | `npv` | 1.933e-01 | 1.106e-01 |
| `irr` | `cash_flows` | `irr` | 1.790e-01 | 3.236e-01 |
| `mirr` | `cash_flows` | `mirr` | 1.413e+00 | 7.627e-01 |
| `simple_interest` | `interest` | none | 1.907e-01 | 5.402e-02 |
| `compound_amount` | `interest` | none | 5.477e-01 | 4.162e-01 |
| `continuous_amount` | `interest` | none | 4.638e-01 | 1.321e-01 |
| `effective_rate` | `interest` | none | 4.768e-01 | 3.401e-01 |
| `nominal_rate` | `interest` | none | 4.768e-01 | 4.457e-01 |
| `time_to_multiple` | `interest` | none | 2.544e-01 | 1.357e-01 |
| `annuity_pv` | `annuity` | none | 3.303e-01 | 3.064e-01 |
| `annuity_fv` | `annuity` | none | 3.428e-01 | 2.272e-01 |
| `growing_annuity_pv` | `annuity` | none | 4.551e-01 | 3.104e-01 |
| `perpetuity` | `annuity` | none | 0.000e+00 | 3.426e-01 |
| `growing_perpetuity` | `annuity` | none | 0.000e+00 | 7.726e-02 |
| `sinking_fund_payment` | `annuity` | none | 3.045e-01 | 3.977e-01 |
| `schedule` | `amortization` | none | 7.536e-01 | 1.027e+00 |
| `balance_after` | `amortization` | none | 7.536e-01 | 1.027e+00 |
| `total_interest` | `amortization` | none | 7.886e-01 | 4.294e-01 |
| `total_paid` | `amortization` | none | 7.670e-01 | 4.294e-01 |
| `straight_line` | `depreciation` | none | 0.000e+00 | 1.250e-01 |
| `declining_balance` | `depreciation` | none | 4.377e-01 | 2.665e-01 |
| `double_declining_balance` | `depreciation` | none | 4.768e-01 | 4.874e-01 |
| `sum_of_years_digits` | `depreciation` | none | 2.560e-01 | 3.840e-01 |
| `add` | `matrix` | none | 0.000e+00 | 1.705e-01 |
| `multiply` | `matrix` | none | 9.545e-01 | 6.140e-01 |
| `power` | `matrix` | none | 2.234e+00 | 1.375e+00 |
| `determinant` | `linsys` | none | 6.560e-03 | 1.633e-01 |
| `solve` | `linsys` | none | 8.333e-02 | 1.667e-01 |
| `inverse` | `linsys` | none | 2.045e-01 | 1.818e-01 |
| `is_row_stochastic` | `markov` | none | 0.000e+00 | 0.000e+00 |
| `distribution_after` | `markov` | none | 7.200e+00 | 1.166e+01 |
| `stationary_distribution` | `markov` | none | 3.481e-01 | 3.022e-01 |
| `fundamental_matrix` | `absorbing` | none | 2.727e-01 | 1.818e-01 |
| `expected_steps` | `absorbing` | none | 1.000e-01 | 1.000e-01 |
| `absorption_probabilities` | `absorbing` | none | 1.744e-01 | 1.429e-01 |

## C library

The C library `capi/` exposes every function to C with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md) for build instructions and an example.

A pure Go port of every function is in `go/` (package `finitemath`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` expose every function
in f64 and f32, with TypeScript declarations and fixture replay under Node with the bits
of the native build. The JavaScript wrapper is not published; see [docs/wasm.md](docs/wasm.md)
for build instructions, usage rules and an example.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

Development cycle 2 (dev-002) starts from the dev-001 close-out (476f8fc92136).
