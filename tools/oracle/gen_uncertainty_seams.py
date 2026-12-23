"""Calculate documented real-formula seam examples with mpmath at 50 digits."""

from pathlib import Path

import mpmath as mp
from mpmath.ctx_mp_python import _mpf

mp.mp.dps = 50
ROUNDING_THRESHOLD = mp.mpf(10) ** (5 - mp.mp.dps)
N = 12
COST = mp.mpf(1000)
PAYMENT = mp.mpf(100)
RATE = mp.mpf("0.03")
rows = []

# Finite sums are smooth continuations at zero, avoiding a removable 0/0.
for name, expression in (
    ("fv Z/X", lambda r: -COST * (1 + r) ** N + PAYMENT * sum((1 + r) ** j for j in range(N))),
    ("pv Z/X", lambda r: PAYMENT * sum((1 + r) ** -j for j in range(1, N + 1))),
    ("pmt Z/X/U", lambda r: -COST / sum((1 + r) ** -j for j in range(1, N + 1))),
    ("annuity_pv Z", lambda r: PAYMENT * sum((1 + r) ** -j for j in range(1, N + 1))),
    ("annuity_fv Z", lambda r: PAYMENT * sum((1 + r) ** j for j in range(N))),
    ("sinking_fund_payment Z/X/U", lambda r: COST / sum((1 + r) ** j for j in range(N))),
    (
        "ipmt Z/X",
        lambda r: -r * (COST * (1 + r) - COST / sum((1 + r) ** -j for j in range(1, N + 1))),
    ),
    ("ppmt Z/X/E", lambda r: -COST * (1 + r) / sum((1 + r) ** j for j in range(N))),
    (
        "balance_after Z/X",
        lambda r: (
            COST * sum((1 + r) ** j for j in range(N - 4)) / sum((1 + r) ** j for j in range(N))
        ),
    ),
    ("total_paid Z/X", lambda r: N * COST / sum((1 + r) ** -j for j in range(1, N + 1))),
    ("total_interest Z/X", lambda r: N * COST / sum((1 + r) ** -j for j in range(1, N + 1)) - COST),
):
    slope = mp.diff(expression, 0)
    rows.append((name, "rate = 0", expression(0) - expression(0), slope, slope, "corner"))

# nper at r=0: expansion of the logarithm quotient, End, fv=0.
ZERO_NPER = COST / PAYMENT
NPER_SLOPE = (ZERO_NPER**2 + ZERO_NPER) / 2
rows.append(("nper Z", "rate = 0", mp.mpf(0), NPER_SLOPE, NPER_SLOPE, "corner"))
# An isolated zero root: F = -100 sum((1+r)^j) + 1200 (1+r)^12.
F_RATE = mp.diff(lambda r: 1200 * (1 + r) ** N - PAYMENT * sum((1 + r) ** j for j in range(N)), 0)
ROOT_SLOPE = -1 / F_RATE
rows.append(
    (
        "rate R (isolated root)",
        "fv = 0; pv = 1200; rate = 0",
        mp.mpf(0),
        ROOT_SLOPE,
        ROOT_SLOPE,
        "corner",
    )
)


# The growing annuity is a finite sum when the period count is integer.
def growing(r: _mpf | int) -> _mpf:
    """Evaluate the smooth expression on this branch."""
    return PAYMENT * sum((1 + RATE) ** (j - 1) / (1 + mp.mpf(r)) ** j for j in range(1, N + 1))


G_SLOPE = mp.diff(growing, RATE)
rows.append(
    (
        "growing_annuity_pv G",
        "rate = growth = 0.03",
        growing(RATE) - PAYMENT * N / (1 + RATE),
        G_SLOPE,
        G_SLOPE,
        "corner",
    )
)


# Both logarithm branches in declining_balance, period=2, life=5.
def left(s: _mpf | int) -> _mpf:
    """Evaluate the smooth expression on this branch."""
    return COST * mp.exp(mp.log(s / COST) / 5) * -mp.expm1(mp.log(s / COST) / 5)


