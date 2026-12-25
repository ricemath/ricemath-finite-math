# Methods of src/matrix.rs

Matrices are row-major slices of the caller. The functions allocate nothing. Order of checks: dimensions, slice
lengths, finite values (see the rustdoc `# Errors`).

## add

Adds two matrices cell by cell.
Equation: out[i,j] = a[i,j] + b[i,j].
Steps: check; loop over the cells in row order.
Definition: matrix addition is defined as the sum of the cells with the same row and column.

## multiply

Calculates the product of an r x k matrix and a k x c matrix.
Equation: out[i,j] = sum over l of a[i,l] b[l,j], summed in order of l.
Steps: check; for each cell of the result, sum the k products.
Definition: the matrix product is defined by this sum.

## power

Calculates the e-th power of a square matrix (a^0 is the identity matrix).
Equation: a^e by repeated squaring; work has 2 n n values.
Steps: start with the result I and the base a; for each bit of e from the lowest: if the bit is 1 multiply the
result by the base; then square the base. The products use the multiply loop of this module.
Derivation: write e in binary, e = sum of b_i 2^i. Then a^e = product of (a^(2^i))^(b_i), because powers of one
matrix add their exponents (a^x a^y = a^(x+y)). The loop forms a^(2^i) by squaring the previous one.
