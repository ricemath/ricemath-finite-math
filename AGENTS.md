# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points M1 to M12, input rules I1 to I7, rows).

## 1. Sources (provenance)

1. Read only the code sources in `PROVENANCE.md` (today: numpy-financial, BSD-3-Clause, the file
   `numpy_financial/_financial.py`, for the sign rule, the `when` rule and the equations; mpmath and numpy for
   the oracle). To add a source: check its licence, then add a row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, run or copy:** Numerical Recipes (any edition, book code or text), GSL and
   any other GPL or LGPL code, the source of Boost, and a paid standard (see the owner decision below).
   **Owner decision of 2026-12-25.** Use only public academic papers, government publications, and open source
   works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a
   draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and
   number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not
   the right to copy its text, tables or figures. Write "the formula is published in ...", never that a paper makes
   a work public domain.
3. Write the Rust code new from the formula in the spec. numpy-financial is a reference for the formula, the
   sign rule and the behaviour, not a text to translate line by line.
4. Dependencies of the library: `libm` only (owner decision 2026-11-28). No other dependency, no
   dev-dependency and no other ricemath crate without the owner's approval. Tests may call `libm`.
   Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the checked copy in `vendor/generated/num-core/`, written only by the factory import step, with `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
5. Code and comments name no build box, no person other than the copyright holder and the authors of cited
   sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py`. Never type a fixture value.
2. A row may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, stop and
   report it. Do not "fix" the fixture to make a test pass.
3. If a correct implementation with the stable forms of the spec cannot reach the tolerance of a row, do not
   change the fixture and do not loosen the check. Commit the rest, and write in the commit message the line
   `FIXTURE-TOLERANCE: <function> case <n> <type>: error <e> eps*scale, k = <k>` for each such row.
4. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator. `tools/check_fixtures.py`
   (standard library, in the gate) finds a hand edit.
5. A validation route must not call the code under test. Route O (mpmath, 80 digits), route S (a second
   mpmath calculation that does not use the closed form) and route X (numpy.linalg, matrices only) share no
   code with the crate. Route P (properties) is checked in the test files with the crate's own functions.
6. The fixture header names the generator, its version, the Python, mpmath and numpy versions, the date and
   the precision. The tolerances are defined in that header and in `tests/common/mod.rs`, not in a function
   test.
7. The generator needs mpmath and numpy. The gate does not run it and needs neither.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec files (`spec/<function>.yaml`). It adds nothing to
   `src/lib.rs`, `src/float.rs`, `src/input.rs`, `src/solver.rs`, `src/tvm.rs`, `tests/common/`, `tools/`,
   `README.md`, `PLAN.md` or `Cargo.toml`.
2. The stub module doc gives the signatures to write. Keep them exactly.
3. When a function exists, set `status: implemented` in its spec. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no new
   `allow` of a lint, no `todo!()`, no `unimplemented!()`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary or the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `forbid(unsafe_code)` in the default build; only the opt-in feature `simd` compiles `src/simd/`, each unsafe block with `// SAFETY:`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in the
   repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the row
   that makes it.
7. Start with the failing test. A new test must fail without the code of its row.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, DOI or locator that you did not read. A missing locator is
   written `missing`. A textbook that was not read is cited `read: none`.

## 5. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All transcendental math goes
   through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. This is a floating-point library: no decimal money type, no rounding to a currency unit.
3a. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
   `docs/methods/<module>.md` (form in `docs/bibliography/README.md`). Run `python3 -I tools/bibliography.py
   --write`, then `--check`; a function that is not complete goes in `docs/missing-citations.txt` with a reason.
4. Every public function has a spec in `spec/` with the routes O, S and P (X for the matrix functions), all
   tested through `tests/common/mod.rs`.
5. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library).
6. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's tests.
7. Do not publish, push, or create remote repositories. The owner does the first publish.
8. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
9. The Perl dist `perl/` (Math::RiceMath::FiniteMath) is a pure-Perl port with no runtime dependency outside the Perl core (tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

10. The MATLAB/Octave functions (`ricemath.finitemath`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

11. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `FINITEMATH`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

12. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

13. The Java package `java/` (`com.ricemath.finitemath`) calls the C library through the Foreign Function and Memory API (Java 22 or newer, no JNI, no third-party package); Java rows edit only `java/` (the document row also `java/README.md`), add at most 30 new files, write tests as plain Java programs with a `main` under `java/src/test/java/`, and keep the Java steps of `tools/gate.sh` green (`javac -Xlint:all -Werror`, the tests, `javadoc -Xdoclint:all` with no warning).

## 6. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, input rules, rows, later work |
| `src/float.rs`, `src/input.rs`, `src/solver.rs` | The shared API and the private root solver (seed; rows do not edit) |
| `src/tvm.rs` | `fv`, `pv`, `pmt` (seed; the model for every row) |
| `src/<module>.rs` | One module per row; the stub doc names its row and signatures |
| `tests/common/mod.rs` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The fixture generator |
| `spec/` | One spec per public function |
| `docs/` | Generated reports and the release checklist (made by rows) |

## C library error details

Every fallible C function takes `rm_finite_error_detail *detail` last; null is allowed.
Only `rm_finite_error_kind`, `rm_finite_error_kind_name`, `rm_finite_status_name` and `rm_finite_version` omit it.
Use `Fault`, `fault_of` for core errors and `finish` to return. Keep the write order: null checks, conversions, core call, outputs, `detail`, return.
The code identifies the C argument; `field` is the core error name, the argument name for null, or `when` for bad timing.
Keep no stored state; use one disjoint detail struct per call in progress.

13. The Ada crate `ada/` (`ricemath_finite_math`, Ada 2022): Ada rows edit only `ada/` (the document row also `docs/` and `README.md`), never `tools/gate.sh`, keep the Ada steps of the gate green, keep each subprogram at most 80 lines, and write a lint exception only as `pragma Warnings (Off, "<text>", Reason => "<reason>")` or `pragma Annotate (Gnatcheck, Exempt_On, "<rule>", "<reason>")`. Units with float arithmetic use `SPARK_Mode => Off` with a one-line reason. Build output goes to `target/ada`, never under `ada/`.

The Kotlin, PHP, Swift and Visual Basic folders (`kotlin/`, `php/`, `swift/`, `vb/`): each has its package, its tests, its page and its own `gate.sh` (`tools/gate.sh` runs it when it exists). A task of one language changes only its folder and its generator in `tools/`.

## One file for each writer

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

`cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran. A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); no `include_str!` and no read_to_string of a joined file. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal. A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
