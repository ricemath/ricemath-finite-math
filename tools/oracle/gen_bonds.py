"""Fixtures of the bond and day count functions: python3 -I tools/oracle/gen_bonds.py.

Writes tests/fixtures/bonds.tsv and tests/fixtures/daycount.tsv and updates tests/fixtures/MANIFEST.
Shares no code with the crate. Bonds: mpmath at 60 digits, the price is a direct sum over the coupons
(no closed form), the durations come from the direct sum and from numeric derivatives of the price
(mpmath diff) and must agree. Day counts: Python datetime and fractions.Fraction.
"""

import datetime as dt
import hashlib
import pathlib
import random
import sys
from fractions import Fraction

import mpmath as mp

mp.mp.dps = 60
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"


def head(name):
    return (
        "# generator: tools/oracle/gen_bonds.py " + VERSION + "; python " + sys.version.split()[0]
        + "; mpmath " + mp.__version__ + "; " + name + "\n"
    )


def flt(v):
    return repr(float(v))


def price_fn(face, c, f, n, red, w):
    face, c, red, w = (mp.mpf(x) for x in (face, c, red, w))
    cpn = face * c / f

    def p(y):
        v = 1 / (1 + mp.mpf(y) / f)
        return sum(cpn * v ** (w + k) for k in range(n)) + red * v ** (w + n - 1)

    return p, cpn, w


def bond_rows():
    rng = random.Random(20261224)
    cases = []
    for f in (1, 2, 4, 12):
        for n in (1, 2, 10, 60):
            for y in (0.0, 1e-12, -0.01, 0.03, 0.12, 0.6):
                cases.append((100.0, 0.05, f, n, 100.0, 1.0, y))
    for _ in range(80):
        f = rng.choice((1, 2, 4, 12))
        cases.append(
            (
                round(rng.uniform(50, 2000), 2),
                round(rng.choice((0.0, rng.uniform(0, 0.15))), 4),
                f,
                rng.choice((1, 3, 7, 20, 120, 360)),
                round(rng.uniform(0, 1.2) * 100, 2) + 1.0,
                rng.uniform(0.01, 1.0),
                round(rng.uniform(-0.02, 0.2), 5),
            )
        )
    rows = []
    for face, c, f, n, red, w, y in cases:
        p, cpn, wm = price_fn(face, c, f, n, red, w)
        dirty = p(y)
        v = 1 / (1 + mp.mpf(y) / f)
        mac_num = sum((wm + k) * cpn * v ** (wm + k) for k in range(n))
        mac_num += (wm + n - 1) * mp.mpf(red) * v ** (wm + n - 1)
        mac = mac_num / dirty / f
        d1 = mp.diff(p, y, 1)
        d2 = mp.diff(p, y, 2)
        mod = mac * v
        assert abs(-d1 / dirty - mod) < mp.mpf(10) ** -30 * max(1, abs(mod))
        conv = d2 / dirty
        accrued = cpn * (1 - wm)
        base = [flt(face), flt(c), str(f), str(n), flt(red), flt(w)]
        rows.append(
            "price\t" + "\t".join(base + [flt(y), flt(dirty), flt(accrued), flt(dirty - accrued),
                                          flt(mac), flt(mod), flt(conv), flt(-mod * dirty / 10000)])
        )
        target = mp.mpf(float(dirty))
        if float(dirty) > 0:
            root = mp.findroot(lambda yy: p(yy) - target, y)
            rows.append("yield\t" + "\t".join(base + [flt(float(dirty)), flt(root)]))
    for f in (1, 2, 12):
        for yrs in (0.25, 1.0, 7.5, 30.0):
            for y in (-0.01, 0.0, 1e-10, 0.05, 0.4):
                face = 1000.0
                price = face * (1 + mp.mpf(y) / f) ** (-f * mp.mpf(yrs))
                pf = float(price)
                yy = f * ((face / mp.mpf(pf)) ** (1 / (f * mp.mpf(yrs))) - 1)
                rows.append("zero\t" + "\t".join([flt(face), str(f), flt(yrs), flt(y), flt(price), flt(yy)]))
    return rows