def right(s: _mpf | int) -> _mpf:
    """Evaluate the smooth expression on this branch."""
    return (
        COST * mp.exp(mp.log1p((s - COST) / COST) / 5) * -mp.expm1(mp.log1p((s - COST) / COST) / 5)
    )


rows.append(
    (
        "declining_balance DH",
        "salvage = 500",
        right(500) - left(500),
        mp.diff(left, 500),
        mp.diff(right, 500),
        "corner",
    )
)
# Each requested period can cross a clamp in that or any earlier period.
for period in range(1, 6):
    seam = COST * mp.mpf("0.6") ** period
    rows.append(
        (
            f"double_declining_balance DC, period {period}",
            f"salvage = {mp.nstr(seam, 18)}",
            mp.mpf(0),
            mp.mpf(0),
            mp.mpf(-1),
            "corner",
        )
    )
    if period < 5:
        rows.append(
            (
                f"double_declining_balance DZ, period {period + 1}",
                f"salvage = {mp.nstr(seam, 18)}",
                mp.mpf(0),
                mp.mpf(-1),
                mp.mpf(0),
                "corner",
            )
        )

# End-to-Begin selector steps; slopes on each fixed selector vary rate.
for name, end, begin in (
    (
        "fv",
        lambda r: -COST * (1 + r) ** N + PAYMENT * sum((1 + r) ** j for j in range(N)),
        lambda r: -COST * (1 + r) ** N + PAYMENT * (1 + r) * sum((1 + r) ** j for j in range(N)),
    ),
    (
        "pv",
        lambda r: PAYMENT * sum((1 + r) ** -j for j in range(1, N + 1)),
        lambda r: PAYMENT * sum((1 + r) ** -j for j in range(N)),
    ),
    (
        "pmt",
        lambda r: -COST / sum((1 + r) ** -j for j in range(1, N + 1)),
        lambda r: -COST / sum((1 + r) ** -j for j in range(N)),
    ),
    (
        "nper",
        lambda r: mp.log(1 - r * COST / (-PAYMENT + COST * r)) / mp.log1p(r),
        lambda r: mp.log(1 - r * COST / (-PAYMENT * (1 + r) + COST * r)) / mp.log1p(r),
    ),
    (
        "annuity_pv",
        lambda r: PAYMENT * sum((1 + r) ** -j for j in range(1, N + 1)),
        lambda r: PAYMENT * sum((1 + r) ** -j for j in range(N)),
    ),
    (
        "annuity_fv",
        lambda r: PAYMENT * sum((1 + r) ** j for j in range(N)),
        lambda r: PAYMENT * sum((1 + r) ** j for j in range(1, N + 1)),
    ),
    ("perpetuity", lambda r: PAYMENT / r, lambda r: PAYMENT * (1 + r) / r),
    (
        "sinking_fund_payment",
        lambda r: COST / sum((1 + r) ** j for j in range(N)),
        lambda r: COST / sum((1 + r) ** j for j in range(1, N + 1)),
    ),
    (
        "ipmt per=2",
        lambda r: -r * (COST * (1 + r) - COST / sum((1 + r) ** -j for j in range(1, N + 1))),
        lambda r: (
            -r * (COST * (1 + r) - COST / sum((1 + r) ** -j for j in range(1, N + 1))) / (1 + r)
        ),
    ),
    (
        "ppmt per=2",
        lambda r: -COST * (1 + r) / sum((1 + r) ** j for j in range(N)),
        lambda r: -COST / sum((1 + r) ** j for j in range(N)),
    ),
):
    step = begin(RATE) - end(RATE)
    threshold = mp.mpf("0.0001") if name == "nper" else mp.mpf("0.01")
    rows.append(
        (
            f"{name} W",
            "End -> Begin; rate = 0.03",
            step,
            mp.diff(end, RATE),
            mp.diff(begin, RATE),
            "corner" if abs(step) <= threshold else "jump",
        )
    )

