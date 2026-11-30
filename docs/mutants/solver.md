Before: 55 missed; killed by this row: 48; equivalent: 7.

Locations below refer to the unchanged production lines in `src/solver.rs`.
Tests use exact line/cubic roots, rational intersections, counted evaluations,
subnormal brackets, tolerance equality, and public `rate`/`irr` errors and roots.
The baseline reproduced 55 missed, 43 caught, four unviable, and one timeout.
Runs use cargo-mutants 27.1.0, offline, two workers (the repository CPU limit),
and a 15-second mutation timeout instead of waiting 120 seconds for a known loop.
The strengthened suite reports 91 caught, seven equivalent survivors, four
unviable mutants, and the separate timeout (103 total).

| Location | Mutation | Code fact establishing equivalence |
| --- | --- | --- |
| 29:30 | `>` to `>=` | Equal endpoint magnitudes give the same `abs()` bits whichever endpoint is selected. |
| 53:16 | `<` to `<=` | A zero `fx` returns at line 50 before this comparison is evaluated. |
| 91:29 | `>` to `>=` | The sign is always either 1 or -1, and never zero. |
| 94:26 | `*` to `+` | The first positive `u >= 14` is about 14.694, below both guards, while the extra negative endpoint under the original guard rounds to `r = -1` and breaks before any function evaluation. |
| 104:60 | `<` to `<=` | A zero `fr` is handled and breaks the scan at line 100. |
| 104:82 | `<` to `<=` | `f_prev` cannot be zero because zero at the origin returns and zero on the grid breaks before assignment. |
| 105:52 | `<` to `<=` | Equal rates produce a zero-width bracket and both orderings return identical rate bits without evaluating `f`. |

The line 118:15 timeout mutation (`*=` to `/=`) has no iteration limit in
`nearest_root`: `u` shrinks toward a subnormal fixed point instead of reaching
the limit, so a constant nonzero residual can loop forever; the new callback
evaluation budget detects this, but existing tests still hang and the mutation
run reports TIMEOUT. `refine` has a separate
4000-step limit, which does not bound the grid loop.

Boundary observation (not changed): `refine` given `[0,1]`, lower residual zero,
upper residual one, and `f(x)=x` can discard the zero lower endpoint at lines
53–55 and return one; this violates the opposite-sign precondition of `refine`,
and the public search handles exact grid zeros before calling it.
