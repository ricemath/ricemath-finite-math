function [result, err] = distribution_after(n, p, start, steps)
% DISTRIBUTION_AFTER Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.distribution_after(n, p, start, steps)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'distribution_after', {n, p, start, steps});
end
