function [result, err] = days_between(start_year, start_month, start_day, end_year, end_month, end_day)
% DAYS_BETWEEN Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.days_between(start_year, start_month, start_day, end_year, end_month, end_day)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'days_between', {start_year, start_month, start_day, end_year, end_month, end_day});
end
