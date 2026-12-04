function result = time_to_multiple(rate, multiple)
% TIME_TO_MULTIPLE Compute time to multiple.
% Usage: result = ricemath.finitemath.time_to_multiple(rate, multiple)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   multiple: dimensionless ratio.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitemath_call('time_to_multiple', rate, multiple);
end
