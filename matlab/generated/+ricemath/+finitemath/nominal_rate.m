function [result, err] = nominal_rate(effective_rate, periods_per_year)
% NOMINAL_RATE Compute nominal rate.
% Usage: result = ricemath.finitemath.nominal_rate(effective_rate, periods_per_year)
% Inputs (real arrays, with singleton expansion):
%   effective_rate: fraction per period.
%   periods_per_year: integer count.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'nominal_rate', effective_rate, periods_per_year);
end
