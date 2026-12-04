function result = version()
% VERSION Return the C library version string.
% Usage: result = ricemath.finitemath.version()
% Inputs: none. Output: version text.
% Errors: gateway load errors.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitemath_mex('version');
end
