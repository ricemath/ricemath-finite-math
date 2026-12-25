function [result, err] = zero_coupon_price(face, yield_rate, frequency, years)
% ZERO_COUPON_PRICE Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.zero_coupon_price(face, yield_rate, frequency, years)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'zero_coupon_price', {face, yield_rate, frequency, years});
end
