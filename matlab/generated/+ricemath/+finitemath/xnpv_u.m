function [result, err] = xnpv_u(rate, rate_std_dev, amounts, amount_std_devs, day_numbers)
% XNPV_U Value and standard deviation of xnpv, from a standard deviation for each input.
% Usage: result = ricemath.finitemath.xnpv_u(rate, rate_std_dev, amounts, amount_std_devs, day_numbers)
% Amounts and day numbers are real vectors of the same length; day numbers are integers.
% Output: column vector of double.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'xnpv_u', {rate, rate_std_dev, amounts, amount_std_devs, day_numbers});
end
