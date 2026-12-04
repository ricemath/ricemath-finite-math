# Changelog

## Unreleased

- SIMD kernels require the opt-in `simd` feature; the default scalar build forbids unsafe code.

- C library `capi/` (static and shared library, header `capi/include/ricemath_finite_math.h`, every function in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/finite-math`, private, not published); every fixture row replays under Node with the bits of the native build.

## 0.1.0 (not yet published)

- Shared API: sealed `Float` trait (`f32`, `f64`, `libm`), `When`, `Error`; `no_std`, no allocation.
- Time-value functions follow the numpy-financial sign and `when` rules, with stable forms near rate 0.
- `tvm`: `fv`, `pv`, `pmt`.
- `periods_rate`: `nper`, `rate`.
- `payment_parts`: `ipmt`, `ppmt`.
- `cash_flows`: `npv`, `irr`, `mirr`.
- `interest`: `simple_interest`, `compound_amount`, `continuous_amount`, `effective_rate`, `nominal_rate`, `time_to_multiple`.
- `annuity`: `annuity_pv`, `annuity_fv`, `growing_annuity_pv`, `perpetuity`, `growing_perpetuity`, `sinking_fund_payment`.
- `amortization`: `schedule`, `balance_after`, `total_interest`, `total_paid`.
- `depreciation`: `straight_line`, `declining_balance`, `double_declining_balance`, `sum_of_years_digits`.
- `matrix`: `add`, `multiply`, `power`.
- `linsys`: `determinant`, `solve`, `inverse`.
- `markov`: `is_row_stochastic`, `distribution_after`, `stationary_distribution`.
- `absorbing`: `fundamental_matrix`, `expected_steps`, `absorption_probabilities`.
- Validation: generated fixtures for both float types, mpmath routes O and S, numpy.linalg route X
  for matrices, and route P property checks. The gate compares the measured route O errors with
  [the validation report](docs/validation-report.json).
- Root re-exports for all 42 public functions; owner steps in the
  [release checklist](docs/release-checklist-0.1.md).
