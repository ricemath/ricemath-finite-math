# Linear programming in exact fractions (Rust)

Row: FINITEMATH-LINEAR-PROGRAMMING-EXACT-RS. Later tasks for the other languages read this page.
The functions are in the Rust crate only (module `ricemath_finite_math::simplex`); `capi/` and the
language folders are not changed. The crate had no exact number type, so the module has `Frac`
(two `i128` integers, lowest terms, every operation checked; an overflow is `Error::NoValue`).
The drafts in `docs/sverif/proposed/` name no linear programming function; no draft was moved.

## New signatures

```rust
pub const MAX_DIM: usize = 64;
pub struct Frac { /* num, den: i128 */ }   // new, from_int, from_f64, to_f64, num, den, ZERO, ONE
pub enum Sense { Maximize, Minimize }
pub enum Relation { Le, Ge, Eq }
pub enum LpStatus { Optimal, Infeasible, Unbounded }
pub struct LpResult { status, n, m, x: [Frac; 64], objective: Frac, slack: [Frac; 64], dual: [Frac; 64],
    reduced_cost: [Frac; 64], basis: [usize; 64], pivots: usize, alternative_optima: bool }
pub struct Tableau<'a> { /* rows(), cols(), phase(), get(i, j), basis(i) */ }
pub fn lp_work_len(m: usize, n: usize) -> usize
pub fn lp_solve(sense: Sense, c: &[Frac], a: &[Frac], relations: &[Relation], b: &[Frac],
    work: &mut [Frac]) -> Result<LpResult, Error>
pub fn lp_solve_steps<F: FnMut(&Tableau<'_>, Option<usize>, Option<usize>)>(sense, c, a, relations, b,
    work, on_tableau: F) -> Result<LpResult, Error>
#[cfg(feature = "std")]
pub fn lp_solve_f64(sense, c: &[f64], a: &[f64], relations, b: &[f64]) -> Result<LpResultF64, Error>
```

`a` is row-major, `m * n`. `n` is `c.len()` and `m` is `b.len()`, both 1 to 64. `work` has at least
`lp_work_len(m, n)` entries. Slack of row `i` is `b_i - a_i'x`. Dual values and reduced costs: see `spec/simplex.md`.
`lp_solve_f64` allocates its work memory, so it needs the `std` feature; the other functions do not allocate.
The `Tableau` cost row is the cost row of the minimization form; the right-hand cell is minus its objective.

## Measured accuracy

The results are exact. 158 generated cases (`tests/data/simplex_cases.tsv`, from `tools/oracle/gen_simplex.py`
by brute force over all bases in Python `fractions`) agree exactly in the objective; the solution fits every row
exactly; strong duality `sum b_i y_i = objective` and both complementary slackness products are exactly 0.
Each case ends in under 10 000 pivots (the test fails on a loop). Inputs with few binary digits (whole
numbers, halves, quarters) are safe for `lp_solve_f64`; general floats such as 0.1 have a denominator of
`2^55` and can overflow `i128` (an error, never a wrong result).

## Left out, with the reason

- Uncertainty forms (`_u`, `_propagate`, `_f32`): the optimum is a vertex (piecewise linear in the data), and the
  `Float` trait has no exact type; a possible next step is the sensitivity of the optimum to `b` through the dual
  values (the first-order change is `y_i * delta b_i` while the basis stays optimal).
- Ranging of coefficients, integer programming, a sparse tableau, and rows above 64: not asked.
- `capi/` and the language folders: the next tasks do that.

## Languages that have the functions now

- C (`capi/`): `rm_finite_lp_solve` (double), `rm_finite_lp_solve_exact` and `rm_finite_lp_solve_steps` (int64 fractions, callback). There is no `float` export: Rust has `f64` only.
- C#, Java, Python (ctypes), Fortran (`lp_solve`, `lp_solve_exact`) and R (`lp_solve`, `lp_solve_exact`): added over the C library. Steps with a callback: C#, Java, Python.
- Go (`LpSolve`, `LpSolveSteps`, `LpSolveFloat64`) and Ada (`Simplex.Solve`): native ports with exact fractions (127-bit limit as in Rust). WebAssembly and JavaScript (`lpSolve`) and the Excel add-in (`LP_SOLVE`): float in, exact solve, float out; no step form and no exact-fraction form there, because the wasm ABI is `f64` only.
- Not yet: Perl (pure Perl, no C library), MATLAB and Octave, COBOL, Excel XLL, Fortran and R step forms, Python pyo3. A later run adds them.
