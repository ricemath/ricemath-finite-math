function [result, err] = lp_solve_exact(sense, n, m, c_num, c_den, a_num, a_den, relations, b_num, b_den)
% LP_SOLVE_EXACT Solve a linear program with fractions (int64 numerator and denominator). Result: status, then each number of lp_solve as numerator and denominator.
% Usage: result = ricemath.finitemath.lp_solve_exact(sense, n, m, c_num, c_den, a_num, a_den, relations, b_num, b_den)
% sense: 0 maximize, 1 minimize. relations: -1 <=, 0 =, 1 >=. a is m*n, row-major.
% Output: column vector [status; numerators; denominators]. Each half holds objective,
% x, slack, dual, reduced_cost in this order; only the status when it is not 0.
% Numerators and denominators are integers below 2^53.
% Errors: ricemath:finitemath:<kind>, including length_mismatch.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitemath_call(nargout, 'lp_solve_exact', {sense, n, m, c_num, c_den, a_num, a_den, relations, b_num, b_den});
end
