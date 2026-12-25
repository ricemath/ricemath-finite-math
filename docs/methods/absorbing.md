# Methods of src/absorbing.rs

Q is the t x t block of chances between transient states and R the t x a block of chances from transient to
absorbing states, of the canonical form of an absorbing chain. The caller supplies the blocks; the functions
do not check that they describe a valid chain. They all use `linsys` elimination with partial pivoting.

## fundamental_matrix

Calculates N, the expected number of visits to each transient state before absorption.
Equation: N = (I - Q)^-1.
Steps: build I - Q in `work`, then invert it with the inverse of `linsys` into `out`. Singular gives an error.
Derivation: the chance to be in transient state j after k steps, from i, is (Q^k)[i,j]. The expected number of
visits is the sum over k >= 0 of Q^k. For a valid absorbing chain Q^k tends to 0, so the sum converges and
(I - Q)(I + Q + ... + Q^k) = I - Q^(k+1) tends to I; hence the sum is (I - Q)^-1. This is stated under that
assumption, which the caller must hold.

## expected_steps

Calculates the expected number of steps before absorption, from each transient state.
Equation: x = N 1, found by solving (I - Q) x = 1.
Steps: build I - Q, solve with the ones vector as right side.
Derivation: from state i, one step is taken, and then, if the chain is still in a transient state j (chance
Q[i,j]), the expected rest is x_j. So x_i = 1 + sum over j of Q[i,j] x_j, that is (I - Q) x = 1.

## absorption_probabilities

Calculates the chance that the chain ends in each absorbing state, from each transient state.
Equation: B = N R.
Steps: compute N with `fundamental_matrix` into `work`, then multiply N by R with plain sums over the t transient states, cell by cell.
Derivation: from transient state i, the chain either goes to absorbing state s in one step (chance R[i,s]) or to
transient j (chance Q[i,j]) and ends in s from there with chance B[j,s]. So B = R + Q B, that is
(I - Q) B = R, and B = (I - Q)^-1 R = N R.
