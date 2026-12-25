"""Cases of the exact simplex tests: python3 -I tools/oracle/gen_simplex.py.

Writes tests/data/simplex_cases.tsv. Standard library only (fractions); shares no code with the
crate. Optimal cases are solved by brute force: for every choice of m basic columns of the
standard-form matrix, solve the square system exactly, keep the solutions with all variables >= 0,
take the best objective. Unbounded cases are built with a known ray; infeasible cases have rows that
contradict (or the brute force finds no feasible basic solution).

Columns (tab separated): status, sense, n, m, c, a (row major), relations, b, objective.
Lists are separated by spaces; a number is `p` or `p/q`.
"""

import itertools
import pathlib
import random
from fractions import Fraction as F

OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "simplex_cases.tsv"


def fmt(q):
    q = F(q)
    return str(q.numerator) if q.denominator == 1 else f"{q.numerator}/{q.denominator}"


def solve_square(mat, rhs):
    k = len(mat)
    aug = [[*row[:], rhs[i]] for i, row in enumerate(mat)]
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
                aug[r] = [x - f * y for x, y in zip(aug[r], aug[col], strict=False)]
    return [aug[i][k] for i in range(k)]


def independent_rows(a, rel, b):
    """Indices of rows that are independent in standard form; None when a dropped row contradicts."""
    m, n = len(a), len(a[0])
    ns = sum(1 for r in rel if r != "=")
    full, si = [], n
    for i in range(m):
        r = list(a[i]) + [F(0)] * ns
        if rel[i] != "=":
            r[si] = F(1 if rel[i] == "<=" else -1)
            si += 1
        full.append([*r, b[i]])
    basis, keep = [], []
    for i, r in enumerate(full):
        r = r[:]
        for br, pc in basis:
            if r[pc] != 0:
                f = r[pc]
                r = [x - f * y for x, y in zip(r, br, strict=False)]
        pc = next((j for j in range(n + ns) if r[j] != 0), None)
        if pc is None:
            if r[-1] != 0:
                return None
            continue
        r = [x / r[pc] for x in r]
        basis.append((r, pc))
        keep.append(i)
    return keep


def brute(sense, c, a, rel, b):
    """Best objective over basic feasible solutions, or None when there is none."""
    keep = independent_rows(a, rel, b)
    if keep is None:
        return None
    # Slack columns of kept rows only; a dropped row is an equality implied by the others.
    a, rel, b = [a[i] for i in keep], [rel[i] for i in keep], [b[i] for i in keep]
    m, n = len(a), len(c)
    cols = [[a[i][j] for i in range(m)] for j in range(n)]
    cost = list(c)
    for i, r in enumerate(rel):
        if r != "=":
            cols.append([F(1 if r == "<=" else -1) if k == i else F(0) for k in range(m)])
            cost.append(F(0))
    best = None
    for pick in itertools.combinations(range(len(cols)), m):
        mat = [[cols[j][i] for j in pick] for i in range(m)]
        sol = solve_square(mat, list(b))
        if sol is None or any(v < 0 for v in sol):
            continue
        val = sum(cost[j] * v for j, v in zip(pick, sol, strict=False))
        if best is None or (val > best if sense == "max" else val < best):
            best = val
    return best


def num(rng, frac_ok):
    if frac_ok and rng.random() < 0.35:
        return F(rng.randint(-6, 6), rng.choice([2, 3, 4]))
    return F(rng.randint(-4, 5))


def row(case):
    status, sense, c, a, rel, b, obj = case
    n, m = len(c), len(a)
    cells = [
        status,
        sense,
        str(n),
        str(m),
        " ".join(map(fmt, c)),
        " ".join(fmt(v) for r in a for v in r),
        " ".join(rel),
        " ".join(map(fmt, b)),
        "-" if obj is None else fmt(obj),
    ]
    return "\t".join(cells)


def feasible_point_rows(rng, n, m, frac_ok, bounded):
    p = [F(rng.randint(0, 4)) if not frac_ok else F(rng.randint(0, 8), 2) for _ in range(n)]
    a, rel, b = [], [], []
    for _ in range(m):
        r = [num(rng, frac_ok) for _ in range(n)]
        kind = rng.choice(["<=", "<=", ">=", "="])
        ax = sum(x * y for x, y in zip(r, p, strict=False))
        off = F(0) if rng.random() < 0.5 else F(rng.randint(0, 3))
        a.append(r)
        rel.append(kind)
        b.append(ax + off if kind == "<=" else ax - off if kind == ">=" else ax)
    if bounded:
        a.append([F(1)] * n)
        rel.append("<=")
        b.append(sum(p) + rng.randint(0, 5))
    return a, rel, b


