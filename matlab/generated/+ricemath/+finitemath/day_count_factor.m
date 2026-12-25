function [result, err] = day_count_factor(start_year, start_month, start_day, end_year, end_month, end_day, convention, next_year, next_month, next_day, frequency)
% DAY_COUNT_FACTOR Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.day_count_factor(start_year, start_month, start_day, end_year, end_month, end_day, convention, next_year, next_month, next_day, frequency)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'day_count_factor', {start_year, start_month, start_day, end_year, end_month, end_day, convention, next_year, next_month, next_day, frequency});
end
