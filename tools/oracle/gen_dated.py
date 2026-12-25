"""Fixture of the dated cash flow functions: python3 -I tools/oracle/gen_dated.py.

Writes tests/fixtures/dated.tsv and updates tests/fixtures/MANIFEST. Shares no code with the
crate. mpmath at 40 digits: the present value is a direct sum of powers, a root is found by
bisection in x = 1 + rate (not by the solver of the crate), the slopes of the rate with respect to
the amounts come from a second bisection with a changed amount (central difference).
"""

import hashlib
import pathlib
import random
import sys
from typing import Any

import mpmath as mp

mp.mp.dps = 40  # noqa
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
YEAR = 365
Mpf = Any  # mpmath.mpf is a variable, not a type


class _SeededRandom(random.Random):
    """A seeded generator for reproducible fixture inputs, not for security."""


def flt(v: float | Mpf) -> str:
    """Return the shortest text that reads back as the same binary64 value."""
    return repr(float(v))


def pv(rate: Mpf, amounts: list[float], days: list[int]) -> Mpf:
    """Present value: direct sum of powers."""
    x = 1 + mp.mpf(rate)
    return sum(
        mp.mpf(p) * x ** (-mp.mpf(d - days[0]) / YEAR) for p, d in zip(amounts, days, strict=True)
    )


def pv_x(x: Mpf, amounts: list[float], days: list[int]) -> Mpf:
    """Present value as a function of x = 1 + rate."""
    return sum(
        mp.mpf(p) * x ** (-mp.mpf(d - days[0]) / YEAR) for p, d in zip(amounts, days, strict=True)
    )


def bisect_root(amounts: list[float], days: list[int], lo: float, hi: float) -> Mpf:
    """Return the root in x between lo and hi (a sign change is required), as a rate."""
    a, b = mp.mpf(lo), mp.mpf(hi)
    fa = pv_x(a, amounts, days)
    if fa * pv_x(b, amounts, days) > 0:
        msg = "no sign change"
        raise ValueError(msg)
    for _ in range(220):
        m = (a + b) / 2
        fm = pv_x(m, amounts, days)
        if fm * fa > 0:
            a, fa = m, fm
        else:
            b = m
    return (a + b) / 2 - 1


def scale_slope(
    rate: Mpf, amounts: list[float], days: list[int]
) -> tuple[Mpf, Mpf, Mpf]:
    """Return sum|P x^-t|, dXNPV/drate and sum|P t x^(-t-1)|."""
    x = 1 + mp.mpf(rate)
    sc = sl = sa = mp.mpf(0)
    for p, d in zip(amounts, days, strict=True):
        t = mp.mpf(d - days[0]) / YEAR
        sc += abs(mp.mpf(p)) * x ** (-t)
        sl += -mp.mpf(p) * t * x ** (-t - 1)
        sa += abs(mp.mpf(p)) * t * x ** (-t - 1)
    return sc, sl, sa


def join(items: list[float] | list[int]) -> list[str]:
    """Return the texts of a list of numbers."""
    return [str(v) if isinstance(v, int) else flt(v) for v in items]


def random_days(rng: _SeededRandom, n: int, span: int) -> list[int]:
    """Return n sorted day numbers from 0 to about span days (the first is 0)."""
    days = sorted(rng.randint(0, span) for _ in range(n - 1))
    return [0, *days]


def xnpv_rows(rng: _SeededRandom) -> list[str]:
    """Return 21 rows of present values at random rates."""
    rows = []
    cases = [([-10000.0, 2750.0, 4250.0, 3250.0, 2750.0], [0, 60, 303, 411, 456], 0.09)]
    for i in range(20):
        n = rng.choice((2, 3, 5, 10, 30, 60))
        rate = rng.uniform(-0.9, 5.0) if i % 4 else rng.choice((-0.9, 0.0, 5.0, 0.05))
        tmax = min(40 * YEAR, int(12 / abs(mp.log1p(rate)) * YEAR) if rate else 40 * YEAR)
        days = random_days(rng, n, max(1, tmax if i % 5 else 1))
        amounts = [
            round(rng.choice((-1, 1)) * 10 ** rng.uniform(-2, 12), 2) or 0.01 for _ in range(n)
        ]
        cases.append((amounts, days, rate))
    for amounts, days, rate in cases:
        sc, sl, sa = scale_slope(rate, amounts, days)
        rows.append(
            "\t".join(
                [
                    "xnpv",
                    flt(rate),
                    str(len(amounts)),
                    *join(amounts),
                    *join(days),
                    flt(pv(rate, amounts, days)),
                    flt(sc),
                    flt(sl),
                    flt(sa),
                ]
            )
        )
    return rows