def main() -> None:
    rng = random.Random(20261225)
    rows = []
    # Hand cases.
    rows.append(
        row(
            (
                "opt",
                "max",
                [F(3), F(5)],
                [[F(1), F(0)], [F(0), F(2)], [F(3), F(2)]],
                ["<=", "<=", "<="],
                [F(4), F(12), F(18)],
                F(36),
            )
        )
    )
    rows.append(
        row(("infeasible", "max", [F(1)], [[F(1)], [F(1)]], ["<=", ">="], [F(1), F(2)], None))
    )
    rows.append(row(("unbounded", "max", [F(1), F(0)], [[F(1), F(-1)]], ["<="], [F(1)], None)))
    # Degenerate: three lines through one point.
    for k in range(10):
        p = (F(rng.randint(1, 3)), F(rng.randint(1, 3)))
        a = [[F(1), F(0)], [F(0), F(1)], [F(1), F(1)]]
        a[2] = [F(rng.randint(1, 2)), F(rng.randint(1, 2))]
        b = [sum(x * y for x, y in zip(r, p, strict=False)) for r in a]
        c = [F(rng.randint(1, 4)), F(rng.randint(1, 4))]
        a.append([F(1), F(1)])
        b.append(F(20))
        sense = rng.choice(["max", "min"])
        rel = ["<="] * 4 if sense == "max" else [">="] * 3 + ["<="]
        rows.append(row(("opt", sense, c, a, rel, b, brute(sense, c, a, rel, b))))
    # Redundant rows and alternative optima.
    for k in range(10):
        a = [[F(1), F(2)], [F(2), F(1)], [F(1), F(1)]]
        b = [F(8), F(8), F(6)]
        a.append([2 * v for v in a[0]])
        b.append(2 * b[0])
        c = [F(1), F(2)] if k % 2 == 0 else [F(rng.randint(1, 3)), F(rng.randint(1, 3))]
        rel = ["<="] * 4
        rows.append(row(("opt", "max", c, a, rel, b, brute("max", c, a, rel, b))))
    # Random feasible and bounded problems (some turn out infeasible never: p is feasible).
    count = 0
    while count < 110:
        n, m = rng.randint(1, 5), rng.randint(1, 5)
        frac_ok = rng.random() < 0.5
        a, rel, b = feasible_point_rows(rng, n, m, frac_ok, True)
        c = [num(rng, frac_ok) for _ in range(n)]
        sense = rng.choice(["max", "min"])
        best = brute(sense, c, a, rel, b)
        assert best is not None
        rows.append(row(("opt", sense, c, a, rel, b, best)))
        count += 1
    # Contradicting rows.
    for k in range(10):
        n = rng.randint(1, 4)
        a, rel, b = feasible_point_rows(rng, n, rng.randint(1, 3), False, False)
        lo = rng.randint(2, 5)
        a += [[F(1)] + [F(0)] * (n - 1), [F(1)] + [F(0)] * (n - 1)]
        rel += ["<=", ">="]
        b += [F(lo - 1), F(lo)]
        c = [num(rng, False) for _ in range(n)]
        assert brute("max", c, a, rel, b) is None
        rows.append(row(("infeasible", "max", c, a, rel, b, None)))
    # Unbounded by a known ray e_k.
    for k in range(15):
        n, m = rng.randint(1, 4), rng.randint(1, 4)
        kk = rng.randrange(n)
        p = [F(rng.randint(0, 3)) for _ in range(n)]
        a, rel, b = [], [], []
        for _ in range(m):
            r = [num(rng, False) for _ in range(n)]
            kind = rng.choice(["<=", ">=", "="])
            r[kk] = F(-abs(r[kk])) if kind == "<=" else F(abs(r[kk])) if kind == ">=" else F(0)
            ax = sum(x * y for x, y in zip(r, p, strict=False))
            a.append(r)
            rel.append(kind)
            b.append(ax)
        c = [num(rng, False) for _ in range(n)]
        sense = rng.choice(["max", "min"])
        c[kk] = F(rng.randint(1, 4)) * (1 if sense == "max" else -1)
        rows.append(row(("unbounded", sense, c, a, rel, b, None)))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(
        "# generator tools/oracle/gen_simplex.py, python fractions, seed 20261225\n"
        + "\n".join(rows)
        + "\n"
    )
    print(f"wrote {len(rows)} cases to {OUT}")


if __name__ == "__main__":
    main()