# Timing choices for the first payment and the solved rate.
for name, end, begin in (
    ("ipmt per=1", lambda r: -COST * r, lambda _r: mp.mpf(0)),
    (
        "ppmt per=1",
        lambda r: -COST / sum((1 + r) ** j for j in range(N)),
        lambda r: -COST / sum((1 + r) ** -j for j in range(N)),
    ),
):
    step = begin(RATE) - end(RATE)
    rows.append(
        (
            name + " W",
            "End -> Begin; rate = 0.03",
            step,
            mp.diff(end, RATE),
            mp.diff(begin, RATE),
            "corner" if abs(step) <= mp.mpf("0.01") else "jump",
        )
    )

root_values = []
root_slopes = []
for residual in (
    lambda r: COST * (1 + r) ** N - PAYMENT * sum((1 + r) ** j for j in range(N)),
    lambda r: COST * (1 + r) ** N - PAYMENT * (1 + r) * sum((1 + r) ** j for j in range(N)),
):
    root = mp.findroot(residual, (mp.mpf("0.01"), mp.mpf("0.05")))
    root_values.append(root)
    root_slopes.append(-((1 + root) ** N) / mp.diff(residual, root))
rows.append(
    (
        "rate W",
        "End -> Begin; slopes vary pv",
        root_values[1] - root_values[0],
        root_slopes[0],
        root_slopes[1],
        "jump",
    )
)

# Frequency is exact. Slopes vary the real annual rate on each fixed frequency.
for name, expression in (
    ("compound_amount", lambda r, m: COST * (1 + r / m) ** (m * N)),
    ("effective_rate", lambda r, m: (1 + r / m) ** m - 1),
    ("nominal_rate", lambda r, m: m * ((1 + r) ** (mp.mpf(1) / m) - 1)),
):
    step = expression(RATE, 12) - expression(RATE, 1)
    threshold = mp.mpf("0.01") if name == "compound_amount" else mp.mpf("0.000001")
    rows.append(
        (
            name + " M",
            "m: 1 -> 12; rate = 0.03",
            step,
            mp.diff(lambda r, expr=expression: expr(r, 1), RATE),
            mp.diff(lambda r, expr=expression: expr(r, 12), RATE),
            "corner" if abs(step) <= threshold else "jump",
        )
    )

# For nper=2, pv=1, pmt=-2, fv=2.99, the roots are +/-0.1.
# Perturbing pmt selects the negative root on the left and positive on the right.
TIE_ROOT = mp.sqrt(3 - mp.mpf("2.99"))
rows.append(
    (
        "rate R selection tie",
        "pmt = -2; nper=2, pv=1, fv=2.99",
        2 * TIE_ROOT,
        -(2 - TIE_ROOT) / (-2 * TIE_ROOT),
        -(2 + TIE_ROOT) / (2 * TIE_ROOT),
        "jump",
    )
)

# Page prose and scope rows are authored separately; only the delimited section is generated.
page = Path(__file__).resolve().parents[2] / "docs/uncertainty-scope.md"
text = page.read_text()
section = (
    "| Function / seam | Coordinate | Step | Left slope | Right slope | Result |\n"
    "|---|---|---|---|---|---|\n"
)
for name, coordinate, step, left, right, result in rows:
    # Equivalent continuations may differ at the last mpmath rounding digit.
    displayed_step = mp.mpf(0) if abs(step) < ROUNDING_THRESHOLD else step
    section += (
        f"| {name} | {coordinate} | {mp.nstr(displayed_step, 18)} | "
        f"{mp.nstr(left, 18)} | {mp.nstr(right, 18)} | {result} |\n"
    )
page.write_text(
    text.split("<!-- seams:start -->")[0]
    + "<!-- seams:start -->\n"
    + section
    + "<!-- seams:end -->"
    + text.split("<!-- seams:end -->")[1]
)
