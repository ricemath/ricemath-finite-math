function result = solve(n, a, b)
% SOLVE Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.solve(n, a, b)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Schedule records: number, payment, interest, principal, balance.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitemath_call('solve', {n, a, b});
end
