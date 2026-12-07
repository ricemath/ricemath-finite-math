# Release 0.1 owner checklist

Release 0.1.0 is prepared but has not been published. The owner performs the first publish.

1. Remove `publish = false` from `Cargo.toml`.
2. Run `tools/gate.sh` and confirm its last line is `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and review the package contents.
4. Run `cargo publish --dry-run` and review the result.
5. Run `cargo publish`.
6. Tag the published revision `v0.1.0`.

## Package file list

Captured with `cargo package --offline --locked --list --allow-dirty` while `publish = false`
is still set. Recheck after removing the guard and before publishing.

Both `tests/fixtures/` and `tools/` are included in this package.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-f667ee34d3934540a11bd4f0cae654ce.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/absorption_probabilities.yaml`
- `spec/add.yaml`
- `spec/annuity_fv.yaml`
- `spec/annuity_pv.yaml`
- `spec/balance_after.yaml`
- `spec/compound_amount.yaml`
- `spec/continuous_amount.yaml`
- `spec/declining_balance.yaml`
- `spec/determinant.yaml`
- `spec/distribution_after.yaml`
- `spec/double_declining_balance.yaml`
- `spec/effective_rate.yaml`
- `spec/expected_steps.yaml`
- `spec/fundamental_matrix.yaml`
- `spec/fv.yaml`
- `spec/growing_annuity_pv.yaml`
- `spec/growing_perpetuity.yaml`
- `spec/inverse.yaml`
- `spec/ipmt.yaml`
- `spec/irr.yaml`
- `spec/is_row_stochastic.yaml`
- `spec/mirr.yaml`
- `spec/multiply.yaml`
- `spec/nominal_rate.yaml`
- `spec/nper.yaml`
- `spec/npv.yaml`
- `spec/perpetuity.yaml`
- `spec/pmt.yaml`
- `spec/power.yaml`
- `spec/ppmt.yaml`
- `spec/pv.yaml`
- `spec/rate.yaml`
- `spec/schedule.yaml`
- `spec/simple_interest.yaml`
- `spec/sinking_fund_payment.yaml`
- `spec/solve.yaml`
- `spec/stationary_distribution.yaml`
- `spec/straight_line.yaml`
- `spec/sum_of_years_digits.yaml`
- `spec/time_to_multiple.yaml`
- `spec/total_interest.yaml`
- `spec/total_paid.yaml`
- `src/absorbing.rs`
- `src/amortization.rs`
- `src/annuity.rs`
- `src/cash_flows.rs`
- `src/depreciation.rs`
- `src/float.rs`
- `src/input.rs`
- `src/interest.rs`
- `src/lib.rs`
- `src/linsys.rs`
- `src/markov.rs`
- `src/matrix.rs`
- `src/payment_parts.rs`
- `src/periods_rate.rs`
- `src/solver.rs`
- `src/tvm.rs`
- `tests/absorbing.rs`
- `tests/amortization.rs`
- `tests/annuity.rs`
- `tests/cash_flows.rs`
- `tests/common/mod.rs`
- `tests/depreciation.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/finite.tsv`
- `tests/fixtures/finite_f32.tsv`
- `tests/fixtures.rs`
- `tests/interest.rs`
- `tests/linsys.rs`
- `tests/markov.rs`
- `tests/matrix.rs`
- `tests/payment_parts.rs`
- `tests/periods_rate.rs`
- `tests/replay_guard.rs`
- `tests/tvm.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/gen_fixtures.py`

## crates.io package

Output line of the gate step `crates.io package: file list and size`:

    crates.io package: 70 files, archive 578146 bytes

Extra paths in the `include` list of `Cargo.toml` (outside `src/`, `tests/`, `examples/` and the release
files), each read by a test:

- `docs/sverif/report.md`: read by `include_str!` in `tests/sverif.rs`.
- `tools/sverif/fresh_points.py`: read by `include_str!` in `tests/sverif.rs`.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-finite-math`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-finite-math-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: add the environment `crates-io` with required reviewers.
3. Push a tag `v<version>` that is the version of `Cargo.toml`. The workflow `release.yml` publishes
   nothing for a version that is on crates.io.

Proof (run once, not a gate step). Last line of `cargo package --allow-dirty --offline`:

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.44s

Last line of `cargo test --offline` in a copy of `package/ricemath-finite-math-0.1.0/` of the cargo target
folder, in a temporary folder outside the repository (the folder was removed after the run):

    error: 4 targets failed:

Open point for the owner: the 4 targets `benchmarks_doc`, `doc_examples`, `fn_docs` and
`validation_pages` read repository files that are not in the package (`docs/`, `spec/`, `PLAN.md`,
`benches/batch.rs`, `tools/lint/check_fn_docs.py`, the binding folders, and `git ls-files`). Two tests
(`plan_describes_bindings_as_present` and `tracked_text_has_no_absolute_machine_paths`) cannot pass in a
package copy with any `include` list. Every other test target passes in the copy.
