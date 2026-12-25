function [result, err] = irr_dated(amounts, times)
% IRR_DATED Internal rate of return; times are years.
% Usage: result = ricemath.finitemath.irr_dated(amounts, times)
% Amounts and day numbers are real vectors of the same length; day numbers are integers.
% Output: column vector of double.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'irr_dated', {amounts, times});
end
