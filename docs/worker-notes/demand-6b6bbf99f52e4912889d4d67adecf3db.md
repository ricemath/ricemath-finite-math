D58: gate SIMD behind an opt-in feature; keep default scalar arithmetic and forbid unsafe code.
Add regression tests first, then update dispatch, lint policy, gate and documentation.
Verify both feature modes, deliberate unsafe rejection, and the complete project gate.
No git writes; launcher records the final files and verification notes.
Regression failed as intended: default kernel was AVX2 instead of scalar. Added feature gates, scalar fallback and gate/documentation changes; updating lint policy next.
UNSAFE-PROBE: temporarily inserted unsafe {} in scalar batch_kernel; default cargo build rejected it at forbid(unsafe_code). Restored source immediately; include this result in the launcher commit message.
Feature comparison exposed a test setup error: zero-size matrices are invalid. Kept empty-batch coverage, skipped only the invalid matrix setup; unsafe probe passed as expected.
