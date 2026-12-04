function [result, err] = annuity_pv(rate, nper, payment, when)
% ANNUITY_PV Compute annuity pv.
% Usage: result = ricemath.finitemath.annuity_pv(rate, nper, payment, when)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   nper: periods.
%   payment: currency units.
%   when: 0=end, 1=begin.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'annuity_pv', rate, nper, payment, when);
end
