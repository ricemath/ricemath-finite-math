# Methods of src/simplex.rs

Linear programming by the two-phase simplex method in exact fractions. A `Fraction` (the shared type `num_core::Fraction`) is num/den of two `i128`
integers in lowest terms with den > 0. Every operation is checked; an overflow is `Error::NoValue`.
Problem: maximize or minimize c'x subject to a_i'x (<=, >= or =) b_i, x >= 0, m rows and n variables, 1 <= m, n <= 64.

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

Definition: the number of `Fraction` cells that `lp_solve` needs: (m + 1)(n + 2m + 1) + m. The tableau has m + 1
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
with a private exact conversion; the work memory is allocated with `lp_work_len`; `lp_solve` runs; each exact result is
converted with the private f64 conversion. A value such as 0.1 has a denominator 2^55 and can overflow `i128`
(`NoValue`); whole numbers, halves and quarters are safe.
Range and errors: `InvalidInput` for a non-finite input; the errors of `lp_solve`.
Source: as `lp_solve`.
