"""Fixture of the whole task functions: python3 -I tools/oracle/gen_whole_task.py.

Writes tests/fixtures/whole_task.tsv and updates tests/fixtures/MANIFEST. Shares no code with
the crate. mpmath at 40 digits. The payment is the sum of a geometric series, the extra payment
case is a period by period loop of balances, and the savings deposit comes from the value of
the deposits as a sum of powers.
"""

import hashlib
import pathlib
import sys

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
LOANS = [
    (310000.0, 6.4, 12, 360),
    (18000.0, 7.9, 12, 60),
    (200000.0, 6.0, 12, 360),
    (200000.0, 5.5, 12, 360),
    (18000.0, 8.4, 12, 48),
    (5000.0, 0.0, 12, 24),
    (75000.0, 12.5, 26, 130),
    (1200.0, 3.0, 4, 8),
]
EXTRAS = [
    (310000.0, 6.4, 12, 360, 300.0),
    (18000.0, 7.9, 12, 60, 100.0),
    (9000.0, 5.0, 52, 200, 20.0),
]
FEES = [0.0, 450.0, 4000.0]
SAVINGS = [
    (20000.0, 2000.0, 3.0, 12, 60, 0),
    (10000.0, 0.0, 0.0, 12, 40, 0),
    (50000.0, 1000.0, 4.5, 4, 80, 1),
    (1000.0, 5000.0, 3.0, 12, 12, 0),
]


def flt(v: object) -> str:
    """Return the shortest text that reads back as the same binary64 value."""
    return repr(float(v))  # type: ignore[arg-type]


def period(rate: float, ppy: int) -> mp.mpf:  # type: ignore[valid-type]
    """Return the rate of one period."""
    return mp.mpf(rate) / 100 / ppy


def pay(p: float, rate: float, ppy: int, n: int) -> mp.mpf:  # type: ignore[valid-type]
    """Return the level payment from the present value of the payments."""
    i = period(rate, ppy)
    if i == 0:
        return mp.mpf(p) / n
    return mp.mpf(p) * i / (1 - (1 + i) ** (-n))


def summary_row(p: float, rate: float, ppy: int, n: int) -> str:
    """One loan_summary row."""
    a = pay(p, rate, ppy, n)
    i = period(rate, ppy)
    tp = a * n
    vals = [p, rate, ppy, n, a, tp, tp - p, mp.mpf(p) * i, a - mp.mpf(p) * i]
    cells = [flt(v) if k not in (2, 3) else str(v) for k, v in enumerate(vals)]
    return "\t".join(["loan_summary", *cells])


Terms = tuple[float, float, int, int]


def compare_row(a: Terms, fa: float, b: Terms, fb: float) -> str:
    """One loan_compare row."""
    pa, pb = pay(*a), pay(*b)
    ca, cb = pa * a[3] + fa, pb * b[3] + fb
    head = [a[0], a[1], a[2], a[3], fa, b[0], b[1], b[2], b[3], fb]
    out = [pa, pb, ca, cb]
    cells = [str(v) if k in (2, 3, 7, 8) else flt(v) for k, v in enumerate(head)]
    return "\t".join(["loan_compare", *cells, *[flt(v) for v in out]])


def extra_row(loan: Terms, extra: float) -> str:
    """One extra_payment_effect row, from a loop of balances."""
    p, rate, ppy, n = loan
    a = pay(p, rate, ppy, n)
    i = period(rate, ppy)
    bal, paid_interest = mp.mpf(p), mp.mpf(0)
    last, after = bal, n
    for k in range(1, n + 1):
        interest = bal * i
        paid_interest += interest
        if k == n or bal + interest <= a + extra:
            last, after = bal + interest, k
            break
        bal = bal + interest - a - extra
    saved = (a * n - p) - paid_interest
    cells = [flt(p), flt(rate), str(ppy), str(n), flt(extra), str(after), flt(saved), flt(last)]
    return "\t".join(["extra_payment_effect", *cells])


def savings_row(goal: tuple[float, float, float], dpy: int, n: int, begin: int) -> str:
    """One savings_goal row; the deposit solves target = start growth + deposits growth."""
    t, s, rate = goal
    i = period(rate, dpy)
    grown = mp.mpf(s) * (1 + i) ** n
    need = mp.mpf(t) - grown
    if need <= 0:
        dep, reached = mp.mpf(0), 1
        earned = grown - s
    else:
        reached = 0
        if i == 0:
            dep = need / n
        else:
            k = 1 + i if begin else 1
            dep = need / (k * ((1 + i) ** n - 1) / i)
        earned = t - s - dep * n
    cells = [flt(t), flt(s), flt(rate), str(dpy), str(n), str(begin)]
    out = [flt(v) for v in (dep, dep * n, earned, grown)]
    return "\t".join(["savings_goal", *cells, *out, str(reached)])


@mp.workdps(40)
def main() -> None:
    """Write the fixture and its MANIFEST line."""
    head = (
        "# generator: tools/oracle/gen_whole_task.py "
        + VERSION
        + "; python "
        + sys.version.split()[0]
        + "; mpmath "
        + mp.__version__
        + "; whole task reference values; 40 digits\n"
        "# columns: loan_summary: P rate ppy n payment total_paid total_interest "
        "first_interest first_principal; "
        "loan_compare: Pa ra ppya na fa Pb rb ppyb nb fb pay_a pay_b cost_a cost_b; "
        "extra_payment_effect: P rate ppy n extra payments_after interest_saved last; "
        "savings_goal: target start rate dpy n begin deposit total_deposits "
        "interest_earned value_of_start reached\n"
        "kind\tvalues\n"
    )
    rows = [summary_row(*x) for x in LOANS]
    rows += [compare_row(LOANS[2][:4], FEES[0], LOANS[3][:4], FEES[2])]
    rows += [compare_row(LOANS[1][:4], FEES[1], LOANS[4][:4], FEES[0])]
    rows += [extra_row(x[:4], x[4]) for x in EXTRAS]
    rows += [savings_row(x[:3], x[3], x[4], x[5]) for x in SAVINGS]
    (FIX / "whole_task.tsv").write_text(head + "\n".join(rows) + "\n", encoding="utf-8")
    manifest = FIX / "MANIFEST"
    keep = [
        ln
        for ln in manifest.read_text(encoding="utf-8").splitlines()
        if not any(k in ln for k in ("whole_task.tsv", "gen_whole_task.py"))
    ]
    digest = hashlib.sha256((FIX / "whole_task.tsv").read_bytes()).hexdigest()
    keep.append(digest + "  " + str(len(rows)) + "  tests/fixtures/whole_task.tsv")
    src = pathlib.Path(__file__).read_bytes()
    keep.append(hashlib.sha256(src).hexdigest() + "  0  tools/oracle/gen_whole_task.py")
    manifest.write_text("\n".join(keep) + "\n", encoding="utf-8")


main()
