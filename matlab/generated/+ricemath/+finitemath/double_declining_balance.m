function [result, err] = double_declining_balance(cost, salvage, life, period)
% DOUBLE_DECLINING_BALANCE Compute double declining balance.
% Usage: result = ricemath.finitemath.double_declining_balance(cost, salvage, life, period)
% Inputs (real arrays, with singleton expansion):
%   cost: currency units.
%   salvage: currency units.
%   life: integer count.
%   period: integer count.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'double_declining_balance', cost, salvage, life, period);
end
