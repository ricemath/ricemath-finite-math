# Spec of the exact simplex functions (`src/simplex.rs`)

Row: FINITEMATH-LINEAR-PROGRAMMING-EXACT-RS. Functions: `lp_solve`, `lp_solve_steps`, `lp_solve_f64`.

## Citations

- Source: the text that asked for this function. Locator: missing. `read: via`, via: the text that asked for this function.
  The method (two-phase simplex, Bland's rule, dual values read from the final tableau) was written
  for the task text from general knowledge, not from a read source. No source code of another library
  was read. Textbooks on finite mathematics: `read: none`.
- Every formula below is marked "derived" or "not read": no equation of a book was read.

## Equations (derived, not read)

Standard form: make `b_i >= 0` (multiply the row by -1 and turn the relation). `<=`: slack `+s`; `>=`: surplus
`-s` and artificial `+t`; `=`: artificial `+t`. Maximization is minimization of `-c'x`.
Phase 1 minimizes the sum of the artificial variables; a minimum above 0 is `Infeasible`. An artificial
variable in the basis is pivoted out on any non-zero entry of a real column; a row with none is redundant
and stays (it never changes again). Phase 2 uses the true cost. Bland: entering = smallest index with a
negative reduced cost; leaving = smallest ratio `b_i / a_ij` over `a_ij > 0`, ties by the smallest basic index.
No `a_ij > 0` in the entering column: `Unbounded`.

Dual values (derived): in the minimization form `y = c_B B^-1`, read as `y_i = -d_k` where `k` is the column
that was the unit column of row `i` at the start (slack for `<=`, artificial otherwise) and `d` the final cost
row. The sign is turned once when the row was multiplied by -1, and once for maximization. Then the optimal
value equals `sum b_i y_i`; `y_i >= 0` for `<=` rows when maximizing and for `>=` rows when minimizing.
Reduced cost `r_j = c_j - sum_i y_i a_ij` in the sense of the problem as given.

## Signatures and range

- `pub fn lp_solve(sense: Sense, c: &[Fraction], a: &[Fraction], relations: &[Relation], b: &[Fraction], work: &mut [Fraction]) -> Result<LpResult, Error>`
- `pub fn lp_solve_steps<F: FnMut(&Tableau<'_>, Option<usize>, Option<usize>)>(sense, c, a, relations, b, work, on_step: F) -> Result<LpResult, Error>`: the same solve, with a callback at each pivot and at the end.
- `pub fn lp_solve_f64(sense: Sense, c: &[f64], a: &[f64], relations: &[Relation], b: &[f64]) -> Result<LpResultF64, Error>` (feature `std`): each float becomes its exact fraction, then the exact solve.
- Range: all inputs finite; `a` has `m * n` entries in row order; `work` has at least `lp_work_len(m, n)` entries; the data must keep every numerator and denominator inside `i128` (else `Error::NoValue`).

## Validation

- Route O: `tools/oracle/gen_simplex.py` (Python `fractions`): brute force over all bases, writes
  `tests/data/simplex_cases.tsv` (158 cases: whole numbers and fractions, degenerate vertices, redundant rows,
  equality rows, alternative optima, infeasible and unbounded by design). Test: `tests/simplex.rs`. The report entries `lp_solve`, `lp_solve_steps` and `lp_solve_f64` in `docs/validation-report.json` replay these cases (`lp_solve_f64`: the cases with whole-number data).
- Route P: strong duality, complementary slackness, row feasibility, all exact (`tests/simplex.rs`).
- Hand cases: optimum 36 at (2, 6) with duals (0, 3/2, 1); `x <= 1, x >= 2` infeasible; `max x, x - y <= 1` unbounded.

## Not done

No uncertainty form (see `docs/expansion/linear-programming-exact-rs.md`).
