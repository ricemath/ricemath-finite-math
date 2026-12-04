function result = straight_line(cost, salvage, life)
% STRAIGHT_LINE Compute straight line.
% Usage: result = ricemath.finitemath.straight_line(cost, salvage, life)
% Inputs (real arrays, with singleton expansion):
%   cost: currency units.
%   salvage: currency units.
%   life: integer count.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitemath_call('straight_line', cost, salvage, life);
end
