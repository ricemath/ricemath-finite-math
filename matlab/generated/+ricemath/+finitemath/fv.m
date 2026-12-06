function [result, err] = fv(rate, nper, pmt, pv, when)
% FV Compute fv.
% Usage: result = ricemath.finitemath.fv(rate, nper, pmt, pv, when)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   nper: periods.
%   pmt: currency units.
%   pv: currency units.
%   when: 0=end, 1=begin.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'fv', rate, nper, pmt, pv, when);
end
