function [result, err] = schedule(rate, nper, principal)
% SCHEDULE Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.schedule(rate, nper, principal)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Schedule records: number, payment, interest, principal, balance.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'schedule', {rate, nper, principal});
end
