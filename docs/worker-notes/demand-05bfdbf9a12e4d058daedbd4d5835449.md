Implement MATLAB error forms and replay within the three assigned MATLAB files.
Read the plan and binding interfaces, then write error tests before implementation.
Replay generated Rust results through public wrappers and compare status, bits, and details.
Run focused Octave tests and the declared project gate; record counts and timing.
Confirmed scope blocker: generated wrappers expose one output and MEX discards C codes and numeric detail fields; wrote test_errors.m first and Octave reports fv: function called with too many outputs. Recorded prerequisite options in NEEDS_OWNER.json; no protected files changed.
The failing regression passes mh_style, mh_lint, and mh_metric --ci. Started the full declared gate; completion remains blocked on the protected generated-wrapper and MEX interfaces, so no helper workaround is appropriate.
