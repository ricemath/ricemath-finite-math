function [result, err] = sum_of_years_digits(cost, salvage, life, period)
% SUM_OF_YEARS_DIGITS Compute sum of years digits.
% Usage: result = ricemath.finitemath.sum_of_years_digits(cost, salvage, life, period)
% Inputs (real arrays, with singleton expansion):
%   cost: currency units.
%   salvage: currency units.
%   life: integer count.
%   period: integer count.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'sum_of_years_digits', cost, salvage, life, period);
end
