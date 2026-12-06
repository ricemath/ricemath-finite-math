function [result, err] = effective_rate(nominal_rate, periods_per_year)
% EFFECTIVE_RATE Compute effective rate.
% Usage: result = ricemath.finitemath.effective_rate(nominal_rate, periods_per_year)
% Inputs (real arrays, with singleton expansion):
%   nominal_rate: fraction per period.
%   periods_per_year: integer count.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'effective_rate', nominal_rate, periods_per_year);
end
