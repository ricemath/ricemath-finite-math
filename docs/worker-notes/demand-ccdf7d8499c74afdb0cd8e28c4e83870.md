Continue retained SIMD benchmark implementation; resolve the reported numeric-cast lint.
Preserve benchmark measurements, README scope, dependencies, and library source.
Reproduce the failure, apply the smallest fix, then run focused checks and the declared gate.
Reproduced clippy failure: f64-to-f64 cast in the float macro. Replaced macro with explicit f64/f32 implementations; quick benchmark started. Measured document was absent and will be generated.
Quick and full benchmarks passed; generated docs/benchmarks.md with all 12 measured rows. Three document tests and workspace all-target clippy passed. Running the full gate next.
