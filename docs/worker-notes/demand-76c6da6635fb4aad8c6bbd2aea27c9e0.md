Plan: port Depreciation, Interest, Linsys to pure Perl in the operation order of the Rust; test t/15-depreciation.t replays the fixture rows.
All 13 functions already have C exports (capi header), so no C edit is needed.
Rust division by zero is NoValue; Perl dies on it, so time_to_multiple checks the divisor.
