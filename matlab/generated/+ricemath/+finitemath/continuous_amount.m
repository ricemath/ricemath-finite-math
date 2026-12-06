function [result, err] = continuous_amount(principal, annual_rate, years)
% CONTINUOUS_AMOUNT Compute continuous amount.
% Usage: result = ricemath.finitemath.continuous_amount(principal, annual_rate, years)
% Inputs (real arrays, with singleton expansion):
%   principal: currency units.
%   annual_rate: fraction per period.
%   years: years.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'continuous_amount', principal, annual_rate, years);
end
