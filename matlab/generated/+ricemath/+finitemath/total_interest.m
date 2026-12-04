function [result, err] = total_interest(rate, nper, principal)
% TOTAL_INTEREST Compute total interest.
% Usage: result = ricemath.finitemath.total_interest(rate, nper, principal)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   nper: integer count.
%   principal: currency units.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'total_interest', rate, nper, principal);
end