MONTH31 = (1, 3, 5, 7, 8, 10, 12)


def is_leap(y):
    return y % 4 == 0 and (y % 100 != 0 or y % 400 == 0)


def rand_date(rng):
    r = rng.random()
    y = rng.randint(1900, 2100)
    if r < 0.2:
        m, d = 2, rng.choice((27, 28, 29) if is_leap(y) else (27, 28))
    elif r < 0.45:
        m, d = rng.choice(MONTH31), rng.choice((29, 30, 31))
    else:
        m, d = rng.randint(1, 12), rng.randint(1, 28)
    return dt.date(y, m, d)


def frac(q):
    return str(q.numerator) + "/" + str(q.denominator)


def thirty(a, b, european):
    d1, d2 = min(a.day, 30), b.day
    if european or d1 > 29:
        d2 = min(d2, 30)
    return Fraction(360 * (b.year - a.year) + 30 * (b.month - a.month) + d2 - d1, 360)


def isda(a, b):
    total = Fraction(0)
    for y in range(a.year, b.year + 1):
        s = a if y == a.year else dt.date(y, 1, 1)
        e = b if y == b.year else dt.date(y + 1, 1, 1)
        total += Fraction((e - s).days, 366 if is_leap(y) else 365)
    return total


def daycount_rows():
    rng = random.Random(364)
    rows = []
    for _ in range(2000):
        a, b = sorted((rand_date(rng), rand_date(rng)))
        days = (b - a).days
        vals = [a.year, a.month, a.day, b.year, b.month, b.day, days]
        fr = [thirty(a, b, False), thirty(a, b, True), Fraction(days, 360),
              Fraction(days, 365), Fraction(days, 364), isda(a, b)]
        rows.append("pair\t" + "\t".join([str(x) for x in vals] + [frac(q) for q in fr]))
    for _ in range(300):
        f = rng.choice((1, 2, 4, 12))
        a = rand_date(rng)
        nxt = a + dt.timedelta(days=rng.randint(28, 370))
        b = a + dt.timedelta(days=rng.randint(0, (nxt - a).days))
        vals = [a.year, a.month, a.day, b.year, b.month, b.day, nxt.year, nxt.month, nxt.day, f]
        q = Fraction((b - a).days, f * (nxt - a).days)
        rows.append("icma\t" + "\t".join([str(x) for x in vals] + [frac(q)]))
    return rows


def write(path, name, cols, rows):
    text = head(name) + "# columns: " + cols + "\n" + "kind\tvalues\n" + "\n".join(rows) + "\n"
    path.write_text(text, encoding="utf-8")
    return len(rows)


def main():
    counts = {
        "bonds.tsv": write(
            FIX / "bonds.tsv",
            "bond price, yield, duration and zero coupon reference values",
            "price: face c f n R w y dirty accrued clean macaulay modified convexity bp_change; "
            "yield: face c f n R w dirty y; zero: face f years y price yield",
            bond_rows(),
        ),
        "daycount.tsv": write(
            FIX / "daycount.tsv",
            "day count reference values (Python datetime, fractions)",
            "pair: y1 m1 d1 y2 m2 d2 days 30bb 30e a360 a365 a364 isda; "
            "icma: y1 m1 d1 y2 m2 d2 yn mn dn f factor",
            daycount_rows(),
        ),
    }
    manifest = FIX / "MANIFEST"
    keep = [
        ln for ln in manifest.read_text(encoding="utf-8").splitlines()
        if not any(k in ln for k in ("bonds.tsv", "daycount.tsv", "gen_bonds.py"))
    ]
    for name, rows in counts.items():
        data = (FIX / name).read_bytes()
        keep.append(hashlib.sha256(data).hexdigest() + "  " + str(rows) + "  tests/fixtures/" + name)
    src = pathlib.Path(__file__).read_bytes()
    keep.append(hashlib.sha256(src).hexdigest() + "  0  tools/oracle/gen_bonds.py")
    manifest.write_text("\n".join(keep) + "\n", encoding="utf-8")


main()
