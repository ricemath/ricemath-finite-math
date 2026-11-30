# Provenance

Code sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| numpy-financial (NumPy Developers), `numpy_financial/_financial.py` | main branch, downloaded 2026-11-30, sha256 `e385f7ccbd78cbba2f69755a5c20412333393a5c930c48b01e59c4e0d8596e4f` (its `LICENSE.txt`: sha256 `a2755eb34bddfc97dc39cbeebe352744d989c1e0f7fab7baacb9fc9a9ee3e1b4`) | BSD-3-Clause (notice in `NOTICE`) | source, docstrings | the sign rule of cash flows and the `when` rule (end or begin of the period); the equations of fv, pv, pmt, nper, rate, ipmt, ppmt, npv, irr, mirr; the docstring examples as fixture inputs. The file was read as text only: it was not imported and not run. numpy_financial is not installed on the generator host, so there is no route X for these functions |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | route O and route S, imported by `tools/oracle/gen_fixtures.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | float64 and float32 evaluation of the stable forms (factor k), numpy.linalg as route X of the matrix functions |
| OpenFormula (Wheeler, Rathke, Weir 2009); Gitman, Principles of Managerial Finance (2003) | as published | not code | text | cited by numpy-financial; not read (`read: via`) |
| Textbook formulas of interest, annuities, depreciation, matrices; Kemeny and Snell, Finite Markov Chains (1960) | as published | not code | text | the formulas; not read for the seed (`read: none`) |

The Rust code is written new from the formula of each spec. numpy-financial is a reference for the sign rule,
the `when` rule and the behaviour, not a text to translate line by line.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code, the source of Boost. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of Boost while writing this repository.
