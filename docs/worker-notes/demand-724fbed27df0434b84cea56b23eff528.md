Plan: add Ada packages Tvm (Fv, Pv, Pmt) and Periods_Rate (Nper, Rate) in ada/src, modelled on Annuity.
Add Tvm_Checks test unit (fixture replay f64 and f32, plus port of the Rust unit and property tests), call it from test_runner.
Why: row 9 of the Ada port; fixtures in tests/fixtures/finite*.tsv hold fv, pv, pmt, nper and rate rows.
- Read sources, Annuity package and Finance_Checks; starting to write the packages.
