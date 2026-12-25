function [result, err] = xirr_all(amounts, day_numbers, low, high)
% XIRR_ALL Every root between low and high (at most 32), as a column vector.
% Usage: result = ricemath.finitemath.xirr_all(amounts, day_numbers, low, high)
% Amounts and day numbers are real vectors of the same length; day numbers are integers.
% Output: column vector of double.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'xirr_all', {amounts, day_numbers, low, high});
end
