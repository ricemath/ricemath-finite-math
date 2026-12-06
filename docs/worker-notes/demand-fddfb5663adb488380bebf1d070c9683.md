Plan: kill 23 mutants by hand-analysis (tests only), tests in tests/mutants_5_src_mod_solver.rs; list equivalents in docs/mutants/5-src-mod-solver.md.
- read all six source files; 15 mutants are equivalent, 8 killable (batch Display, batch salvage==cost, simd enabled/kernel_name), plus the 2 timeouts.
- wrote 5 tests + doc; focused tests, clippy (default and simd) green. Next: tools/gate.sh.
