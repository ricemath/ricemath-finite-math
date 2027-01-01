function [result, err] = status_name(code)
% STATUS_NAME Return the C status name text.
% Usage: result = ricemath.finitemath.status_name(code)
% Input: one signed 32-bit status code; no singleton expansion.
% Errors: invalid_input for a noninteger or out-of-range scalar.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'status_name', {code});
end
