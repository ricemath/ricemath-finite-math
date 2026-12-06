function [result, err] = is_row_stochastic(n, p, tol)
% IS_ROW_STOCHASTIC Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.is_row_stochastic(n, p, tol)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'is_row_stochastic', {n, p, tol});
end
