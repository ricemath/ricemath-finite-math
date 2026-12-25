function [result, err] = lp_solve(sense, n, m, c, a, relations, b)
% LP_SOLVE Solve a linear program. Result: status, objective, x(n), slack(m), dual(m), reduced_cost(n).
% Usage: result = ricemath.finitemath.lp_solve(sense, n, m, c, a, relations, b)
% sense: 0 maximize, 1 minimize. relations: -1 <=, 0 =, 1 >=. a is m*n, row-major.
% Output: column vector [status; objective; x; slack; dual; reduced_cost]; only the
% status when it is not 0 (1 infeasible, 2 unbounded).
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'lp_solve', {sense, n, m, c, a, relations, b});
end
