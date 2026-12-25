# Methods of src/linsys.rs

Matrices are row-major slices of the caller. The functions use elimination with partial pivoting and allocate
nothing. Errors are in the rustdoc `# Errors`.

## determinant

Calculates det(a).
Equation: the signed product of the pivots of the elimination; an exact zero pivot gives 0 (no singularity
threshold is applied).
Steps: copy a to `work`; for each column choose the row with the largest |entry| at or below the diagonal,
swap it up (each swap flips the sign), clear the entries below the pivot; multiply the pivots.

## solve

Calculates x with a x = b.
Steps: copy a to `work` and b to `x`; eliminate with partial pivoting, applying the same row operations to `x`; a pivot with |p| <= n eps max|a_ij| gives
`Error::Singular`; back substitution gives x.

## inverse

Calculates a^-1.
Steps: copy a to `work`, set `out` to the identity matrix, eliminate with partial pivoting on `work` with the n
columns of `out` as right side, then back substitution; a small pivot gives `Error::Singular`.
