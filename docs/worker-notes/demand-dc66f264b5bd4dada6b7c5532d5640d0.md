Plan: add sum_of_years_digits_u and _propagate in src/depreciation_u.rs (pattern from existing _u forms), tests in tests/uncertain.rs, reference script tools/oracle/uncertain_reference.py. Commit per function.
- 13:10 added Kind::Sum, sum_of_years_digits_u/_propagate in depreciation_u.rs and re-exports; next: build + tests
- 13:10 tests/uncertain.rs passes on 3 mpmath rows; committing; then gate
