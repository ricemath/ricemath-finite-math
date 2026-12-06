# Expansion plan after release 0.1 (SVERIF 3)

Scope: convenience, sibling and adjacent functions for `ricemath-finite-math`, shelf row DISC-10.
Docs only. This row writes no code and no fixture.

SKIPPED: download of upstream sources. No network was used. The text below uses PLAN.md, spec/ and the `pub use`
lines of src/lib.rs. No upstream locator was read, so every source below is `read: none` until a later row reads it.

Oracle routes as in spec/: O = mpmath at 80 digits, S = second mpmath calculation, X = numpy.linalg, P = properties.
Size: rows of size m. "+bind" = the done-bar work for the C, wasm, Go, ctypes and pyo3 surfaces (1 row per candidate
group, not per function, when the shapes match). Licence column: "own" means a formula in a textbook, written new.

## Candidates

| # | Kind | Name and signature sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `payment_for_balance(balance, rate, nper_left, when) -> T` | Re-quote a loan from the balance left (frequent use) | Textbook formula; own | O, S | 1 + bind | none |
| 2 | Convenience | `effective_from_continuous(rate) -> T` | Users hold the continuous rate (frequent use) | Textbook; own | O | 1 | none |
| 3 | Convenience | `npv_dated(rate, flows: &[T], times: &[T]) -> T` | Cash flows at uneven times (upstream-like XNPV topic; spreadsheets) | OpenFormula (PROVENANCE.md); own code | O | 1 + bind | I-rule for 2 slices |
| 4 | Convenience | `irr_dated(flows, times) -> T` | Same inputs as 3, the root of 3 | OpenFormula; own | O, S | 2 + bind | solver grid in `u = ln(1+r)` reused |
| 5 | Convenience | `schedule_extra(pv, rate, nper, pmt_extra, when, out)` | Loan with a fixed extra payment (frequent use) | Textbook; own | S (period loop), P | 2 + bind | `Schedule` shape decision |
| 6 | Convenience | batch forms `pv_slice`, `fv_slice` writing into `out` | Many inputs per call (tests/batch_kernels.rs shows a batch path exists) | none (design) | O | 1 | check against existing batch kernels |
| 7 | Sibling | `growing_annuity_fv(rate, growth, nper, pmt)` | PLAN.md: "the future value is `pv * (1 + rate)^nper`", so left out; still true, but a named function saves users the step | PLAN.md | O | 1 + bind | owner decision on value of a one-line wrapper |
| 8 | Sibling | `rate` with a guess input, `rate_from(guess,...)` | PLAN.md M6 searches a grid; upstream takes a guess; still holds as a non-need | numpy-financial (BSD-3-Clause), read: none | O | 1 | owner decision |
| 9 | Sibling | linear programming, exact rational simplex | PLAN.md: deferred D9, "no GPL oracles"; the reason still holds | Textbook; own | X (a second solver is not allowed to be GPL) | 6+ | rational type, oracle without GPL, research |
| 10 | Adjacent | `bond_price`, `bond_yield`, `macaulay_duration` | PLAN.md: later; textbook topic of finance | Gitman (PROVENANCE.md), read: none | O, S | 3 + bind | Owner: this crate or a finance crate; root solver |
| 11 | Adjacent | day-count rules (30/360, act/365) and calendars | PLAN.md: later; needed by 3, 4 and 10 | Standards text; check terms | P | 3 | research, owner check of any rule data terms |
| 12 | Adjacent | decimal money type | PLAN.md: later; exact cents for business users | none | P | 4 | owner decision; may touch `Float` (M1) |
| 13 | Adjacent | counting and probability (`binomial`, `permutations`) | PLAN.md: they belong to crate `combinatorics` (discrete shelf) and statistics shelf | PLAN.md | O | not here | other crate owns it |
| 14 | Adjacent | small linear algebra (`lu`, `transpose`, `trace`) | PLAN.md: the shelf module `linalg-small` owns larger work; `transpose` and `trace` are one-liners that Markov users need | Textbook; own | X | 1 | owner decision on overlap with `linalg-small` |

Notes on rows 1 and 2: the names in the sketch column that already exist in the crate (`total_paid`, `nominal_rate`)
are named only to show what is new; the new names are `payment_for_balance` and `effective_from_continuous`.

## Draft specs (status: proposed)

docs/sverif/proposed/payment_for_balance.yaml, effective_from_continuous.yaml, npv_dated.yaml, irr_dated.yaml,
growing_annuity_fv.yaml. Each has `citations` with `read: none`; the formula lines are for the later row to confirm.

## Ranked list (best ratio of use to size first)

1. `npv_dated` (3): no new tool; one slice-pair rule. Decide: day basis of `times` (year fractions only, yes or no).
2. `payment_for_balance` (1): decide: is it a name for `pmt` with `pv = balance`, or does it add value (then reject it).
3. `effective_from_continuous` (2): decide: the name and whether `continuous_amount` already covers the need.
4. `irr_dated` (4): decide: root choice rule (nearest to 0 as M6) and the error on no sign change.
5. `growing_annuity_fv` (7): decide: whether the owner wants a one-line wrapper at all (PLAN.md left it out on purpose).
6. `schedule_extra` (5): no draft; decide the `Schedule` shape first.
7. `bond_price` family (10): no draft; decide the owning crate and day-count (11) first.
8. Others (6, 8, 9, 11, 12, 13, 14): no draft; each needs the owner decision named in its row.
