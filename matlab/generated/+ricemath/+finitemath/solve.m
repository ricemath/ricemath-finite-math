function [result, err] = solve(n, a, b)
% SOLVE Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.solve(n, a, b)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'solve', {n, a, b});
end
