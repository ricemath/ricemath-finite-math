function [result, err] = mirr(values, finance_rate, reinvest_rate)
% MIRR Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.mirr(values, finance_rate, reinvest_rate)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'mirr', {values, finance_rate, reinvest_rate});
end
