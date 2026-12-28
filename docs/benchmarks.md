# Benchmarks of the batch API

Rerun with:

```
# SIMD comparison
cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
# Scalar only (default features)
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

Each row is the median of 7 runs, in nanoseconds per lane (per output element for `multiply`). `scalar loop` calls the scalar function per lane (a naive triple loop for `multiply`). `batch scalar kernel` runs the batch API with RICEMATH_FINITE_MATH_BATCH_KERNEL=scalar. `batch SIMD kernel` runs it with the kernel chosen at run time. The two kernel ways run in a child process, because the kernel is read once per process. Sizes are 1 000 and 100 000 lanes, and square matrices of 16 and 128 (the `--quick` run uses smaller sizes). Before timing, each way is checked to equal the scalar loop bit for bit.

For lane `k`, simple interest uses `principal = 1000 + k`, `rate = 0.01 + 0.0001 * k / lanes`, and `time = 1 + k % 30`. Straight-line depreciation uses `cost = 10000 + k`, `salvage = k % 1000`, and `life = 1 + k % 40`. Both dense input matrices have entries `1 / (1 + i + j)`.

Machine: x86_64, 2 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.0 (0ef1bc386 2026-11-09)

| function | type | size | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---|---|---|---|---|
| simple_interest_batch | f64 | 1000 | 4.776 | 21.423 | 21.675 | 0.99x |
| straight_line_batch | f64 | 1000 | 6.894 | 8.681 | 8.414 | 1.03x |
| simple_interest_batch | f64 | 100000 | 5.394 | 6.571 | 7.343 | 0.89x |
| straight_line_batch | f64 | 100000 | 8.148 | 9.249 | 9.075 | 1.02x |
| multiply | f64 | 16x16 | 12.074 | 8.844 | 9.844 | 0.90x |
| multiply | f64 | 128x128 | 131.272 | 43.026 | 33.116 | 1.30x |
| simple_interest_batch | f32 | 1000 | 8.413 | 9.677 | 9.017 | 1.07x |
| straight_line_batch | f32 | 1000 | 10.218 | 11.497 | 10.764 | 1.07x |
| simple_interest_batch | f32 | 100000 | 7.913 | 9.886 | 9.889 | 1.00x |
| straight_line_batch | f32 | 100000 | 10.362 | 13.413 | 11.207 | 1.20x |
| multiply | f32 | 16x16 | 11.574 | 6.660 | 9.156 | 0.73x |
| multiply | f32 | 128x128 | 128.869 | 23.287 | 21.539 | 1.08x |

The SIMD kernel is slower than the scalar kernel for: simple_interest_batch f64 1000; simple_interest_batch f64 100000; multiply f64 16x16; simple_interest_batch f32 100000; multiply f32 16x16.

## Cause and result

Before the change, the SIMD batch was not faster than the scalar kernel for simple_interest_batch (f64 1000: 0.99x; f64 100000: 0.89x), multiply 16x16 (0.90x f64, 0.73x f32) and simple_interest_batch f32 100000 (1.00x); straight_line_batch won by only 1.02x to 1.20x. The table above is that "before" run. Cause (c): the AVX2 part of `mul3` and `sub_div` is two or three arithmetic operations per lane, while the batch spends its time in the per-lane check and the `Result` write of each lane. The vector work cannot repay that cost. After the change, `mul3` and `sub_div` (simple interest and straight-line depreciation) use the scalar kernel on every target, so those batch functions run the same code with and without `simd` and cannot be slower. Only `axpy`, the inner loop of `multiply`, keeps its AVX2 (and NEON) path: it wins at 128x128 (1.30x f64, 1.08x f32). The AVX2 `mul3` and `sub_div` kernels stay in the test build only, to keep the bit-equality test. The "after" table is not run again here: the machine is shared and two runs of identical code differ by more than the effect, so no new speed-up is claimed.

The numbers vary per machine. The gate does not compare them. Every result equals the scalar code bit for bit on every target.

## Plain scalar calls

Run `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`.
The harness measures `fv`, `pv` and `pmt`, the central time-value calls; usage frequency is not measured.
Each number is the median of seven runs of 100000 calls after 1000 warm-up calls.
Inputs and results pass through `black_box`; each call includes input validation and Result construction.
Default features, release optimization, no new dependency, no SIMD. Inputs are rate = 0.01,
nper = 120, third argument = -100, fourth argument = 1000, End timing.
Baseline source head: `9b2b71d491ac850dd638f97feaaf5a8d4171130b`. Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).

- `fv::<f64>`: 86.516 ns/call.
- `pv::<f64>`: 88.227 ns/call.
- `pmt::<f64>`: 117.043 ns/call.
- `fv::<f32>`: 111.838 ns/call.
- `pv::<f32>`: 115.711 ns/call.
- `pmt::<f32>`: 63.194 ns/call.

Timings describe this run and have no pass threshold. Compare future uncertainty calls with
the same harness and build settings. The test pins correctness separately.
