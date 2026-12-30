# Release notes

This file lists what is new for a user of `ricemath-finite-math`, release by release.
The newest release is first.

## Unreleased

- New: Rust forms with a standard deviation (first order, independent inputs, value bit for bit the plain result) for `zero_coupon_price_u`, `zero_coupon_yield_u`, `bond_price_u`, `bond_yield_u`, `bond_duration_u`, `schedule_u`, `npv_u`, `npv_dated_u`, `xnpv_with_u`, `xnpv_dates_u`, `loan_summary_u`, `extra_payment_effect_u` and `savings_goal_u`. `mirr` has the reason `uncertain: list input, use Monte Carlo of the caller` in `docs/number-forms/cash_flows.tsv`.
- Build: a review (`SKYBUILD_REVIEW_BASE` set to the base commit) runs only the gate steps of the languages that the change touches, with `tools/gate_scope.py`; the merge gate still runs every step.
- Docs: a first-steps notebook, `notebooks/first_steps.ipynb`, for the Python package. It has three loan and cash flow tasks, a result with an uncertainty, an error, a table and an exercise. The gate checks its stored outputs against the package.
- Fix: with the feature `simd`, `simple_interest_batch` and `straight_line_batch` use the scalar kernel, because the vector code was not faster. Results are unchanged.

- Docs: the Fortran example in the README calls `xnpv`, so its program and its output agree. The build compiles the README program with gfortran, runs it and compares the output with the block under it.
- Fix: the shared C library names itself by its file name (`libricemath_finite_math_capi.so` on Linux, `@rpath/libricemath_finite_math_capi.dylib` on macOS), not by the build folder, so a program linked with it starts on another computer.
- Docs: Kotlin, PHP, Swift and Visual Basic have their own pages, marked as in preparation, and the Languages line links to them.

- Fix: in the compiled Python build `When` is now the same `enum.IntEnum` as in the other Python build, so `fm.fv(..., when=fm.When.BEGIN)` and `when=1` both work, and a wrong integer gives the same `ValueError` in both builds.

- Fix: every wheel job runs `tools/python/stage_licences.sh` before `maturin build` and `tools/python/check_wheel_licences.py` on its wheels before the upload, so a wheel without LICENSE-MIT, LICENSE-APACHE or NOTICE is not published.

- Fix: the source package is built by `tools/python/build_sdist.sh`, which moves LICENSE-MIT, LICENSE-APACHE and NOTICE out of python/ for the build and puts them back, also after a failure. Before, the release job copied them into python/ and maturin stopped with "already added". The source package carries NOTICE at its root too.

- Licences: NOTICE now has the licence texts of the crates that the compiled packages contain (libc, libm, once_cell, pyo3, pyo3-ffi, and the Rust standard library notice). The section is written by `tools/third_party_notices.py --write`, and the gate fails when it is old. The wheel, the npm package and the C archive carry NOTICE with the licence files. libm is listed as MIT only, as its Cargo.toml says.
- Fix: the Rust core builds with Rust 1.85 (the `rust-version` in Cargo.toml). A `let` chain in `limit_warning` is now a plain `let ... else`, with the same results. The gate runs `cargo check` with that toolchain when it is installed (required when `CI=true`).
- Rust: new module `whole_task` with `loan_summary`, `loan_compare`, `extra_payment_effect` and `savings_goal`: a whole loan or savings question in one call and one record (not re-exported at the crate root; the other languages do not have them yet). Money is not rounded to cents. No `_u` form.
- Gate and CI: the tests now run on the unpacked crate package, as a user gets it; tests that read repository files or start other programs are left out of the package and still run in the gate.
- Fix: `double_declining_balance` no longer makes one step for each period. It uses the closed form for the book value before the period, so `life = 4294967295` with a late `period` returns at once (it took about 23 seconds before). The results are unchanged within the documented tolerance for each life up to 200 and each period. No new `InvalidInput` limit was added on `life`. The `_u`, `_propagate`, f32 and C forms share this function.
- Gate: gnatcheck now runs where installed (gate-bin put on PATH); a missing AUnit with gprbuild is an error. Ada: Day_Count_Factor and Propagate split into helpers (no result change).

- Rust API change (for release 0.2.0): `uncertain::Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` are now the shared types of `ricemath-core`, so a measured value goes between the ricemath libraries with no conversion. `uncertain::Fraction` is exported, so `Measured::from_fraction` works. `Measured::new` gives the shared `ricemath_core::measured::UncertainError`; `?` changes it into the local `UncertainError` with the same texts. No result changes.

