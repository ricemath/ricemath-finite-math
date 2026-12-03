Plan: port Depreciation, Interest, Linsys to pure Perl in the operation order of the Rust; test t/15-depreciation.t replays the fixture rows.
All 13 functions already have C exports (capi header), so no C edit is needed.
Rust division by zero is NoValue; Perl dies on it, so time_to_multiple checks the divisor.
- 2026-12-03T11:21:53Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-76c6da6635fb4aad8c6bbd2aea27c9e0.md, perl/MANIFEST, perl/lib/Math/RiceMath/FiniteMath.pm, perl/lib/Math/RiceMath/FiniteMath/Depreciation.pm, perl/lib/Math/RiceMath/FiniteMath/Interest.pm, perl/lib/Math/RiceMath/FiniteMath/Linsys.pm, perl/t/15-depreciation.t.
