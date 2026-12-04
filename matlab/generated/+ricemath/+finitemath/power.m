function [result, err] = power(n, a, e)
% POWER Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.power(n, a, e)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'power', {n, a, e});
end
