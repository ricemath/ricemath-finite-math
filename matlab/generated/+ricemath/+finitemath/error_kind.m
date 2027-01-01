function [result, err] = error_kind(code)
% ERROR_KIND Return the C error kind number.
% Usage: result = ricemath.finitemath.error_kind(code)
% Input: one signed 32-bit status code; no singleton expansion.
% Errors: invalid_input for a noninteger or out-of-range scalar.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'error_kind', {code});
end
