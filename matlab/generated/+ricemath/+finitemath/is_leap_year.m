function [result, err] = is_leap_year(year)
% IS_LEAP_YEAR Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.is_leap_year(year)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'is_leap_year', {year});
end
