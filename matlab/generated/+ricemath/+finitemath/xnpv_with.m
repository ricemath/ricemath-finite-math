function [result, err] = xnpv_with(rate, amounts, day_numbers, year_days)
% XNPV_WITH Like xnpv with the number of days in a year.
% Usage: result = ricemath.finitemath.xnpv_with(rate, amounts, day_numbers, year_days)
% Amounts and day numbers are real vectors of the same length; day numbers are integers.
% Output: column vector of double.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'xnpv_with', {rate, amounts, day_numbers, year_days});
end
