# Changelog

## Unreleased

- Repository seeded from the ricemath-fluid-friction seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `When`, `Error`, the input checks, a private
  bracketing root solver.
- `fv`, `pv` and `pmt` with the numpy-financial sign and `when` rules and stable forms near rate 0, with the
  replay of every fixture row (f64 and f32) and the inverse checks.
- Stub modules and specs for the other 39 functions; fixtures for all of them with an mpmath oracle, a second
  mpmath route and numpy.linalg values; fixture and spec checks in the gate.
