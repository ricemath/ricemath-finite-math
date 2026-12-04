function [result, err] = simple_interest(principal, rate, time)
% SIMPLE_INTEREST Compute simple interest.
% Usage: result = ricemath.finitemath.simple_interest(principal, rate, time)
% Inputs (real arrays, with singleton expansion):
%   principal: currency units.
%   rate: fraction per period.
%   time: periods.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'simple_interest', principal, rate, time);
end
