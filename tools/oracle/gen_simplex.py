"""Cases of the exact simplex tests: python3 -I tools/oracle/gen_simplex.py.

Writes tests/data/simplex_cases.tsv. Standard library only (fractions); shares no code with the
crate. Optimal cases are solved by brute force: for every choice of m basic columns of the
standard-form matrix, solve the square system exactly, keep the solutions with all variables >= 0,
take the best objective. Unbounded cases are built with a known ray; infeasible cases have rows that
contradict.

Columns (tab separated): status, sense, n, m, c, a (row major), relations, b, objective.
Lists are separated by spaces; a number is `p` or `p/q`.
"""

import itertools
import pathlib
import random
from fractions import Fraction as Q  # noqa: N817

OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "simplex_cases.tsv"
Matrix = list[list[Q]]
Case = tuple[str, str, list[Q], Matrix, list[str], list[Q], Q | None]


class _SeededRandom(random.Random):
    """A seeded generator for reproducible test inputs, not for security."""


def fmt(q: Q) -> str:
    """Write a fraction as `p` or `p/q`."""
    return str(q.numerator) if q.denominator == 1 else f"{q.numerator}/{q.denominator}"


def solve_square(mat: Matrix, rhs: list[Q]) -> list[Q] | None:
    """Solve a square system exactly, or None when it is singular."""
    k = len(mat)
    aug = [[*row, rhs[i]] for i, row in enumerate(mat)]
    for col in range(k):
        piv = next((r for r in range(col, k) if aug[r][col] != 0), None)
        if piv is None:
            return None
        aug[col], aug[piv] = aug[piv], aug[col]
        p = aug[col][col]
        aug[col] = [v / p for v in aug[col]]
        for r in range(k):
            if r != col and aug[r][col] != 0:
                f = aug[r][col]
                aug[r] = [x - f * y for x, y in zip(aug[r], aug[col], strict=True)]
    return [aug[i][k] for i in range(k)]


def reduce_row(r: list[Q], basis: list[tuple[list[Q], int]]) -> list[Q]:
    """Remove the pivot columns of earlier rows from a row."""
    out = r[:]
    for br, pc in basis:
        if out[pc] != 0:
            f = out[pc]
            out = [x - f * y for x, y in zip(out, br, strict=True)]
    return out


def independent_rows(a: Matrix, rel: list[str], b: list[Q]) -> list[int] | None:
    """List the rows that are independent in standard form; None when a dropped row contradicts."""
    m, n = len(a), len(a[0])
    ns = sum(1 for r in rel if r != "=")
    full: Matrix = []
    si = n
    for i in range(m):
        r = [*a[i], *([Q(0)] * ns)]
        if rel[i] != "=":
            r[si] = Q(1 if rel[i] == "<=" else -1)
            si += 1
        full.append([*r, b[i]])
    basis: list[tuple[list[Q], int]] = []
    keep: list[int] = []
    for i, row in enumerate(full):
        r = reduce_row(row, basis)
        pc = next((j for j in range(n + ns) if r[j] != 0), None)
        if pc is None:
            if r[-1] != 0:
                return None
            continue
        basis.append(([x / r[pc] for x in r], pc))
        keep.append(i)
    return keep


def brute(sense: str, c: list[Q], a: Matrix, rel: list[str], b: list[Q]) -> Q | None:
    """Give the best objective over basic feasible solutions, or None when there is none."""
    keep = independent_rows(a, rel, b)
    if keep is None:
        return None
    a, rel, b = [a[i] for i in keep], [rel[i] for i in keep], [b[i] for i in keep]
    m, n = len(a), len(c)
    cols = [[a[i][j] for i in range(m)] for j in range(n)]
    cost = list(c)
    for i, r in enumerate(rel):
        if r != "=":
            cols.append([Q(1 if r == "<=" else -1) if k == i else Q(0) for k in range(m)])
            cost.append(Q(0))
    best: Q | None = None
    for pick in itertools.combinations(range(len(cols)), m):
        sol = solve_square([[cols[j][i] for j in pick] for i in range(m)], list(b))
        if sol is None or any(v < 0 for v in sol):
            continue
        val = sum((cost[j] * v for j, v in zip(pick, sol, strict=True)), Q(0))
        if best is None or (val > best if sense == "max" else val < best):
            best = val
    return best


def num(rng: random.Random, *, frac_ok: bool) -> Q:
    """Draw a small whole number or fraction."""
    if frac_ok and rng.random() < 0.35:
        return Q(rng.randint(-6, 6), rng.choice([2, 3, 4]))
    return Q(rng.randint(-4, 5))


def row(case: Case) -> str:
    """Write one case as a line."""
    status, sense, c, a, rel, b, obj = case
    cells = [
        status,
        sense,
        str(len(c)),
        str(len(a)),
        " ".join(map(fmt, c)),
        " ".join(fmt(v) for r in a for v in r),
        " ".join(rel),
        " ".join(map(fmt, b)),
        "-" if obj is None else fmt(obj),
    ]
    return "\t".join(cells)


