function [result, err] = balance_after(rate, nper, principal, k)
% BALANCE_AFTER Compute balance after.
% Usage: result = ricemath.finitemath.balance_after(rate, nper, principal, k)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   nper: integer count.
%   principal: currency units.
%   k: integer count.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'balance_after', rate, nper, principal, k);
end
