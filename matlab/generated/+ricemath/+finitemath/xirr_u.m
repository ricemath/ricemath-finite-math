function [result, err] = xirr_u(amounts, amount_std_devs, day_numbers, guess)
% XIRR_U Value and standard deviation of xirr, from a standard deviation for each input.
% Usage: result = ricemath.finitemath.xirr_u(amounts, amount_std_devs, day_numbers, guess)
% Amounts and day numbers are real vectors of the same length; day numbers are integers.
% Output: column vector of double.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'xirr_u', {amounts, amount_std_devs, day_numbers, guess});
end
