function [result, err] = xirr(amounts, day_numbers, guess)
% XIRR Internal rate of return of dated cash flows.
% Usage: result = ricemath.finitemath.xirr(amounts, day_numbers, guess)
% Amounts and day numbers are real vectors of the same length; day numbers are integers.
% Output: column vector of double.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'xirr', {amounts, day_numbers, guess});
end
