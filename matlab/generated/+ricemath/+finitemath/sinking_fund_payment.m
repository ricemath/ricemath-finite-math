function [result, err] = sinking_fund_payment(rate, nper, future_value, when)
% SINKING_FUND_PAYMENT Compute sinking fund payment.
% Usage: result = ricemath.finitemath.sinking_fund_payment(rate, nper, future_value, when)
% Inputs (real arrays, with singleton expansion):
%   rate: fraction per period.
%   nper: periods.
%   future_value: currency units.
%   when: 0=end, 1=begin.%
% Output: numeric array; any single input selects the C f32 export.
% Errors: ricemath:finitemath:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'sinking_fund_payment', rate, nper, future_value, when);
end
