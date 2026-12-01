# tools/oracle

The Python tool that makes the fixtures. It needs mpmath and numpy (system Python is enough; no virtual
environment). The gate does not run it; it checks its output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `gen_fixtures.py` | Writes `tests/fixtures/finite.tsv`, `finite_f32.tsv` and `MANIFEST`. Route O: the closed form of each function in mpmath at 80 digits. Route S: a second mpmath calculation that does not use the closed form; the generator fails when O and S differ. Route X: numpy.linalg for the matrix functions. The tolerance factor k and the scale by the rules in the file header. It also checks that the naive form `((1 + r)^n - 1) / r` fails rows of fv, pv and pmt, that the numpy stable form passes the route P inverse checks, and that the float singularity rule I7 agrees with mpmath. |

Run from the repository root (about 1 minute):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `gen_fixtures.py` changes its sha256 in `MANIFEST`, so the gate fails until the generator is run
again. Function rows do not run it and do not edit this directory.

Use `--density K` (a positive integer, default `1`) to refine coordinate grids and sampled rows between existing points while retaining the original inputs and oracle checks; dense file headers state the density and keep the same tolerance rules.
For `K > 1`, supply `--out DIR` (for example, `--density 10 --out /tmp/finite-dense`), which creates a separate output folder outside `tests/fixtures/`.
