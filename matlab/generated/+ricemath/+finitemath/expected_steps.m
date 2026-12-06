function [result, err] = expected_steps(t, q)
% EXPECTED_STEPS Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.expected_steps(t, q)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'expected_steps', {t, q});
end
