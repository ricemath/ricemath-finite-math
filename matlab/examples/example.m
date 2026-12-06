% EXAMPLE Typical calls through the MATLAB/Octave C binding.
% Copyright (c) 2026 Kevin J. Rice
fprintf('Loan payment: %.12g\n', ricemath.finitemath.pmt(0.005, 12, 1000, 0, 0));
fprintf('Compound amount: %.12g\n', ricemath.finitemath.compound_amount(1000, 0.06, 12, 2));
fprintf('Annuity present value: %.12g\n', ricemath.finitemath.annuity_pv(0.05, 10, 100, 0));
fprintf('Straight-line depreciation: %.12g\n', ricemath.finitemath.straight_line(1000, 100, 3));
fprintf('Determinant: %.12g\n', ricemath.finitemath.determinant(2, [4, 1, 2, 3]));
[result, err] = ricemath.finitemath.fv(-1, 2, 3, 4, 0);
fprintf('Invalid rate: %s (status %.12g, field %s, empty result %.12g)\n', ...
        err.kind_name, err.status, err.field, isempty(result));
