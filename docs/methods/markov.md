# Methods of src/markov.rs

P is an n x n row-major matrix of chances; row i holds the chances to leave state i. Vectors are row vectors.

## is_row_stochastic

Tells whether P is a valid table of chances.
Equation: true when every entry is >= 0 and every row sum differs from 1 by at most tol.
Steps: check n, the length of P and tol (finite, >= 0); for each row add the entries in order; return false at
the first negative entry, or row sum that is not finite or is outside tolerance. A fault of the input is an error, not `false`.
Definition: a row-stochastic matrix is defined as one with nonnegative entries and rows that sum to 1; the
function tests this with an absolute tolerance.

## distribution_after

Calculates the chances of the states after a number of steps.
Equation: out = start * P^steps (row vector).
Steps: check; copy `start` into `out`; repeat `steps` times: multiply the row vector by P (summing over the
rows) into `work` and copy back. `steps` = 0 copies `start`. Stochasticity is not checked.
Derivation: by the definition of a Markov chain, the chance to be in state j after one step is the sum over i of
(chance of i now) P[i,j]; that is the product of the row vector with P. Apply it `steps` times.

## stationary_distribution

Calculates the vector of long-run shares of time in each state.
Equation: solve (P^T - I) pi = 0 with the last equation replaced by sum(pi) = 1.
Steps: build the matrix P^T - I in `work`, replace its last row by ones, set the right side to (0, ..., 0, 1),
and solve the system with the elimination of `linsys::solve` (partial pivoting). A singular system gives
`Error::Singular`.
Derivation: a stationary vector satisfies pi P = pi, that is pi (P - I) = 0, or (P^T - I) pi^T = 0. These n
equations are dependent (the rows of P^T - I sum to 0, because the rows of P sum to 1), so one
can be dropped; adding sum(pi) = 1 fixes the scale. The existence and uniqueness of pi for a given P is not
proved here; the function returns an error when the system is singular.
