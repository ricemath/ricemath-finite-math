# MATLAB and Octave

## Status

The `ricemath.finitemath` functions call the C library through one MEX gateway. The binding and Octave package
are not published. The gate builds and tests with Octave; MATLAB compilation and `checkcode` are owner steps
(D54), requiring an owner-provided MATLAB licence. No MATLAB licence is needed for the Octave route.

## Build with Octave

Run these commands from the repository root with Cargo, Octave 8 or newer, Python 3 (for the function
inventory), and `mkoctfile` installed:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-finite-math-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_finitemath_mex.mex
```

In Octave, from the same root:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'pkg'));
eval(fileread('matlab/examples/example.m'));
archive = build_pkg(fullfile(tempdir(), 'ricemath-package'), ...
                    fullfile(root, 'target', 'matlab', 'ricemath_finitemath_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-finitemath');
```

`build_pkg(out_dir, mex_file)` returns the absolute archive path. Its output directory must resolve outside
this checkout, including through symbolic links. Temporary staging is removed on exit. The archive includes
support sources, the generated namespace, prebuilt MEX, DESCRIPTION, INDEX from `gen_mex.py --list`, and both
licences. Installation needs no compilation; rebuild for a different platform or Octave MEX ABI.
Remove it with `pkg unload ricemath-finitemath` then `pkg uninstall -local ricemath-finitemath`.

## Build with MATLAB

