function [result, err] = xnpv(rate, amounts, day_numbers)
% XNPV Net present value of dated cash flows; days are day numbers.
% Usage: result = ricemath.finitemath.xnpv(rate, amounts, day_numbers)
% Amounts and day numbers are real vectors of the same length; day numbers are integers.
% Output: column vector of double.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'xnpv', {rate, amounts, day_numbers});
end
