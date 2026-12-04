function [result, err] = ipmt(rate, per, nper, pv, fv, when)
% IPMT Compute ipmt.
% Usage: result = ricemath.finitemath.ipmt(rate, per, nper, pv, fv, when)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   per: integer count.
%   nper: periods.
%   pv: currency units.
%   fv: currency units.
%   when: 0=end, 1=begin.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'ipmt', rate, per, nper, pv, fv, when);
end