First build the C static library with the Cargo command above. In MATLAB, from the repository root, on a Unix
host:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_finite_math_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_finitemath_mex');
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
```

Create `target/matlab` first. Adapt the static-library name and system linker flags for the target platform.
This `mex` command is not run by the gate. Run MATLAB `checkcode` separately as the owner step specified by
D54. The Octave `pkg` builder is for Octave; MATLAB uses the source paths above.

## API

All arguments are required. `when` is numeric `0` (end) or `1` (beginning); rates are fractions per period.
TVM receipts are positive and payments negative; annuities use positive amounts. See [the C API](c-api.md)
for input domains. Each computing C export has an `_f32` twin: any `single` input selects it and a `single`
result; otherwise inputs and results are `double`. `version()` returns text and has no f32 twin.

Dimensions and counts must be finite integers in range. Scalars support singleton expansion of full real
numeric arrays; sparse, complex and nonnumeric inputs are rejected. Vector functions require full real row
or column vectors and scalar dimensions. Matrices use **row order**: pass `reshape(A.', [], 1)` and reshape
flat column output with `reshape(result, cols, rows).'`.

| C export (double) | MATLAB / Octave call and arguments | Result / fields |
|---|---|---|
| `rm_finite_absorption_probabilities` | `ricemath.finitemath.absorption_probabilities(t, a, q, r)` | t*a probabilities |
| `rm_finite_add` | `ricemath.finitemath.add(rows, cols, a, b)` | rows*cols values |
| `rm_finite_annuity_fv` | `ricemath.finitemath.annuity_fv(rate, nper, payment, when)` | numeric scalar / expanded array |
| `rm_finite_annuity_pv` | `ricemath.finitemath.annuity_pv(rate, nper, payment, when)` | numeric scalar / expanded array |
| `rm_finite_balance_after` | `ricemath.finitemath.balance_after(rate, nper, principal, k)` | numeric scalar / expanded array |
| `rm_finite_compound_amount` | `ricemath.finitemath.compound_amount(principal, annual_rate, periods_per_year, years)` | numeric scalar / expanded array |
| `rm_finite_continuous_amount` | `ricemath.finitemath.continuous_amount(principal, annual_rate, years)` | numeric scalar / expanded array |
| `rm_finite_declining_balance` | `ricemath.finitemath.declining_balance(cost, salvage, life, period)` | numeric scalar / expanded array |
| `rm_finite_determinant` | `ricemath.finitemath.determinant(n, a)` | numeric scalar |
| `rm_finite_distribution_after` | `ricemath.finitemath.distribution_after(n, p, start, steps)` | n probabilities |
| `rm_finite_double_declining_balance` | `ricemath.finitemath.double_declining_balance(cost, salvage, life, period)` | numeric scalar / expanded array |
| `rm_finite_effective_rate` | `ricemath.finitemath.effective_rate(nominal_rate, periods_per_year)` | numeric scalar / expanded array |
| `rm_finite_expected_steps` | `ricemath.finitemath.expected_steps(t, q)` | t values |
| `rm_finite_fundamental_matrix` | `ricemath.finitemath.fundamental_matrix(t, q)` | t*t values |
| `rm_finite_fv` | `ricemath.finitemath.fv(rate, nper, pmt, pv, when)` | numeric scalar / expanded array |
| `rm_finite_growing_annuity_pv` | `ricemath.finitemath.growing_annuity_pv(rate, growth, nper, payment)` | numeric scalar / expanded array |
| `rm_finite_growing_perpetuity` | `ricemath.finitemath.growing_perpetuity(rate, growth, payment)` | numeric scalar / expanded array |
| `rm_finite_inverse` | `ricemath.finitemath.inverse(n, a)` | n*n values |
| `rm_finite_ipmt` | `ricemath.finitemath.ipmt(rate, per, nper, pv, fv, when)` | numeric scalar / expanded array |
| `rm_finite_irr` | `ricemath.finitemath.irr(values)` | numeric scalar |
| `rm_finite_is_row_stochastic` | `ricemath.finitemath.is_row_stochastic(n, p, tol)` | numeric scalar 0 or 1 |
| `rm_finite_mirr` | `ricemath.finitemath.mirr(values, finance_rate, reinvest_rate)` | numeric scalar |
| `rm_finite_multiply` | `ricemath.finitemath.multiply(m, k, p, a, b)` | m*p values |
| `rm_finite_nominal_rate` | `ricemath.finitemath.nominal_rate(effective_rate, periods_per_year)` | numeric scalar / expanded array |
| `rm_finite_nper` | `ricemath.finitemath.nper(rate, pmt, pv, fv, when)` | numeric scalar / expanded array |
| `rm_finite_npv` | `ricemath.finitemath.npv(rate, values)` | numeric scalar |
| `rm_finite_perpetuity` | `ricemath.finitemath.perpetuity(rate, payment, when)` | numeric scalar / expanded array |
| `rm_finite_pmt` | `ricemath.finitemath.pmt(rate, nper, pv, fv, when)` | numeric scalar / expanded array |
| `rm_finite_power` | `ricemath.finitemath.power(n, a, e)` | n*n values |
| `rm_finite_ppmt` | `ricemath.finitemath.ppmt(rate, per, nper, pv, fv, when)` | numeric scalar / expanded array |
| `rm_finite_pv` | `ricemath.finitemath.pv(rate, nper, pmt, fv, when)` | numeric scalar / expanded array |
| `rm_finite_rate` | `ricemath.finitemath.rate(nper, pmt, pv, fv, when)` | numeric scalar / expanded array |
| `rm_finite_schedule` | `ricemath.finitemath.schedule(rate, nper, principal)` | 5*nper values: number, payment, interest, principal, balance per period |
| `rm_finite_simple_interest` | `ricemath.finitemath.simple_interest(principal, rate, time)` | numeric scalar / expanded array |
| `rm_finite_sinking_fund_payment` | `ricemath.finitemath.sinking_fund_payment(rate, nper, future_value, when)` | numeric scalar / expanded array |
| `rm_finite_solve` | `ricemath.finitemath.solve(n, a, b)` | n values |
| `rm_finite_stationary_distribution` | `ricemath.finitemath.stationary_distribution(n, p)` | n probabilities |
| `rm_finite_straight_line` | `ricemath.finitemath.straight_line(cost, salvage, life)` | numeric scalar / expanded array |
| `rm_finite_sum_of_years_digits` | `ricemath.finitemath.sum_of_years_digits(cost, salvage, life, period)` | numeric scalar / expanded array |
| `rm_finite_time_to_multiple` | `ricemath.finitemath.time_to_multiple(rate, multiple)` | numeric scalar / expanded array |
| `rm_finite_total_interest` | `ricemath.finitemath.total_interest(rate, nper, principal)` | numeric scalar / expanded array |
| `rm_finite_total_paid` | `ricemath.finitemath.total_paid(rate, nper, principal)` | numeric scalar / expanded array |
| `rm_finite_version` | `ricemath.finitemath.version()` | version text |

The wrapper allocates output/work buffers and checks lengths. `npv` needs at least one cash flow; `irr` and
`mirr` need two. Square matrices have `n*n` entries; `solve` and `distribution_after` vectors have `n`.
Absorbing chains take `t*t` entries in `q`, `t*a` in `r`. Schedule records have five entries per period,
starting at period 1 and ending with exactly zero balance.

Computing functions accept `value = ricemath.finitemath.fv(...)` or
`[value, err] = ricemath.finitemath.fv(...)`; success gives `err = []`. On C/gateway failure, two outputs give
an empty value and error struct; one output throws `ricemath:finitemath:<kind>`. Kinds: `invalid_input`,
`length_mismatch`, `singular`, `no_value`, `no_solution`, `null_pointer`, `panic`, `unknown_error`.
Support-layer validation (such as incompatible shapes or sparse input) throws
`ricemath:finitemath:invalid_input` even with two outputs. `version()` accepts only one output.

Error fields: `status` (full C code), `kind_name`, `field`, `reason`, `message`. Optional `expected`, `found`,
`index` are uint64; `expected_value`, `found_value` are double. They appear only when marked present in the C
detail. Status encodes kind and argument position (see the C API); `field` identifies the core input.
Errors use no stored state.

## Bits

The gateway calls Rust C exports, whose transcendental functions use `libm`. The gate compares all 6,234
fixture rows (3,129 double, 3,105 single) against native Rust result bits, full status codes, messages and
optional details. Single results are widened exactly. Core tests separately check independent oracle values.
Results are binary floats with no currency rounding.

## Lint and tests

Run `tools/gate.sh` from the repository root. It checks `python3 -I tools/matlab/gen_mex.py --check`, runs
`mh_style matlab/`, `mh_lint matlab/`, `mh_metric --ci matlab/`, and lints the C gateway with GCC warnings and
analyzer, clang-tidy and cppcheck when available. Never hand edit `matlab/generated/`.

`matlab/tests/run_tests.m` discovers every `test_*.m` and runs its `%!test` blocks. The gate supplies native
replay results through `RICEMATH_FINITE_MATH_RESULTS`. `test_docs.m` checks the script, output and function
inventory; output mismatches name the line. `test_pkg.m` builds, installs, loads, calls and uninstalls the
archive in a child Octave process with a temporary prefix, package list and isolated XDG directories.
`onCleanup` removes temporary folders on failure too. These tests run in under one minute.

Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

## Example

Evaluate `matlab/examples/example.m` after adding the binding paths above:

```matlab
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
```

<!-- expected output of matlab/examples/example.m -->
```text
Loan payment: -86.0664297071
Compound amount: 1127.15977621
Annuity present value: 772.173492918
Straight-line depreciation: 300
Determinant: 10
Invalid rate: invalid_input (status 257, field rate, empty result 1)
```
