function [result, err] = npv_dated(rate, amounts, times)
% NPV_DATED Net present value; times are years.
% Usage: result = ricemath.finitemath.npv_dated(rate, amounts, times)
% Amounts and day numbers are real vectors of the same length; day numbers are integers.
% Output: column vector of double.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'npv_dated', {rate, amounts, times});
end
