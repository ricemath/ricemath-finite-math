# Benchmarks of the batch API

Rerun with:

```
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

Each row is the median of 7 runs, in nanoseconds per lane (per output element for `multiply`). `scalar loop` calls the scalar function per lane (a naive triple loop for `multiply`). `batch scalar kernel` runs the batch API with RICEMATH_FINITE_MATH_BATCH_KERNEL=scalar. `batch SIMD kernel` runs it with the kernel chosen at run time. The two kernel ways run in a child process, because the kernel is read once per process. Sizes are 1 000 and 100 000 lanes, and square matrices of 16 and 128 (the `--quick` run uses smaller sizes). Before timing, each way is checked to equal the scalar loop bit for bit.

Machine: x86_64, 2 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.0 (0ef1bc386 2026-11-09)

| function | type | size | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---|---|---|---|---|
| simple_interest_batch | f64 | 1000 | 4.907 | 5.680 | 22.102 | 0.26x |
| straight_line_batch | f64 | 1000 | 7.188 | 8.698 | 14.920 | 0.58x |
| simple_interest_batch | f64 | 100000 | 5.535 | 6.172 | 6.888 | 0.90x |
| straight_line_batch | f64 | 100000 | 8.412 | 11.026 | 10.085 | 1.09x |
| multiply | f64 | 16x16 | 11.418 | 9.137 | 10.047 | 0.91x |
| multiply | f64 | 128x128 | 133.908 | 39.954 | 35.076 | 1.14x |
| simple_interest_batch | f32 | 1000 | 7.874 | 9.047 | 8.980 | 1.01x |
| straight_line_batch | f32 | 1000 | 9.631 | 10.815 | 10.822 | 1.00x |
| simple_interest_batch | f32 | 100000 | 9.185 | 10.766 | 10.686 | 1.01x |
| straight_line_batch | f32 | 100000 | 11.717 | 13.888 | 13.930 | 1.00x |
| multiply | f32 | 16x16 | 13.141 | 6.477 | 9.879 | 0.66x |
| multiply | f32 | 128x128 | 140.391 | 22.097 | 22.101 | 1.00x |

The SIMD kernel is slower than the scalar kernel for: simple_interest_batch f64 1000; straight_line_batch f64 1000; simple_interest_batch f64 100000; multiply f64 16x16; straight_line_batch f32 1000; straight_line_batch f32 100000; multiply f32 16x16; multiply f32 128x128.

The numbers vary per machine. The gate does not compare them. Every result equals the scalar code bit for bit on every target.
