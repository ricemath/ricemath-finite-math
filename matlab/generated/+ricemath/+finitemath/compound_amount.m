function [result, err] = compound_amount(principal, annual_rate, periods_per_year, years)
% COMPOUND_AMOUNT Compute compound amount.
% Usage: result = ricemath.finitemath.compound_amount(principal, annual_rate, periods_per_year, years)
% Inputs (real arrays, with singleton expansion):
%   principal: currency units.
%   annual_rate: fraction per period.
%   periods_per_year: integer count.
%   years: years.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'compound_amount', principal, annual_rate, periods_per_year, years);
end
