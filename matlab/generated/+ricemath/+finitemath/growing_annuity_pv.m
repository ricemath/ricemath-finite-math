function [result, err] = growing_annuity_pv(rate, growth, nper, payment)
% GROWING_ANNUITY_PV Compute growing annuity pv.
% Usage: result = ricemath.finitemath.growing_annuity_pv(rate, growth, nper, payment)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   growth: fraction per period.
%   nper: periods.
%   payment: currency units.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'growing_annuity_pv', rate, growth, nper, payment);
end
