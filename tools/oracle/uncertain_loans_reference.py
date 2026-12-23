"""Derivatives of every `_u` function of the library at 50 digits, with mpmath.

The functions are written from the formulas of spec/*.yaml; the Rust derivatives were not read.
Output: tests/data/uncertain_loans_reference.tsv, one row per function and point:
  function, x0, x1, x2, x3, i0, i1, g0, g1, g2, g3
x are the real inputs in the order of the plain call. For the functions with a `when` argument,
i0 is 0 for End and 1 for Begin. For the loan and depreciation functions i0 and i1 are the
integer inputs (nper and k; life and period). g are the partial derivatives with respect to the
real inputs, to 40 digits.
Run: python3 tools/oracle/uncertain_loans_reference.py
"""

from collections.abc import Callable
from functools import partial
from pathlib import Path
from typing import Any

import mpmath as mp

Num = Any
one = mp.mpf(1)


def ann_a(r: Num, n: Num) -> Num:
    """Return the formula ann_a at working precision."""
    return (1 - (1 + r) ** -n) / r


def ann_b(r: Num, n: Num) -> Num:
    """Return the formula ann_b at working precision."""
    return ((1 + r) ** n - 1) / r


def amort_pmt(r: Num, n: Num, p: Num) -> Num:
    """Return the formula amort_pmt at working precision."""
    return p * r / (1 - (1 + r) ** -n)


def balance(r: Num, p: Num, n: Num, k: Num) -> Num:
    """Return the formula balance at working precision."""
    return p * ((1 + r) ** n - (1 + r) ** k) / ((1 + r) ** n - 1)


def uncapped_ddb(c: Num, life: Num, period: Num) -> Num:
    """Return the formula uncapped_ddb at working precision."""
    rate = 2 / mp.mpf(life)
    return c * rate * (1 - rate) ** (period - 1)


def declining(c: Num, s: Num, life: Num, period: Num) -> Num:
    """Return the formula declining at working precision."""
    q = (s / c) ** (one / life)
    return c * q ** (period - 1) * (1 - q)


# name: (formula(x, i0, i1), takes `when` in i0)
FUNCS = {
    "annuity_pv": (lambda x, i, _j: x[2] * (1 + x[0] * i) * ann_a(x[0], x[1]), True),
    "annuity_fv": (lambda x, i, _j: x[2] * (1 + x[0] * i) * ann_b(x[0], x[1]), True),
    "growing_annuity_pv": (
        lambda x, _i, _j: (
            x[3] * (1 - ((1 + x[1]) / (1 + x[0])) ** x[2]) / (x[0] - x[1])
        ),
        False,
    ),
    "perpetuity": (lambda x, i, _j: x[1] * (1 + x[0] * i) / x[0], True),
    "growing_perpetuity": (lambda x, _i, _j: x[2] / (x[0] - x[1]), False),
    "sinking_fund_payment": (
        lambda x, i, _j: x[2] * x[0] / ((1 + x[0] * i) * ((1 + x[0]) ** x[1] - 1)),
        True,
    ),
    "balance_after": (lambda x, n, k: balance(x[0], x[1], n, k), False),
    "total_interest": (lambda x, n, _k: n * amort_pmt(x[0], n, x[1]) - x[1], False),
    "total_paid": (lambda x, n, _k: n * amort_pmt(x[0], n, x[1]), False),
    "straight_line": (lambda x, life, _k: (x[0] - x[1]) / life, False),
    "declining_balance": (
        lambda x, life, period: declining(x[0], x[1], life, period),
        False,
    ),
    # Away from the cap seams the double declining balance is the uncapped formula.
    "double_declining_balance": (
        lambda x, life, period: uncapped_ddb(x[0], life, period),
        False,
    ),
}

POINTS = {
    "annuity_pv": [
        (("0.05", "10", "100"), 0, 0),
        (("0.05", "7.5", "120"), 1, 0),
        (("-0.02", "12", "50"), 0, 0),
    ],
    "annuity_fv": [(("0.05", "10", "100"), 0, 0), (("0.07", "6.5", "80"), 1, 0)],
    "growing_annuity_pv": [
        (("0.08", "0.03", "10", "100"), 0, 0),
        (("0.04", "0.06", "7", "250"), 0, 0),
    ],
    "perpetuity": [(("0.05", "100"), 0, 0), (("0.08", "40"), 1, 0)],
    "growing_perpetuity": [
        (("0.08", "0.03", "100"), 0, 0),
        (("0.05", "-0.01", "60"), 0, 0),
    ],
    "sinking_fund_payment": [
        (("0.05", "10", "1000"), 0, 0),
        (("0.06", "8", "500"), 1, 0),
    ],
    "balance_after": [(("0.05", "1000"), 24, 7), (("0.01", "2500"), 36, 12)],
    "total_interest": [(("0.05", "1000"), 24, 0), (("0.02", "800"), 12, 0)],
    "total_paid": [(("0.05", "1000"), 24, 0), (("0.02", "800"), 12, 0)],
    "straight_line": [(("1000", "150"), 5, 0), (("500", "0"), 10, 0)],
    "declining_balance": [
        (("1000", "150"), 5, 1),
        (("1000", "150"), 5, 3),
        (("800", "100"), 8, 5),
    ],
    "double_declining_balance": [(("1000", "150"), 6, 1), (("1000", "100"), 10, 2)],
}


def along(f: Callable, point: tuple, j: int, t: Num) -> Num:
    """Value of f when input j is t and the others are fixed."""
    xs, i0, i1 = point
    y = list(xs)
    y[j] = t
    return f(y, i0, i1)


def main() -> None:
    """Write the reference table at 50 digits."""
    with mp.workdps(50):
        write_table()


def write_table() -> None:
    """Compute and write the rows."""
    rows = []
    for name, pts in POINTS.items():
        f, _ = FUNCS[name]
        for x, i0, i1 in pts:
            xs = [mp.mpf(v) for v in x]
            grads = [
                mp.diff(partial(along, f, (xs, i0, i1), j), xs[j])
                for j in range(len(xs))
            ]
            cells = list(x) + [""] * (4 - len(x))
            gcells = [mp.nstr(v, 40) for v in grads] + [""] * (4 - len(grads))
            rows.append([name, *cells, str(i0), str(i1), *gcells])
    out = (
        Path(__file__).resolve().parents[2]
        / "tests"
        / "data"
        / "uncertain_loans_reference.tsv"
    )
    header = "function\tx0\tx1\tx2\tx3\ti0\ti1\tg0\tg1\tg2\tg3"
    out.write_text(header + "\n" + "\n".join("\t".join(r) for r in rows) + "\n")


main()
