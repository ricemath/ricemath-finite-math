# Methods of src/simplex.rs

Linear programming by the two-phase simplex method in exact fractions. A `Frac` is num/den of two `i128`
integers in lowest terms with den > 0. Every operation is checked; an overflow is `Error::NoValue`.
Problem: maximize or minimize c'x subject to a_i'x (<=, >= or =) b_i, x >= 0, m rows and n variables, 1 <= m, n <= 64.

## Frac::new

Definition: num/den in lowest terms. g = gcd(|num|, |den|); num and den are divided by g; if den < 0 both signs are flipped.
Errors: `InvalidInput` (name `den`) when den = 0; `NoValue` when num or den is `i128::MIN` (its absolute value does not fit).

## Frac::from_int

Definition: the fraction n/1 for an `i64` n. There is no error.

## Frac::num

Definition: the numerator of the lowest-terms form; its sign is the sign of the fraction.

## Frac::den

Definition: the denominator of the lowest-terms form; it is always positive.

## Frac::to_f64

Definition: the `f64` of num/den. Steps: num and den are each converted to `f64` from their `u128` absolute value
(four 32-bit words, each step in `f64`), the sign of num is put back, and the two are divided. Each conversion of
a number above 2^53 rounds, so the result is within about 2 ulp of the exact quotient, not always the nearest `f64`.

## Frac::from_f64

Definition: the exact fraction of a finite `f64`. Steps: split the bits into sign, exponent and 52-bit fraction;
the value is m 2^e with an integer m (the hidden bit is added for a normal number; a subnormal has e = -1074); the
trailing zero bits of m are moved into e. If e >= 0 the result is (m 2^e)/1; else m/2^(-e). The conversion is exact.
Errors: `InvalidInput` (name `x`) for NaN or infinity; `NoValue` when e > 70 or -e > 125 (the result does not fit `i128`). 0 gives 0/1.

## Tableau::rows

Definition: the number of constraint rows m of the tableau that the callback gets (the cost row is extra).

## Tableau::cols

Definition: the number of columns without the right-hand side.

## Tableau::phase

Definition: the phase of the simplex method, 1 or 2, at the time of the callback.

## Tableau::get

Definition: the entry of row i and column j (row `rows()` is the cost row of the minimization form; column
`cols()` is the right-hand side). An index outside the tableau gives 0.

## Tableau::basis

Definition: the basic column of row i. An index outside the tableau, or a value that is not an index, gives 0.

## lp_work_len

Definition: the number of `Frac` cells that `lp_solve` needs: (m + 1)(n + 2m + 1) + m. The tableau has m + 1
rows; each has the n variables, at most m slack or surplus variables, at most m artificial variables and the
right-hand side; the last m cells hold the basis.

## lp_solve

Calculates an exact optimal solution of a linear program, its dual values, slacks and reduced costs.
Equation: the problem of the top of this file; strong duality: sum b_i y_i = objective.
Steps: check the sizes (1 <= m, n <= 64, slice lengths); make every b_i >= 0 (a row with negative b is multiplied
by -1 and its relation turned); add a slack for `<=`, a surplus and an artificial variable for `>=`, an
artificial variable for `=`; phase 1 minimizes the sum of the artificial variables (a minimum above 0 is
`Infeasible`); phase 2 uses the true objective (a maximum is solved as a minimum of -c'x). The pivot rule is
Bland's rule (the lowest column with a negative reduced cost enters; ties of the ratio test go to the lowest
basic column), so the method ends on degenerate problems; a pivot limit of 200000 gives `NoValue`.
Range and errors: `InvalidInput` for n or m outside 1 to 64; `LengthMismatch`; `NoValue` on `i128` overflow.
The status is `Optimal`, `Infeasible` or `Unbounded`.
Source: written from general knowledge of the method; no source was read.

## lp_solve_steps

Calculates as `lp_solve` and calls a callback with the tableau, the entering column and the leaving row before
each pivot and once at the end (with `None`, `None`). If the problem is unbounded the last call has an entering
column and no leaving row. The solve is the same code as `lp_solve`.
Source: as `lp_solve`.

## lp_solve_f64

Calculates as `lp_solve` for `f64` data (needs the `std` feature). Steps: each input becomes an exact fraction
with `Frac::from_f64`; the work memory is allocated with `lp_work_len`; `lp_solve` runs; each exact result is
converted with `Frac::to_f64`. A value such as 0.1 has a denominator 2^55 and can overflow `i128`
(`NoValue`); whole numbers, halves and quarters are safe.
Range and errors: `InvalidInput` for a non-finite input; the errors of `lp_solve`.
Source: as `lp_solve`.
