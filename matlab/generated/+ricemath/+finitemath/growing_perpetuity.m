function [result, err] = growing_perpetuity(rate, growth, payment)
% GROWING_PERPETUITY Compute growing perpetuity.
% Usage: result = ricemath.finitemath.growing_perpetuity(rate, growth, payment)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   growth: fraction per period.
%   payment: currency units.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'growing_perpetuity', rate, growth, payment);
end