- Rust API change (for release 0.2.0): the exact fraction of the linear programming functions is now the shared type `ricemath_core::Fraction` (alias `num_core`), exported again as `simplex::Fraction`, so a value goes directly into the other exact libraries. `Frac` stays as a deprecated type alias. `Fraction::new` and `Fraction::from_int` follow the core type (`new` gives `Option`, `from_int` takes an `i128`); `num()` and `den()` are `numer()` and `denom()`; `Frac::from_f64` is `Fraction::from_float_exact` (`Option`); `Frac::to_f64` is `to_float`. The results of `lp_solve`, `lp_solve_steps` and `lp_solve_f64` and each error stay as before. The vendored copy is in `vendor/generated/num-core/` and `tools/check_core_snapshot.py` checks it in the gate.

- CI: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated on our own computers before the merge.

- Gate: when the Ada gnatcheck step fails, it prints each finding (file, line, column and rule) from `gnatcheck.out`, or the gnatcheck output and the path it looked for; a stale `gnatcheck.out` is removed first.
- Excel XLL: `LP_SOLVE` and `LP_SOLVE_EXACT` (ranges in; a column, or a table of numerator and denominator, out). Test: `excel-xll/tests/lp_checks.h`. `lp_solve_steps` takes a callback and is not in the XLL.
- COBOL: `lp_solve`, `lp_solve_exact` and `lp_solve_steps` (direct calls, test `cobol/test/lp.cob`, section Linear programming in `cobol/README.md`).
- Fortran: `bond_price`, `bond_yield`, `bond_duration`, `zero_coupon_price`, `zero_coupon_yield`, `day_count_factor`, `days_between`, `is_leap_year` and `lp_solve_steps` (64-bit). MATLAB and Octave: the same bond and day count functions, the dated cash flow functions (`xnpv`, `xirr` and the others) and `lp_solve`, `lp_solve_exact` (`lp_solve_steps` takes a callback and is not there). Excel XLL: the same bond and day count functions (`BOND_PRICE` and others). Open: XLL `lp_solve` and `lp_solve_exact` (several ranges in, several parts out).
- JavaScript and WebAssembly: `lpSolveExact` and `lpSolveSteps`; Excel add-in: `LP_SOLVE_EXACT`. R: `bond_price`, `bond_yield`, `bond_duration`, `zero_coupon_price`, `zero_coupon_yield`, `day_count_factor`, `days_between`, `is_leap_year` and `lp_solve_steps`. Perl: `is_leap_year`, `days_between`, `day_count_factor`, `zero_coupon_price`, `zero_coupon_yield`, `bond_price`, `bond_yield`, `bond_duration` and the measured forms of eleven loan, annuity, depreciation and payment-part functions. Perl: `lp_solve_exact` and `lp_solve_steps` (module `Simplex`, `Math::BigRat` fractions).
- Go, Ada, JavaScript and the Excel add-in: exact linear programming (`LpSolve`, `Simplex.Solve`, `lpSolve`, `LP_SOLVE`); MATLAB and Octave, COBOL and the Excel XLL follow.
- Python: `wheels.yml` builds a source package (no built library; the ctypes layer can load the pyo3 module file) and wheels for free-threaded Python 3.14t; both are uploaded as `extra-*` artifacts and are not published.
- Dated cash flows (`npv_dated`, `irr_dated`, `xnpv`, `xnpv_with`, `xirr`, `xirr_all`, `xnpv_u`, `xirr_u`) in Go, Ada, WebAssembly and JavaScript, and the Excel add-in (`NPV_ON_DATES` and others).
- Ada: every function with an uncertainty form in the C header has a `Measured` overload. The test `tests/ada_uncertain_coverage.rs` is in the gate and fails when one is missing.
- C: new exports `rm_finite_lp_solve`, `rm_finite_lp_solve_exact` and `rm_finite_lp_solve_steps` for exact linear programming. C#, Java, Python, Fortran and R now have them; MATLAB and Octave, COBOL and the Excel XLL follow.
- Rust: new module `dated` (`xnpv`, `xnpv_with`, `xnpv_dates`, `xirr`, `xirr_all`, `npv_dated`, `irr_dated`, `xnpv_u`, `xirr_u`): present value and rate of return for cash flows on dates. Present functions do not change; other languages follow.
- C, C#, Java, Python, Perl, R and Fortran: the dated cash flow functions (`xnpv`, `xirr` and the others), with dates as 64-bit day numbers; MATLAB, COBOL and the Excel add-in follow.
- Rust: new module `simplex` (`lp_solve`, `lp_solve_steps`, `lp_solve_f64`, exact two-phase simplex with shadow prices and every tableau). Present functions do not change; other languages follow.
- C archives: the release has an archive for Windows on Arm64, and x86-64-v3 and x86-64-v4 archives for Linux and Windows (FMA off, replayed against the baseline results). The normal archive stays the recommended one.
- Rust: new modules `bonds` (`bond_price`, `bond_yield`, `bond_duration`, `zero_coupon_price`, `zero_coupon_yield`) and `daycount` (`is_leap_year`, `days_between`, `day_count_factor` with 30/360, Actual/360, /365, /364 and Actual/Actual ISDA and ICMA). Present functions do not change; other languages follow.
- C, Python, C# and Java: the bond, zero-coupon and day count functions, for `double` and `float`, with a replay of the reference files; R, Fortran, COBOL, MATLAB, Octave, Perl and Excel follow.
- Go, Ada, JavaScript (WebAssembly) and the Excel Office add-in: the bond, zero-coupon and day count functions (Go and Ada are native ports), with a replay of the reference files; R, Fortran, COBOL, MATLAB, Octave, Perl and the Excel XLL follow.
- C#: each in-scope method has an overload of the same name that takes `Measured(Value, StdDev)` for each real input and returns a `MeasuredResult` (value, std_dev, gradient, `Warnings`, `IsAvailable`). The methods that end in `Propagate` take spans and a correlation matrix. A bad std_dev throws `ErrorKind.InvalidStdDev`. Plain calls do not change.

