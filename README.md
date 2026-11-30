# ricemath-finite-math

Finite mathematics for business and teaching, in Rust for `f32` and `f64`: the time value of money with the
sign rule and the `when` rule of numpy-financial (future value, present value, payment, number of periods,
rate, interest and principal parts, net present value, internal rates of return), interest and rate
conversions, annuities and perpetuities, an amortization schedule, depreciation, small matrices and Markov
chains. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all transcendental
math through `libm`).

This is a floating-point library. It has no decimal money type: a result is a binary float, and the rounding
of an amount to a currency unit (a cent) is the work of the caller.

## Status: started, nothing published

The repository is seeded: the shared API, `fv`, `pv` and `pmt`, the fixtures of every planned function and
the gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io;
the crate has `publish = false`.

Every function is checked against its closed form at 80 digits (mpmath), against a second calculation that
does not use the closed form (the period-by-period cash flows, a residual, a product check), against
numpy.linalg for the matrix results, and by properties (inverse functions, sums of parts).

## Functions

The release row fills this table (function, source, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
