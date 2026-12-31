# ExactNumber

`ExactNumber` is the input type accepted by exact ratio forms. It is implemented for `i32`, `u32`, `i64`, `u64`, `Fraction`, and `(i64, i64)` numerator and denominator pairs. Integer inputs are rejected by `to_f64` when converting them would lose precision; ratio inputs are rounded once to the nearest `f64`. A pair with denominator zero is invalid.

`Fraction` is re-exported with this trait.