- Excel (the Office add-in and the XLL): 26 functions have a `_U` form, for example `FINITEMATH.PMT_U`. It takes the inputs of the plain function, then one standard deviation for each measured input, and it returns a row of value, std_dev and note. Existing formulas do not change.
- Java: `java/README.md` shows the plain call first, states that plain calls do not change, and has a later section with plain and measured calls side by side. `CompatibilityTest` checks the plain signatures, result bits, errors and the README order.
- COBOL: each function with an uncertainty form now has an entry that ends in `-U` (for example `PERFORM RM-PMT-U`). It takes one value and one standard deviation for each real input, calls the C `_propagate` function with the arrays by reference, and gives the gradient and a note with its text. The example `cobol/example/uncertain.cob` shows the note. The plain calls do not change.
- The .NET package `RiceMath.FiniteMath` carries the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The workflow `nuget.yml` builds, tests and publishes it on a `v*` tag.
- Fortran: each function with an uncertainty form now has a measured call of the same name (`rm_measured` inputs, `rm_measured_result` with gradient and note, optional `corr`). Plain calls do not change.
- The Ada library uses the machine epsilon of each float type (`Real'Model_Epsilon`) for its singular-matrix thresholds and its solver stop rule. For `Float` these are 8 times smaller than before, so a nearly singular matrix may now be solved rather than reported singular, and a root may differ in the last digits; for `Long_Float` the values are unchanged.
- The C library has `rm_finite_<name>_propagate` and `_propagate_f32` for every uncertain function: arrays of values and standard deviations, an optional correlation matrix, the full gradient and a note. The plain calls do not change.
- The C library has an optional header, `ricemath_finite_math_uncertain.h`, with the measured types `rm_measured`, `rm_measured_out` and their `f32` forms, the note encoding and `rm_finite_math_note_text`. The plain header is unchanged. The C archive holds both headers.
- The C library, the WebAssembly module and the JavaScript wrapper are in the repository. Each has a page in `docs/`.
- The fast SIMD code is optional. You switch it on with the `simd` feature. The default build has no unsafe code.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Python 0.1.1 and JavaScript 0.1.1 (2026-12-11)

- The Python package `pyrmathfinitemath` is on PyPI. It has the same functions as the Rust crate.
- The JavaScript package `@ricemath/finite-math` is on npm. It runs the library as a WebAssembly module and gives the same results as the Rust build, bit for bit.

## Rust 0.1.1 (2026-12-08)

- The crate `ricemath-finite-math` is on crates.io. This release keeps the functions of 0.1.0 and has the new version number in the whole package.

## Rust 0.1.0 (2026-12-08)

First release of the crate `ricemath-finite-math`. It works with `f32` and `f64`, needs no allocation, and can run without the standard library (`no_std`).

- Time value of money: `fv`, `pv`, `pmt`, `nper`, `rate`, `ipmt`, `ppmt`. They follow the sign rule and the `when` rule of numpy-financial, with stable forms near a rate of 0.
- Cash flows: `npv`, `irr`, `mirr`.
- Interest: `simple_interest`, `compound_amount`, `continuous_amount`, `effective_rate`, `nominal_rate`, `time_to_multiple`.
- Annuities: `annuity_pv`, `annuity_fv`, `growing_annuity_pv`, `perpetuity`, `growing_perpetuity`, `sinking_fund_payment`.
- Loan tables: `schedule`, `balance_after`, `total_interest`, `total_paid`.
- Depreciation: `straight_line`, `declining_balance`, `double_declining_balance`, `sum_of_years_digits`.
- Matrices: `add`, `multiply`, `power`, `determinant`, `solve`, `inverse`.
- Markov chains: `is_row_stochastic`, `distribution_after`, `stationary_distribution`.
- Absorbing chains: `fundamental_matrix`, `expected_steps`, `absorption_probabilities`.
- All 42 functions are available at the crate root.
- Checked results: the results agree with a calculation at 80 digits, within the stated error limits. See [the validation report](docs/validation-report.json).
