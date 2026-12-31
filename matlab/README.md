# MATLAB and Octave

The package calls the C library through one MEX gateway. See [installation and the function reference](../docs/matlab.md).

`ricemath.finitemath.error_kind(code)` extracts the error kind from a complete C status code.
`ricemath.finitemath.status_name(kind)` returns the C name of a status kind; an unknown kind returns `unknown`.
Both take a real scalar integer in the signed 32-bit range. A second output is an empty error array.

The gateway has no tableau callback for `lp_solve_steps`. The combined result records from
`loan_summary`, `loan_compare`, `extra_payment_effect` and `savings_goal` are excluded by this binding's
coverage policy; their individual calculations are available. The reasons are registered in
[language coverage](../docs/language-coverage.md) and described in the function reference.

Run `matlab/tests/run_tests.m` in Octave after building the MEX gateway and native fixture replay producer
as described in `tools/gate.sh`. The helper tests cover encoded and unknown statuses, both output forms,
and invalid inputs; `test_replay.m` also checks the helpers against native fixture error rows.