def xirr_rows(rng: _SeededRandom) -> list[str]:
    """Return rows of rates of return built to have one root, plus the special cases."""
    rows = []
    cases: list[tuple[list[float], list[int]]] = [
        ([-10000.0, 2750.0, 4250.0, 3250.0, 2750.0], [0, 60, 303, 411, 456])
    ]
    for _ in range(17):
        n = rng.choice((2, 3, 5, 12, 40, 60))
        rate = rng.uniform(-0.9, 5.0)
        tmax = int(min(40.0, 12 / abs(float(mp.log1p(rate))) if rate else 40.0) * YEAR)
        days = random_days(rng, n, max(1, rng.choice((tmax, max(1, tmax // 50)))))
        days[-1] = max(days[-1], 1)
        later = [round(10 ** rng.uniform(-2, 12), 2) or 0.01 for _ in range(n - 1)]
        x = 1 + mp.mpf(rate)
        first = -sum(
            mp.mpf(p) * x ** (-mp.mpf(d) / YEAR) for p, d in zip(later, days[1:], strict=True)
        )
        cases.append(([float(first), *later], days))
    for amounts, days in cases:
        root = bisect_root(amounts, days, 1e-6, 1e6 + 1)
        sc, sl, sa = scale_slope(root, amounts, days)
        grads = []
        for idx in (0, len(amounts) - 1):
            h = abs(mp.mpf(amounts[idx])) * mp.mpf("1e-12")
            hi, lo = amounts.copy(), amounts.copy()
            hi[idx] = mp.mpf(amounts[idx]) + h  # type: ignore[call-overload]
            lo[idx] = mp.mpf(amounts[idx]) - h  # type: ignore[call-overload]
            grads.append(
                (bisect_root(hi, days, 1e-6, 1e6 + 1) - bisect_root(lo, days, 1e-6, 1e6 + 1))
                / (2 * h)
            )
        rows.append(
            "\t".join(
                [
                    "xirr",
                    str(len(amounts)),
                    *join(amounts),
                    *join(days),
                    *(flt(v) for v in (root, sc, sl, sa, grads[0], grads[1])),
                ]
            )
        )
    # Two roots: -1000, 2300, -1320 on days 0, 365, 730; roots 0.1 and 0.2 by the quadratic.
    amounts, days = [-1000.0, 2300.0, -1320.0], [0, 365, 730]
    a, b, c = (mp.mpf(v) for v in (-1320, 2300, -1000))
    # a y^2 + b y + c = 0 with y = 1/(1+r)
    disc = mp.sqrt(b * b - 4 * a * c)
    roots = sorted(1 / ((-b + s * disc) / (2 * a)) - 1 for s in (1, -1))
    for r in roots:
        assert abs(pv(r, amounts, days)) < mp.mpf("1e-30")
    roots_row = (
        "\t".join(
            [
                "roots",
                str(3),
                *join(amounts),
                *join(days),
                "-0.5",
                "5.0",
                "2",
                *(flt(r) for r in roots),
            ]
        )
    )
    rows.extend((roots_row, "err\t3\t-5.0\t10.0\t-1.0\t7\t7\t7"))
    return rows


def main() -> None:
    """Write the fixture and its MANIFEST line."""
    rng = _SeededRandom(20261224)
    head = (
        "# generator: tools/oracle/gen_dated.py "
        + VERSION
        + "; python "
        + sys.version.split()[0]
        + "; mpmath "
        + mp.__version__
        + "; dated cash flow reference values; 40 digits\n"
        "# columns: xnpv: rate n P.. d.. value scale dRate scale2; "
        "xirr: n P.. d.. root scale dRate scale2 dr/dP_first dr/dP_last; "
        "roots: n P.. d.. low high count r..; err: n P.. d.. (one day, no root)\n"
        "kind\tvalues\n"
    )
    rows = xnpv_rows(rng) + xirr_rows(rng)
    (FIX / "dated.tsv").write_text(head + "\n".join(rows) + "\n", encoding="utf-8")
    manifest = FIX / "MANIFEST"
    keep = [
        ln
        for ln in manifest.read_text(encoding="utf-8").splitlines()
        if not any(k in ln for k in ("dated.tsv", "gen_dated.py"))
    ]
    digest = hashlib.sha256((FIX / "dated.tsv").read_bytes()).hexdigest()
    keep.append(digest + "  " + str(len(rows)) + "  tests/fixtures/dated.tsv")
    src = pathlib.Path(__file__).read_bytes()
    keep.append(hashlib.sha256(src).hexdigest() + "  0  tools/oracle/gen_dated.py")
    manifest.write_text("\n".join(keep) + "\n", encoding="utf-8")


main()
