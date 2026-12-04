function [result, err] = perpetuity(rate, payment, when)
% PERPETUITY Compute perpetuity.
% Usage: result = ricemath.finitemath.perpetuity(rate, payment, when)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   payment: currency units.
%   when: 0=end, 1=begin.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'perpetuity', rate, payment, when);
end
