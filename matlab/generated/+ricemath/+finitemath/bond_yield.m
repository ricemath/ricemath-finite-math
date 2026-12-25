function [result, err] = bond_yield(dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)
% BOND_YIELD Call the C library; vectors use row-order matrix storage.
% Usage: result = ricemath.finitemath.bond_yield(dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)
% Dimensions and counts are scalars; slices are full real vectors.
% Output: column vector (single if any input is single).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'bond_yield', {dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction});
end