def point_rows(
    rng: random.Random, n: int, m: int, *, frac_ok: bool, bounded: bool
) -> tuple[Matrix, list[str], list[Q]]:
    """Make rows that a chosen point satisfies, many of them tight."""
    p = [Q(rng.randint(0, 8), 2) if frac_ok else Q(rng.randint(0, 4)) for _ in range(n)]
    a: Matrix = []
    rel: list[str] = []
    b: list[Q] = []
    for _ in range(m):
        r = [num(rng, frac_ok=frac_ok) for _ in range(n)]
        kind = rng.choice(["<=", "<=", ">=", "="])
        ax = sum((x * y for x, y in zip(r, p, strict=True)), Q(0))
        off = Q(0) if rng.random() < 0.5 else Q(rng.randint(0, 3))
        a.append(r)
        rel.append(kind)
        b.append(ax + off if kind == "<=" else ax - off if kind == ">=" else ax)
    if bounded:
        a.append([Q(1)] * n)
        rel.append("<=")
        b.append(sum(p, Q(0)) + rng.randint(0, 5))
    return a, rel, b


def hand_cases() -> list[str]:
    """Return the textbook cases and the degenerate and redundant families."""
    rng = _SeededRandom(20261225)
    rows = [
        row(
            (
                "opt",
                "max",
                [Q(3), Q(5)],
                [[Q(1), Q(0)], [Q(0), Q(2)], [Q(3), Q(2)]],
                ["<="] * 3,
                [Q(4), Q(12), Q(18)],
                Q(36),
            )
        ),
        row(("infeasible", "max", [Q(1)], [[Q(1)], [Q(1)]], ["<=", ">="], [Q(1), Q(2)], None)),
        row(("unbounded", "max", [Q(1), Q(0)], [[Q(1), Q(-1)]], ["<="], [Q(1)], None)),
    ]
    for _ in range(10):  # three lines through one point
        p = (Q(rng.randint(1, 3)), Q(rng.randint(1, 3)))
        a = [[Q(1), Q(0)], [Q(0), Q(1)], [Q(rng.randint(1, 2)), Q(rng.randint(1, 2))]]
        b = [sum((x * y for x, y in zip(r, p, strict=True)), Q(0)) for r in a]
        c = [Q(rng.randint(1, 4)), Q(rng.randint(1, 4))]
        a.append([Q(1), Q(1)])
        b.append(Q(20))
        sense = rng.choice(["max", "min"])
        rel = ["<="] * 4 if sense == "max" else [">="] * 3 + ["<="]
        rows.append(row(("opt", sense, c, a, rel, b, brute(sense, c, a, rel, b))))
    for k in range(10):  # a redundant row and alternative optima
        a = [[Q(1), Q(2)], [Q(2), Q(1)], [Q(1), Q(1)]]
        b = [Q(8), Q(8), Q(6)]
        a.append([2 * v for v in a[0]])
        b.append(2 * b[0])
        c = [Q(1), Q(2)] if k % 2 == 0 else [Q(rng.randint(1, 3)), Q(rng.randint(1, 3))]
        rel = ["<="] * 4
        rows.append(row(("opt", "max", c, a, rel, b, brute("max", c, a, rel, b))))
    return rows


def random_cases() -> list[str]:
    """Return random optimal, infeasible and unbounded cases."""
    rng = _SeededRandom(20261226)
    rows: list[str] = []
    for _ in range(110):
        n, m = rng.randint(1, 5), rng.randint(1, 5)
        frac_ok = rng.random() < 0.5
        a, rel, b = point_rows(rng, n, m, frac_ok=frac_ok, bounded=True)
        c = [num(rng, frac_ok=frac_ok) for _ in range(n)]
        sense = rng.choice(["max", "min"])
        best = brute(sense, c, a, rel, b)
        if best is None:
            msg = "a case with a feasible point has no basic solution"
            raise SystemExit(msg)
        rows.append(row(("opt", sense, c, a, rel, b, best)))
    for _ in range(10):  # rows that contradict
        n = rng.randint(1, 4)
        a, rel, b = point_rows(rng, n, rng.randint(1, 3), frac_ok=False, bounded=False)
        lo = rng.randint(2, 5)
        unit = [Q(1), *([Q(0)] * (n - 1))]
        a += [unit, unit]
        rel += ["<=", ">="]
        b += [Q(lo - 1), Q(lo)]
        c = [num(rng, frac_ok=False) for _ in range(n)]
        if brute("max", c, a, rel, b) is not None:
            msg = "a contradicting case is feasible"
            raise SystemExit(msg)
        rows.append(row(("infeasible", "max", c, a, rel, b, None)))
    for _ in range(15):  # unbounded along the ray e_k
        n, m = rng.randint(1, 4), rng.randint(1, 4)
        kk = rng.randrange(n)
        p = [Q(rng.randint(0, 3)) for _ in range(n)]
        a = []
        rel = []
        b = []
        for _ in range(m):
            r = [num(rng, frac_ok=False) for _ in range(n)]
            kind = rng.choice(["<=", ">=", "="])
            r[kk] = -abs(r[kk]) if kind == "<=" else abs(r[kk]) if kind == ">=" else Q(0)
            a.append(r)
            rel.append(kind)
            b.append(sum((x * y for x, y in zip(r, p, strict=True)), Q(0)))
        sense = rng.choice(["max", "min"])
        c = [num(rng, frac_ok=False) for _ in range(n)]
        c[kk] = Q(rng.randint(1, 4)) * (1 if sense == "max" else -1)
        rows.append(row(("unbounded", sense, c, a, rel, b, None)))
    return rows


def main() -> None:
    """Write the case file."""
    rows = hand_cases() + random_cases()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    head = (
        "# generator tools/oracle/gen_simplex.py, python fractions, seeds 20261225 and 20261226\n"
    )
    OUT.write_text(head + "\n".join(rows) + "\n")
    print(f"wrote {len(rows)} cases to {OUT}")


if __name__ == "__main__":
    main()
