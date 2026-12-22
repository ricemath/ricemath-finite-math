# Provenance

Code sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| numpy-financial (NumPy Developers), `numpy_financial/_financial.py` | main branch, commit `fe376f68a027b4c4660a8ce99606a5fd996081d9` (https://github.com/numpy/numpy-financial, last change of the file 2026-10-01), downloaded 2026-11-30 and again 2026-12-08, sha256 `e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f` (its `LICENSE.txt`: sha256 `a2755eb34bddfc97dc39cbeebe352744d989c1e0f7fab7baacb9fc9a9ee3e1b4`) | BSD-3-Clause (notice in `NOTICE`) | source, docstrings | the sign rule of cash flows and the `when` rule (end or begin of the period); the equations of fv, pv, pmt, nper, rate, ipmt, ppmt, npv, irr, mirr; the docstring examples as fixture inputs. The file was read as text only: it was not imported and not run. numpy_financial is not installed on the generator host, so there is no route X for these functions |
| numpy-financial copy for route X | commit `fe376f68a027b4c4660a8ce99606a5fd996081d9`, version 1.2.0.dev0; `docs/sources/numpy-financial/_financial.py` sha256 `e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f`, `docs/sources/numpy-financial/LICENSE.txt` sha256 `a2755eb34bddfc97dc39cbeebe352744d989c1e0f7fab7baacb9fc9a9ee3e1b4` | BSD-3-Clause | source, run as route X only | owner decision 2026-12-07 (row FINITEMATH-SVERIF-FIX-R3-4-UPSTREAM-PARITY): the session fetched the pinned file and built the package at that commit in an isolated venv (`pip install git+https://github.com/numpy/numpy-financial@fe376f68a027b4c4660a8ce99606a5fd996081d9`, numpy 2.5.5, mpmath 1.4.1), then ran `python -I tools/sverif/fresh_points.py --upstream-src docs/sources/numpy-financial/_financial.py` on 2026-12-08. The x column of `tests/sverif/generated/fresh_points.tsv` holds its values for fv, pv, pmt, nper, rate, ipmt, ppmt, npv, irr and mirr. `--check` passed (508 rows, X within the recorded tolerances). Factory runs read the copy and the values; they do not fetch it |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | route O and route S, imported by `tools/oracle/gen_fixtures.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | float64 and float32 evaluation of the stable forms (factor k), numpy.linalg as route X of the matrix functions |
| OpenFormula (Wheeler, Rathke, Weir 2009); Gitman, Principles of Managerial Finance (2003) | as published | not code | text | cited by numpy-financial; not read (`read: via`) |
| Textbook formulas of interest, annuities, depreciation, matrices; Kemeny and Snell, Finite Markov Chains (1960) | as published | not code | text | the formulas; not read for the seed (`read: none`) |

## Citations

Each source that the README names, what it is used for, and what the authors read.

| Source | Used for | Read |
|---|---|---|
| numpy-financial (NumPy Developers), `numpy_financial/_financial.py`, BSD-3-Clause | `fv`, `pv`, `pmt`, `nper`, `rate`, `ipmt`, `ppmt`, `npv`, `irr`, `mirr` | direct |
| Wheeler, Rathke and Weir (Eds.) (2009), OpenDocument v1.2 Part 2: OpenFormula, Pre-Draft 12, OASIS | `fv`, `pv`, `pmt`, `nper`, `rate`, `ipmt`, `ppmt`, `mirr` | via numpy-financial; not read |
| L. J. Gitman, Principles of Managerial Finance, Brief, 3rd ed., Addison-Wesley, 2003 | `npv`, `irr` | via numpy-financial; not read |
| Kemeny and Snell, Finite Markov Chains, Van Nostrand, 1960 | Markov chain functions | none (not read) |
| Standard textbook formulas of finite mathematics | interest, annuity, amortization, depreciation and matrix functions | none (no textbook read) |

The Rust code is written new from the formula of each spec. numpy-financial is a reference for the sign rule,
the `when` rule and the behaviour, not a text to translate line by line.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code, the source of Boost. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of Boost while writing this repository.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
