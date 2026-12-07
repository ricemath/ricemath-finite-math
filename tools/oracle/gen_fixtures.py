"""Write the fixtures of tests/fixtures/ and their MANIFEST.

Run from the repository root (needs mpmath and numpy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Routes (PLAN.md design points M8 to M10):

- O: the closed form of each function in mpmath at DPS digits (a root: mpmath root search
  on the stated equation).
- S: a second calculation in mpmath that does not use the closed form (the period-by-period
  sum or recurrence of the cash flows, a residual check of a root, a product check A * X = I
  or the fixed-point check pi * P = pi). The generator fails when O and S do not agree.
- X: numpy.linalg (float64 and float32) for the matrix results. numpy_financial is not
  installed on the generator host, so the time-value functions have no route X.
- The float evaluation of the stable form in numpy (fv, pv, pmt; numpy.linalg for the
  matrices) measures the error of a good float implementation; k is at least 4 times it.
  The naive form ((1 + r)^n - 1) / r must fail the route O check on some rows of fv, pv and
  pmt in each file (the generator fails otherwise).
"""

from __future__ import annotations

import argparse
import functools
import hashlib
import itertools
import math
import os
import random
import sys
from collections.abc import Callable, Iterator, Sequence
from importlib import import_module
from pathlib import Path

# Only oracle generation needs these optional runtime dependencies.
mpmath = import_module("mpmath")
numpy = import_module("numpy")
mpf = mpmath.mpf
NoConvergence = import_module("mpmath.libmp").NoConvergence

# Oracle values include exact integers, binary inputs and arbitrary-precision results.
Number = int | float | mpf | numpy.floating
Args = Sequence[Number]
Values = Number | list[Number]
Matrix = mpmath.matrix
ValueOracle = Callable[[Args, int], Values]
ResidualOracle = Callable[[Args, int, Values], Number]
ScaleOracle = Callable[[Args, int, Values], Values]
Case = tuple[str, int, list[Number]]
Probe = tuple[str, Args, int]
Seen = set[tuple[str, int, tuple[Number, ...]]]

GENERATOR_VERSION = "1.0"
DPS = 80
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
NP = {"f64": numpy.float64, "f32": numpy.float32}
MAXV = {"f64": float(numpy.finfo(numpy.float64).max), "f32": float(numpy.finfo(numpy.float32).max)}
MINV = {"f64": float(numpy.finfo(numpy.float64).tiny),
    "f32": float(numpy.finfo(numpy.float32).tiny)}
NEAR_OVERFLOW = 2.0**20
AGREE = mpf(10) ** -45
COLUMNS = ["function", "case", "when", "args", "o", "scale", "k", "p_tol", "x"]
RULES = [
    (
        "args: the inputs in the order of the spec field `args` (comma-separated; integers are "
        "u32 or usize inputs; the f32 file holds the inputs rounded to float32, written as their "
        "exact value)"
    ),
    "when: end or begin (the `When` input), or '-' (the function has no `when` input)",
    (
        "o: the route O value rounded to the nearest binary64 value, comma-separated for a list "
        "result (row order for a matrix); or err:<Kind>[:<input name>] (the function must return "
        "that error)"
    ),
    (
        "scale: the error scale, one value or one per element of o: the sum over the float inputs "
        "of |input * d o / d input| plus |o| (a matrix result: the componentwise bound named in "
        "its spec)"
    ),
    (
        "route O check: |y - o| <= k * eps * scale for each element; eps = 2^-52 (f64 file) or "
        "2^-23 (f32 file)"
    ),
    (
        "effective_rate p_tol propagates forward rounding through the inverse derivative; none "
        "when the effective rate rounds to -1 and the inverse is outside its domain"
    ),
    "route X check (where x is given): |y - x| <= k * eps * scale + |x - o|",
    (
        "k: a power of two, at least 4 times the largest error of the numpy float "
        "evaluation of the "
        "stable form where the generator has one, and at least the minimum of the function (spec "
        "field `k_min`)"
    ),
    (
        "p_tol: the absolute tolerance of the route P inverse check of effective_rate, fv, pv "
        "and pmt ('-': none); "
        "fv row: pv(rate, nper, pmt, y) = pv input; pv row: fv(rate, nper, pmt, y) = fv input; pmt "
        "row: fv(rate, nper, y, pv) = fv input; p_tol = 4 * k * eps * (scale of the inverse at the "
        "row + scale of the row times |d inverse / d o|); '-' also where that "
        "tolerance is above max / 2^20 "
        "of the type (the inverse is not computable in the type, for example (1 + "
        "rate)^nper underflows)"
    ),
    (
        "rows near overflow or underflow (max(|o|, scale) above max / 2^20 or below 2^20 times the "
        "smallest normal value of the type, |o| below max) are left out; |o| above the largest "
        "finite value of the type gives err:NoValue"
    ),
]


class FixtureError(Exception):
    """An error row: the function must return this error."""


def isf(v: Number) -> bool:
    """Check whether a supported real input is finite."""
    if isinstance(v, mpf):
        return bool(mpmath.isfinite(v))
    return isinstance(v, (int, float)) and math.isfinite(v)


def need_finite(name: str, v: Number) -> None:
    """Reject a non-finite scalar input."""
    if not isf(v):
        msg = f"InvalidInput:{name}"
        raise FixtureError(msg)


def need_rate(name: str, v: Number) -> None:
    """Reject a non-finite rate or a rate at or below minus one."""
    if not isf(v) or v <= -1:
        msg = f"InvalidInput:{name}"
        raise FixtureError(msg)


def need_ge(name: str, v: Number, lo: Number) -> None:
    """Require a finite input at or above its lower bound."""
    if not isf(v) or v < lo:
        msg = f"InvalidInput:{name}"
        raise FixtureError(msg)


def need_gt(name: str, v: Number, lo: Number) -> None:
    """Require a finite input strictly above its lower bound."""
    if not isf(v) or v <= lo:
        msg = f"InvalidInput:{name}"
        raise FixtureError(msg)


def need_values(name: str, vs: Args, least: int = 1) -> None:
    """Require enough finite values for a cash-flow or matrix input."""
    if len(vs) < least or not all(isf(v) for v in vs):
        msg = f"InvalidInput:{name}"
        raise FixtureError(msg)


def M(v: Number) -> Number:
    """Convert an input to an arbitrary-precision real."""
    return mpf(v)


# ---------------------------------------------------------------- time value of money


def tvm_gA(r: Number, n: Number) -> tuple[Number, Number]:
    """Return growth and annuity factors using the stable forms."""
    if r == 0:
        return mpf(1), n
    x = n * mpmath.log1p(r)
    return mpmath.exp(x), mpmath.expm1(x) / r


def o_fv(r: Number, n: Number, pmt: Number, pv: Number, w: int) -> Number:
    """Compute o fv for the oracle."""
    g, A = tvm_gA(r, n)
    return -(pv * g + pmt * (1 + r * w) * A)


def o_pv(r: Number, n: Number, pmt: Number, fv: Number, w: int) -> Number:
    """Compute o pv for the oracle."""
    g, A = tvm_gA(r, n)
    return -(fv + pmt * (1 + r * w) * A) / g


def o_pmt(r: Number, n: Number, pv: Number, fv: Number, w: int) -> Number:
    """Compute o pmt for the oracle."""
    g, A = tvm_gA(r, n)
    return -(fv + pv * g) / ((1 + r * w) * A)


@functools.lru_cache(maxsize=8192)
def sim_balance(r: Number, n: Number, pmt: Number, pv: Number, w: int) -> Number:
    """Period-by-period balance after n periods (route S); fv = -balance."""
    b = pv
    for _ in range(int(n)):
        b = (b + pmt) * (1 + r) if w else b * (1 + r) + pmt
    return b


def check_tvm(r: Number, n: Number, a: Number, b: Number, _w: int, fn: str) -> None:
    """Validate scalar time-value inputs before evaluating route O."""
    need_rate("rate", r)
    need_ge("nper", n, 0)
    if fn == "pmt" and n <= 0:
        msg = "InvalidInput:nper"
        raise FixtureError(msg)
    need_finite({"fv": "pmt", "pv": "pmt", "pmt": "pv"}[fn], a)
    need_finite({"fv": "pv", "pv": "fv", "pmt": "fv"}[fn], b)


def F_fv(args: Args, w: int) -> Number:
    """Compute route O for fv after validating inputs."""
    r, n, pmt, pv = args
    check_tvm(r, n, pmt, pv, w, "fv")
    return o_fv(M(r), M(n), M(pmt), M(pv), w)


def S_fv(args: Args, w: int) -> Number:
    """Compute the independent route S check for fv."""
    r, n, pmt, pv = (M(v) for v in args)
    # Linearity shares the independently simulated unit balances across amounts.
    return -(pv * sim_balance(r, n, 0, 1, w) + pmt * sim_balance(r, n, 1, 0, w))


def F_pv(args: Args, w: int) -> Number:
    """Compute route O for pv after validating inputs."""
    r, n, pmt, fv = args
    check_tvm(r, n, pmt, fv, w, "pv")
    return o_pv(M(r), M(n), M(pmt), M(fv), w)


def S_pv(args: Args, w: int) -> Number:
    """Compute the independent route S check for pv."""
    r, n, pmt, fv = (M(v) for v in args)
    g = sim_balance(r, n, 0, 1, w)
    s1 = sim_balance(r, n, 1, 0, w)
    return -(fv + pmt * s1) / g


def F_pmt(args: Args, w: int) -> Number:
    """Compute route O for pmt after validating inputs."""
    r, n, pv, fv = args
    check_tvm(r, n, pv, fv, w, "pmt")
    return o_pmt(M(r), M(n), M(pv), M(fv), w)


def S_pmt(args: Args, w: int) -> Number:
    """Compute the independent route S check for pmt."""
    r, n, pv, fv = (M(v) for v in args)
    g = sim_balance(r, n, 0, 1, w)
    s1 = sim_balance(r, n, 1, 0, w)
    return -(fv + pv * g) / s1


def np_tvm(fn: str, args: Args, w: int, kind: str, *, naive: bool = False) -> Number:
    """Evaluate the time-value formula in the requested binary type."""
    t = NP[kind]
    with numpy.errstate(all="ignore"):
        r, n, a, b = (t(v) for v in args)
        one, wt = t(1), t(w)
        c = one + r * wt
        if r == 0:
            if fn == "fv":
                return -(b + a * n)
            if fn == "pv":
                return -(b + a * n)
            return -(b + a) / n
        inputs = (r, n, a, b, c, one)
        if naive:
            return _np_tvm_naive(fn, inputs)
        return _np_tvm_stable(fn, inputs)


def _np_tvm_naive(fn: str, inputs: tuple[Number, ...]) -> Number:
    """Evaluate the naive nonzero-rate formula."""
    r, n, a, b, c, one = inputs
    g = (one + r) ** n
    A = (g - one) / r
    if fn == "fv":
        return -(b * g + a * c * A)
    if fn == "pv":
        return -(b + a * c * A) / g
    return -(b + a * g) / (c * A)


def _np_tvm_stable(fn: str, inputs: tuple[Number, ...]) -> Number:
    """Evaluate the stable nonzero-rate formula."""
    r, n, a, b, c, _one = inputs
    x = n * numpy.log1p(r)
    if fn == "fv":
        return -(b * numpy.exp(x) + a * c * (numpy.expm1(x) / r))
    if fn == "pv":
        if x > 0:
            return -(b * numpy.exp(-x)) + a * c * (numpy.expm1(-x) / r)
        return -(b + a * c * (numpy.expm1(x) / r)) / numpy.exp(x)
    if x > 0:
        return -(b * numpy.exp(-x) + a) * r / (c * -numpy.expm1(-x))
    return -(b + a * numpy.exp(x)) * r / (c * numpy.expm1(x))


# ---------------------------------------------------------------- nper and rate


def F_nper(args: Args, w: int) -> Number:
    """Compute route O for nper after validating inputs."""
    r, pmt, pv, fv = args
    need_rate("rate", r)
    need_finite("pmt", pmt)
    need_finite("pv", pv)
    need_finite("fv", fv)
    r, pmt, pv, fv = (M(v) for v in args)
    if r == 0:
        if pmt == 0:
            msg = "NoValue"
            raise FixtureError(msg)
        return -(fv + pv) / pmt
    c = pmt * (1 + r * w)
    den = c + pv * r
    if den == 0:
        msg = "NoValue"
        raise FixtureError(msg)
    q = -r * (fv + pv) / den
    if q <= -1:
        msg = "NoValue"
        raise FixtureError(msg)
    return mpmath.log1p(q) / mpmath.log1p(r)


def S_nper(args: Args, w: int, o: Values) -> Number:
    """Compute the independent route S check for nper."""
    r, pmt, pv, fv = (M(v) for v in args)
    g, A = tvm_gA(r, o)
    res = fv + pv * g + pmt * (1 + r * w) * A
    return abs(res) / (abs(fv) + abs(pv * g) + abs(pmt * (1 + r * w) * A))


def rate_eq(n: Number, pmt: Number, pv: Number, fv: Number, w: int) -> Callable[[Number], Number]:
    """Build the rate residual function."""

    def F(r: Number) -> Number:
        g, A = tvm_gA(r, n)
        return fv + pv * g + pmt * (1 + r * w) * A

    return F


def nearest_root(
    F: Callable[[Number], Number], lo_u: Number = -40, hi_u: Number = 14, points: int = 2400
) -> Number:
    """All sign changes of F(expm1(u)) on a fine u grid, refined; the one with the smallest |r|."""
    us = [mpf(lo_u) + (mpf(hi_u) - lo_u) * i / points for i in range(points + 1)]
    us.append(mpf(0))
    us = sorted(set(us))
    roots = []
    prev = None
    for u in us:
        r = mpmath.expm1(u)
        v = F(r)
        if v == 0:
            roots.append(r)
        elif prev is not None and prev[1] != 0 and (prev[1] < 0) != (v < 0):
            a, b = prev[0], r
            fa = prev[1]
            for _ in range(400):
                m = (a + b) / 2
                fm = F(m)
                if fm == 0 or (b - a) <= abs(m) * mpf(10) ** -(DPS - 5):
                    break
                if (fm < 0) == (fa < 0):
                    a, fa = m, fm
                else:
                    b = m
            roots.append((a + b) / 2)
        prev = (r, v)
    if not roots:
        msg = "NoSolution"
        raise FixtureError(msg)
    return min(roots, key=abs)


def F_rate(args: Args, w: int) -> Number:
    """Compute route O for rate after validating inputs."""
    n, pmt, pv, fv = args
    need_gt("nper", n, 0)
    need_finite("pmt", pmt)
    need_finite("pv", pv)
    need_finite("fv", fv)
    n, pmt, pv, fv = (M(v) for v in args)
    return nearest_root(rate_eq(n, pmt, pv, fv, w))


def S_rate(args: Args, w: int, o: Values) -> Number:
    """Compute the independent route S check for rate."""
    n, pmt, pv, fv = (M(v) for v in args)
    if pmt == pv == fv == 0:
        return mpf(0)
    b = sim_balance(o, n, pmt, pv, w)
    return abs(fv + b) / (abs(fv) + abs(pv) * (1 + abs(o)) ** n + abs(pmt) * n * (1 + abs(o)) ** n)


def scale_rate(args: Args, w: int, o: Values) -> Number:
    """Compute the condition scale for rate."""
    n, pmt, pv, fv = (M(v) for v in args)
    if pmt == pv == fv == 0:
        return abs(o)
    F = rate_eq(n, pmt, pv, fv, w)
    fr = mpmath.diff(F, o)
    s = abs(o)
    g, A = tvm_gA(o, n)
    c = 1 + o * w
    s += abs(n * mpmath.diff(lambda t: rate_eq(t, pmt, pv, fv, w)(o), n) / fr)
    s += abs(pmt * c * A / fr) + abs(pv * g / fr) + abs(fv / fr)
    return s


# ---------------------------------------------------------------- interest and principal parts


def parts(args: Args, w: int) -> tuple[Number, Number]:
    """Compute parts for the oracle."""
    r, per, n, pv, fv = args
    need_rate("rate", r)
    need_gt("nper", n, 0)
    need_finite("pv", pv)
    need_finite("fv", fv)
    if per < 1 or per > n:
        msg = "InvalidInput:per"
        raise FixtureError(msg)
    r, n, pv, fv = M(r), M(n), M(pv), M(fv)
    total = o_pmt(r, n, pv, fv, w)
    if w and per == 1:
        ip = mpf(0)
    else:
        ip = r * o_fv(r, mpf(per - 1), total, pv, w)
        if w:
            ip = ip / (1 + r)
    return total, ip


def F_ipmt(args: Args, w: int) -> Number:
    """Compute route O for ipmt after validating inputs."""
    return parts(args, w)[1]


def F_ppmt(args: Args, w: int) -> Number:
    """Compute route O for ppmt after validating inputs."""
    total, ip = parts(args, w)
    return total - ip


def sim_parts(args: Args, w: int) -> tuple[Number, Number]:
    """Compute sim parts for the oracle."""
    r, per, n, pv, fv = (M(v) for v in args)
    per = int(per)
    total = S_pmt([r, n, pv, fv], w)
    b = pv
    ip = mpf(0)
    cstart = b
    for k in range(1, per + 1):
        if w:
            if k > 1:
                ip = -r * cstart
            cstart = b + total
            b = cstart * (1 + r)
        else:
            ip = -r * b
            b = b * (1 + r) + total
    return total, ip


def S_ipmt(args: Args, w: int) -> Number:
    """Compute the independent route S check for ipmt."""
    return sim_parts(args, w)[1]


def S_ppmt(args: Args, w: int) -> Number:
    """Compute the independent route S check for ppmt."""
    total, ip = sim_parts(args, w)
    return total - ip


# ---------------------------------------------------------------- cash flows


def F_npv(args: Args, _w: int) -> Number:
    """Compute route O for npv after validating inputs."""
    r, vs = args[0], args[1:]
    need_rate("rate", r)
    need_values("values", vs)
    r = M(r)
    return mpmath.fsum(M(v) / (1 + r) ** t for t, v in enumerate(vs))


def S_npv(args: Args, _w: int) -> Number:
    """Compute the independent route S check for npv."""
    r, vs = M(args[0]), [M(v) for v in args[1:]]
    acc = mpf(0)
    d = 1 / (1 + r)
    for v in reversed(vs):
        acc = acc * d + v
    return acc


def scale_npv(args: Args, _w: int, o: Values) -> Number:
    """Compute the condition scale for npv."""
    r, vs = M(args[0]), [M(v) for v in args[1:]]
    s = abs(o) + mpmath.fsum(abs(v / (1 + r) ** t) for t, v in enumerate(vs))
    s += abs(r * mpmath.fsum(-t * v / (1 + r) ** (t + 1) for t, v in enumerate(vs)))
    return s


def npv_eq(vs: Args) -> Callable[[Number], Number]:
    """Build the discounted cash-flow residual function."""
    return lambda r: mpmath.fsum(v / (1 + r) ** t for t, v in enumerate(vs))


def F_irr(args: Args, _w: int) -> Number:
    """Compute route O for irr after validating inputs."""
    need_values("values", args, 2)
    vs = [M(v) for v in args]
    if all(v >= 0 for v in vs) or all(v <= 0 for v in vs):
        msg = "NoSolution"
        raise FixtureError(msg)
    F = npv_eq(vs)
    while vs and vs[-1] == 0:
        vs = vs[:-1]
    try:
        roots = mpmath.polyroots(vs, maxsteps=400, extraprec=400)
    except NoConvergence:
        return nearest_root(F)
    cands = []
    for root in roots:
        g = mpmath.mpc(root)
        if abs(g.imag) > mpf(10) ** -40 or g.real <= 0:
            continue
        r = g.real - 1
        d = abs(r) * mpf(10) ** -20 + mpf(10) ** -30
        if (F(r - d) < 0) != (F(r + d) < 0):
            cands.append(r)
    if not cands:
        msg = "NoSolution"
        raise FixtureError(msg)
    return min(cands, key=abs)


def S_irr(args: Args, _w: int, o: Values) -> Number:
    """Compute the independent route S check for irr."""
    vs = [M(v) for v in args]
    acc = mpf(0)
    d = 1 / (1 + o)
    for v in reversed(vs):
        acc = acc * d + v
    return abs(acc) / mpmath.fsum(abs(v / (1 + o) ** t) for t, v in enumerate(vs))


def scale_irr(args: Args, _w: int, o: Values) -> Number:
    """Compute the condition scale for irr."""
    vs = [M(v) for v in args]
    fr = mpmath.fsum(-t * v / (1 + o) ** (t + 1) for t, v in enumerate(vs))
    return abs(o) + mpmath.fsum(abs(v / (1 + o) ** t) for t, v in enumerate(vs)) / abs(fr)


def F_mirr(args: Args, _w: int) -> Number:
    """Compute route O for mirr after validating inputs."""
    fr, rr, vs = args[0], args[1], args[2:]
    need_values("values", vs, 2)
    need_rate("finance_rate", fr)
    need_rate("reinvest_rate", rr)
    vs = [M(v) for v in vs]
    fr, rr = M(fr), M(rr)
    if not (any(v > 0 for v in vs) and any(v < 0 for v in vs)):
        msg = "NoSolution"
        raise FixtureError(msg)
    n = len(vs)
    numer = abs(mpmath.fsum(v / (1 + rr) ** t for t, v in enumerate(vs) if v > 0))
    denom = abs(mpmath.fsum(v / (1 + fr) ** t for t, v in enumerate(vs) if v < 0))
    return (numer / denom) ** (mpf(1) / (n - 1)) * (1 + rr) - 1


def S_mirr(args: Args, _w: int) -> Number:
    """Compute the independent route S check for mirr."""
    fr, rr = M(args[0]), M(args[1])
    vs = [M(v) for v in args[2:]]
    n = len(vs)
    fvpos = mpf(0)
    for v in vs:
        positive = 0
        if v > 0:
            positive = v
        fvpos = fvpos * (1 + rr) + (positive)
    pvneg = mpf(0)
    for v in reversed(vs):
        negative = 0
        if v < 0:
            negative = v
        pvneg = pvneg / (1 + fr) + (negative)
    return mpmath.root(fvpos / abs(pvneg), n - 1) - 1


# ---------------------------------------------------------------- interest


def F_simple_interest(args: Args, _w: int) -> Number:
    """Compute route O for simple_interest after validating inputs."""
    p, r, t = args
    need_finite("principal", p)
    need_finite("rate", r)
    need_ge("time", t, 0)
    return M(p) * M(r) * M(t)


def S_simple_interest(args: Args, _w: int) -> Number:
    """Compute the independent route S check for simple_interest."""
    p, r, t = (M(v) for v in args)
    return p * (1 + r * t) - p


def F_compound_amount(args: Args, _w: int) -> Number:
    """Compute route O for compound_amount after validating inputs."""
    p, j, m, t = args
    need_finite("principal", p)
    if m < 1:
        msg = "InvalidInput:periods_per_year"
        raise FixtureError(msg)
    need_rate("annual_rate", j / m if isf(j) else j)
    need_ge("years", t, 0)
    p, j, t = M(p), M(j), M(t)
    return p * mpmath.exp(m * t * mpmath.log1p(j / m))


def S_compound_amount(args: Args, _w: int) -> Number:
    """Compute the independent route S check for compound_amount."""
    p, j, m, t = args
    with mpmath.workdps(DPS + 40):
        return M(p) * (1 + M(j) / m) ** round(m * t)


def F_continuous_amount(args: Args, _w: int) -> Number:
    """Compute route O for continuous_amount after validating inputs."""
    p, j, t = args
    need_finite("principal", p)
    need_finite("annual_rate", j)
    need_ge("years", t, 0)
    return M(p) * mpmath.exp(M(j) * M(t))


def S_continuous_amount(args: Args, _w: int) -> Number:
    """Compute the independent route S check for continuous_amount."""
    p, j, t = (M(v) for v in args)
    with mpmath.workdps(DPS + 60):
        x, term, tot, k = j * t, mpf(1), mpf(0), 0
        while abs(term) > mpf(10) ** -(DPS + 40) * (1 + abs(tot)):
            tot += term
            k += 1
            term = term * x / k
        return p * tot


def F_effective_rate(args: Args, _w: int) -> Number:
    """Compute route O for effective_rate after validating inputs."""
    j, m = args
    if m < 1:
        msg = "InvalidInput:periods_per_year"
        raise FixtureError(msg)
    need_rate("nominal_rate", j / m if isf(j) else j)
    return mpmath.expm1(m * mpmath.log1p(M(j) / m))


def S_effective_rate(args: Args, _w: int) -> Number:
    """Compute the independent route S check for effective_rate."""
    j, m = args
    with mpmath.workdps(DPS + 60):
        return (1 + M(j) / m) ** int(m) - 1


def F_nominal_rate(args: Args, _w: int) -> Number:
    """Compute route O for nominal_rate after validating inputs."""
    i, m = args
    if m < 1:
        msg = "InvalidInput:periods_per_year"
        raise FixtureError(msg)
    need_rate("effective_rate", i)
    return m * mpmath.expm1(mpmath.log1p(M(i)) / m)


def S_nominal_rate(args: Args, _w: int) -> Number:
    """Compute the independent route S check for nominal_rate."""
    i, m = args
    with mpmath.workdps(DPS + 60):
        return m * (mpmath.root(1 + M(i), int(m)) - 1)


def F_time_to_multiple(args: Args, _w: int) -> Number:
    """Compute route O for time_to_multiple after validating inputs."""
    r, mult = args
    need_rate("rate", r)
    need_gt("multiple", mult, 0)
    if r == 0:
        msg = "NoValue"
        raise FixtureError(msg)
    return mpmath.log(M(mult)) / mpmath.log1p(M(r))


def S_time_to_multiple(args: Args, _w: int, o: Values) -> Number:
    """Compute the independent route S check for time_to_multiple."""
    r, mult = M(args[0]), M(args[1])
    return abs((1 + r) ** o - mult) / mult


# ---------------------------------------------------------------- annuities


def F_annuity_pv(args: Args, w: int) -> Number:
    """Compute route O for annuity_pv after validating inputs."""
    r, n, p = args
    need_rate("rate", r)
    need_ge("nper", n, 0)
    need_finite("payment", p)
    r, n, p = M(r), M(n), M(p)
    if r == 0:
        return p * n
    return p * (1 + r * w) * -mpmath.expm1(-n * mpmath.log1p(r)) / r


def S_annuity_pv(args: Args, w: int) -> Number:
    """Compute the independent route S check for annuity_pv."""
    r, n, p = (M(v) for v in args)
    return mpmath.fsum(p * (1 + r) ** (-(t - w)) for t in range(1, int(n) + 1))


def F_annuity_fv(args: Args, w: int) -> Number:
    """Compute route O for annuity_fv after validating inputs."""
    r, n, p = args
    need_rate("rate", r)
    need_ge("nper", n, 0)
    need_finite("payment", p)
    r, n, p = M(r), M(n), M(p)
    if r == 0:
        return p * n
    return p * (1 + r * w) * mpmath.expm1(n * mpmath.log1p(r)) / r


def S_annuity_fv(args: Args, w: int) -> Number:
    """Compute the independent route S check for annuity_fv."""
    r, n, p = (M(v) for v in args)
    return mpmath.fsum(p * (1 + r) ** (n - t + w) for t in range(1, int(n) + 1))


def F_growing_annuity_pv(args: Args, _w: int) -> Number:
    """Compute route O for growing_annuity_pv after validating inputs."""
    r, g, n, p = args
    need_rate("rate", r)
    need_rate("growth", g)
    need_ge("nper", n, 0)
    need_finite("payment", p)
    r, g, n, p = (M(v) for v in args)
    if r == g:
        return p * n / (1 + r)
    d = mpmath.log1p((g - r) / (1 + r))
    return p * -mpmath.expm1(n * d) / (r - g)


def S_growing_annuity_pv(args: Args, _w: int) -> Number:
    """Compute the independent route S check for growing_annuity_pv."""
    r, g, n, p = (M(v) for v in args)
    return mpmath.fsum(p * (1 + g) ** (t - 1) / (1 + r) ** t for t in range(1, int(n) + 1))


def F_perpetuity(args: Args, w: int) -> Number:
    """Compute route O for perpetuity after validating inputs."""
    r, p = args
    need_rate("rate", r)
    need_finite("payment", p)
    if r <= 0:
        msg = "NoValue"
        raise FixtureError(msg)
    r, p = M(r), M(p)
    return p * (1 + r * w) / r


def S_perpetuity(args: Args, w: int) -> Number:
    """Compute the independent route S check for perpetuity."""
    r, p = M(args[0]), M(args[1])
    return mpmath.nsum(lambda t: p * (1 + r) ** (-(t - w)), [1, mpmath.inf])


def F_growing_perpetuity(args: Args, _w: int) -> Number:
    """Compute route O for growing_perpetuity after validating inputs."""
    r, g, p = args
    need_rate("rate", r)
    need_rate("growth", g)
    need_finite("payment", p)
    if r <= g:
        msg = "NoValue"
        raise FixtureError(msg)
    return M(p) / (M(r) - M(g))


def S_growing_perpetuity(args: Args, _w: int) -> Number:
    """Compute the independent route S check for growing_perpetuity."""
    r, g, p = (M(v) for v in args)
    return mpmath.nsum(lambda t: p * (1 + g) ** (t - 1) / (1 + r) ** t, [1, mpmath.inf])


def F_sinking_fund_payment(args: Args, w: int) -> Number:
    """Compute route O for sinking_fund_payment after validating inputs."""
    r, n, f = args
    need_rate("rate", r)
    need_gt("nper", n, 0)
    need_finite("future_value", f)
    r, n, f = M(r), M(n), M(f)
    if r == 0:
        return f / n
    return f * r / ((1 + r * w) * mpmath.expm1(n * mpmath.log1p(r)))


def S_sinking_fund_payment(args: Args, w: int) -> Number:
    """Compute the independent route S check for sinking_fund_payment."""
    r, n, f = (M(v) for v in args)
    return f / -sim_balance(r, n, -1, 0, w)


# ---------------------------------------------------------------- amortization


def loan_check(r: Number, n: Number, p: Number) -> None:
    """Validate a loan rate, period count and principal."""
    need_rate("rate", r)
    if n < 1:
        msg = "InvalidInput:nper"
        raise FixtureError(msg)
    need_finite("principal", p)


def loan_pay(r: Number, n: Number, p: Number) -> Number:
    """Compute the stable ordinary loan payment."""
    if r == 0:
        return p / n
    return p * r / -mpmath.expm1(-n * mpmath.log1p(r))


def loan_balance(r: Number, n: Number, p: Number, k: Number) -> Number:
    """Compute the stable loan balance after a given payment."""
    if r == 0:
        return p * (n - k) / n
    l_ = mpmath.log1p(r)
    return p * mpmath.exp(k * l_) * mpmath.expm1((n - k) * l_) / mpmath.expm1(n * l_)


def F_schedule(args: Args, _w: int) -> list[Number]:
    """Compute route O for schedule after validating inputs."""
    r, n, p, k = args
    loan_check(r, n, p)
    r, p = M(r), M(p)
    pay = loan_pay(r, n, p)
    prev = loan_balance(r, n, p, k - 1)
    bal = loan_balance(r, n, p, k) if k < n else mpf(0)
    interest = r * prev
    if k == n:
        pay = prev + interest
    return [pay, interest, pay - interest, bal]


def S_schedule(args: Args, _w: int) -> list[Number]:
    """Compute the independent route S check for schedule."""
    r, n, p, k = args
    r, p = M(r), M(p)
    pay = S_pmt([r, n, p, 0], 0) * -1
    b = p
    interest = mpf(0)
    for j in range(1, int(k) + 1):
        interest = r * b
        if j == n:
            pay = b + interest
        nb = b + interest - pay
        b = nb
    return [pay, interest, pay - interest, b]


def scale_loan(args: Args, _w: int, _o: Values) -> Number:
    """Compute the condition scale for loan."""
    r, n, p = M(args[0]), args[1], M(args[2])
    return abs(p) + abs(loan_pay(r, n, p))


def k_loan(args: Args, kmin: Number) -> Number:
    """Bound loan rounding error using its growth exponent."""
    r, n = args[0], args[1]
    x = abs(n * math.log1p(r)) if r > -1 else 0
    return max(kmin, 4 * (8 + 2 * x))


def F_balance_after(args: Args, _w: int) -> Number:
    """Compute route O for balance_after after validating inputs."""
    r, n, p, k = args
    loan_check(r, n, p)
    if k > n:
        msg = "InvalidInput:k"
        raise FixtureError(msg)
    return loan_balance(M(r), n, M(p), k) if k < n else mpf(0)


def S_balance_after(args: Args, w: int) -> Number:
    """Compute the independent route S check for balance_after."""
    _r, _n, p, k = args
    if k == 0:
        return M(p)
    return S_schedule(args, w)[3]


def F_total_interest(args: Args, _w: int) -> Number:
    """Compute route O for total_interest after validating inputs."""
    r, n, p = args
    loan_check(r, n, p)
    return n * loan_pay(M(r), n, M(p)) - M(p)


def S_total_interest(args: Args, _w: int) -> Number:
    """Compute the independent route S check for total_interest."""
    r, n, p = args
    return sum_interest(r, n, p)


def scale_total_interest(args: Args, _w: int, _o: Values) -> Number:
    """Compute the condition scale for total_interest."""
    r, n, p = M(args[0]), args[1], M(args[2])
    return abs(p) + n * abs(loan_pay(r, n, p))


def sum_interest(r: Number, n: Number, p: Number) -> Number:
    """Accumulate loan interest period by period for route S."""
    r, p = M(r), M(p)
    pay = -S_pmt([r, n, p, 0], 0)
    b, tot = p, mpf(0)
    for _j in range(1, n + 1):
        i = r * b
        tot += i
        b = b + i - pay
    return tot


def F_total_paid(args: Args, _w: int) -> Number:
    """Compute route O for total_paid after validating inputs."""
    r, n, p = args
    loan_check(r, n, p)
    return n * loan_pay(M(r), n, M(p))


def S_total_paid(args: Args, _w: int) -> Number:
    """Compute the independent route S check for total_paid."""
    r, n, p = args
    return sum_interest(r, n, p) + M(p)


# ---------------------------------------------------------------- depreciation


def dep_check(c: Number, s: Number, life: int, period: int | None = None) -> None:
    """Validate depreciation cost, salvage, life and period."""
    need_gt("cost", c, 0)
    need_ge("salvage", s, 0)
    if s > c:
        msg = "InvalidInput:salvage"
        raise FixtureError(msg)
    if life < 1:
        msg = "InvalidInput:life"
        raise FixtureError(msg)
    if period is not None and (period < 1 or period > life):
        msg = "InvalidInput:period"
        raise FixtureError(msg)


def F_straight_line(args: Args, _w: int) -> Number:
    """Compute route O for straight_line after validating inputs."""
    c, s, life = args
    dep_check(c, s, life)
    return (M(c) - M(s)) / life


def S_straight_line(args: Args, _w: int) -> Number:
    """Compute the independent route S check for straight_line."""
    c, s, life = args
    return M(c) / life - M(s) / life


def F_declining_balance(args: Args, _w: int) -> Number:
    """Compute route O for declining_balance after validating inputs."""
    c, s, life, k = args
    dep_check(c, s, life, k)
    c, s = M(c), M(s)
    if s == 0:
        return c if k == 1 else mpf(0)
    q = mpmath.log(s / c) / life
    return c * mpmath.exp((k - 1) * q) * -mpmath.expm1(q)


def S_declining_balance(args: Args, _w: int) -> Number:
    """Compute the independent route S check for declining_balance."""
    c, s, life, k = args
    c, s = M(c), M(s)
    d = 1 - mpmath.root(s / c, int(life)) if s > 0 else mpf(1)
    book = c
    for _ in range(int(k) - 1):
        book = book - book * d
    return book * d


def ddb_closed(c: Number, s: Number, life: int, k: Number) -> Number | None:
    """Evaluate double-declining depreciation with a salvage cap."""
    rate = mpf(2) / life
    j = 1
    while True:
        book = c * (1 - rate) ** (j - 1) if j > 1 else c
        dep = rate * book
        if dep >= book - s:
            capped = max(book - s, mpf(0))
            return capped if j == k else mpf(0) if j < k else None
        if j == k:
            return dep
        j += 1


def F_double_declining_balance(args: Args, _w: int) -> Number:
    """Compute route O for double_declining_balance after validating inputs."""
    c, s, life, k = args
    dep_check(c, s, life, k)
    return ddb_closed(M(c), M(s), life, k)


def S_double_declining_balance(args: Args, _w: int) -> Number:
    """Compute the independent route S check for double_declining_balance."""
    c, s, life, k = args
    book, s = M(c), M(s)
    dep = mpf(0)
    for _ in range(int(k)):
        dep = min(book * 2 / life, max(book - s, mpf(0)))
        book -= dep
    return dep


def F_sum_of_years_digits(args: Args, _w: int) -> Number:
    """Compute route O for sum_of_years_digits after validating inputs."""
    c, s, life, k = args
    dep_check(c, s, life, k)
    return (M(c) - M(s)) * (life - k + 1) * 2 / (life * (life + 1))


def S_sum_of_years_digits(args: Args, _w: int) -> Number:
    """Compute the independent route S check for sum_of_years_digits."""
    c, s, life, k = args
    return (M(c) - M(s)) * (life - k + 1) / sum(range(1, int(life) + 1))


# ---------------------------------------------------------------- matrices


def mat(vals: Args, r: int, c: int) -> Matrix:
    """Build an arbitrary-precision matrix from row-major inputs."""
    return mpmath.matrix([[M(vals[i * c + j]) for j in range(c)] for i in range(r)])


def flat(A: Matrix) -> list[Number]:
    """Flatten an arbitrary-precision matrix in row-major order."""
    return [A[i, j] for i in range(A.rows) for j in range(A.cols)]


def absm(A: Matrix) -> Matrix:
    """Take the absolute value of each matrix entry."""
    return mpmath.matrix([[abs(A[i, j]) for j in range(A.cols)] for i in range(A.rows)])


def dims_ok(name: str, v: Number) -> None:
    """Require a positive integer matrix dimension."""
    if not isinstance(v, int) or v < 1:
        msg = f"InvalidInput:{name}"
        raise FixtureError(msg)


def need_len(name: str, vals: Args, n: int) -> None:
    """Require the exact number of finite matrix entries."""
    if len(vals) != n:
        msg = f"LengthMismatch:{name}"
        raise FixtureError(msg)
    need_values(name, vals)


def singular(A: Matrix) -> bool:
    """Check exact singularity using the Laplace determinant."""
    return laplace(A) == 0


def F_add(args: Args, _w: int) -> list[Number]:
    """Compute route O for add after validating inputs."""
    r, c = int(args[0]), int(args[1])
    dims_ok("rows", r)
    dims_ok("cols", c)
    rest = args[2:]
    need_len("a", rest[: r * c], r * c)
    need_len("b", rest[r * c:], r * c)
    return flat(mat(rest[: r * c], r, c) + mat(rest[r * c:], r, c))


def S_add(args: Args, _w: int) -> list[Number]:
    """Compute the independent route S check for add."""
    r, c = int(args[0]), int(args[1])
    a, b = args[2: 2 + r * c], args[2 + r * c:]
    return [M(b[i]) + M(a[i]) for i in range(r * c)]


def scale_add(args: Args, _w: int, _o: Values) -> list[Number]:
    """Compute the condition scale for add."""
    r, c = int(args[0]), int(args[1])
    a, b = args[2: 2 + r * c], args[2 + r * c:]
    return [abs(M(a[i])) + abs(M(b[i])) for i in range(r * c)]


def F_multiply(args: Args, _w: int) -> list[Number]:
    """Compute route O for multiply after validating inputs."""
    m, k, p = (int(v) for v in args[:3])
    for nm, v in (("m", m), ("k", k), ("p", p)):
        dims_ok(nm, v)
    rest = args[3:]
    need_len("a", rest[: m * k], m * k)
    need_len("b", rest[m * k:], k * p)
    return flat(mat(rest[: m * k], m, k) * mat(rest[m * k:], k, p))


def S_multiply(args: Args, _w: int) -> list[Number]:
    """Compute the independent route S check for multiply."""
    m, k, p = (int(v) for v in args[:3])
    a, b = args[3: 3 + m * k], args[3 + m * k:]
    return [
        mpmath.fsum(M(a[i * k + inner]) * M(b[inner * p + j]) for inner in range(k))
        for i in range(m)
        for j in range(p)
    ]


def scale_multiply(args: Args, _w: int, _o: Values) -> list[Number]:
    """Compute the condition scale for multiply."""
    m, k, p = (int(v) for v in args[:3])
    a, b = args[3: 3 + m * k], args[3 + m * k:]
    return flat(absm(mat(a, m, k)) * absm(mat(b, k, p)))


def mpow_sq(A: Matrix, e: int) -> Matrix:
    """Raise a matrix to an integer power by repeated squaring."""
    n = A.rows
    R = mpmath.eye(n)
    B = A
    while e:
        if e & 1:
            R = R * B
        B = B * B
        e >>= 1
    return R


def F_power(args: Args, _w: int) -> list[Number]:
    """Compute route O for power after validating inputs."""
    n, e = int(args[0]), args[1]
    dims_ok("n", n)
    need_len("a", args[2:], n * n)
    return flat(mpow_sq(mat(args[2:], n, n), int(e)))


def S_power(args: Args, _w: int) -> list[Number]:
    """Compute the independent route S check for power."""
    n, e = int(args[0]), int(args[1])
    A = mat(args[2:], n, n)
    R = mpmath.eye(n)
    for _ in range(e):
        R = R * A
    return flat(R)


def scale_power(args: Args, _w: int, _o: Values) -> list[Number]:
    """Compute the condition scale for power."""
    n, e = int(args[0]), int(args[1])
    return flat(mpow_sq(absm(mat(args[2:], n, n)), e))


def F_determinant(args: Args, _w: int) -> Number:
    """Compute route O for determinant after validating inputs."""
    n = int(args[0])
    dims_ok("n", n)
    need_len("a", args[1:], n * n)
    return laplace(mat(args[1:], n, n))


def laplace(A: Matrix) -> Number:
    """Evaluate a determinant by its Laplace expansion."""
    n = A.rows
    if n == 1:
        return A[0, 0]
    tot = mpf(0)
    for j in range(n):
        minor = mpmath.matrix([[A[i, col] for col in range(n) if col != j] for i in range(1, n)])
        tot += (-1) ** j * A[0, j] * laplace(minor)
    return tot


def S_determinant(args: Args, _w: int) -> Number:
    """Compute the independent route S check for determinant."""
    n = int(args[0])
    return mpmath.det(mat(args[1:], n, n))


def scale_determinant(args: Args, _w: int, _o: Values) -> Number:
    """Compute the condition scale for determinant."""
    n = int(args[0])
    A = mat(args[1:], n, n)
    h = mpf(1)
    for i in range(n):
        h *= mpmath.sqrt(mpmath.fsum(A[i, j] ** 2 for j in range(n)))
    return h


def F_solve(args: Args, _w: int) -> list[Number]:
    """Compute route O for solve after validating inputs."""
    n = int(args[0])
    dims_ok("n", n)
    need_len("a", args[1: 1 + n * n], n * n)
    need_len("b", args[1 + n * n:], n)
    A = mat(args[1: 1 + n * n], n, n)
    if singular(A):
        msg = "Singular"
        raise FixtureError(msg)
    return list(mpmath.lu_solve(A, mpmath.matrix([M(v) for v in args[1 + n * n:]])))


def S_solve(args: Args, _w: int, o: Values) -> Number:
    """Compute the independent route S check for solve."""
    n = int(args[0])
    A = mat(args[1: 1 + n * n], n, n)
    b = mpmath.matrix([M(v) for v in args[1 + n * n:]])
    res = A * mpmath.matrix(o) - b
    return max(abs(v) for v in res) / (1 + max(abs(v) for v in b))


def scale_solve(args: Args, _w: int, o: Values) -> list[Number]:
    """Compute the condition scale for solve."""
    n = int(args[0])
    A = mat(args[1: 1 + n * n], n, n)
    b = mpmath.matrix([abs(M(v)) for v in args[1 + n * n:]])
    x = mpmath.matrix([abs(v) for v in o])
    return list(absm(A ** -1) * (absm(A) * x + b))


def F_inverse(args: Args, _w: int) -> list[Number]:
    """Compute route O for inverse after validating inputs."""
    n = int(args[0])
    dims_ok("n", n)
    need_len("a", args[1:], n * n)
    A = mat(args[1:], n, n)
    if singular(A):
        msg = "Singular"
        raise FixtureError(msg)
    return flat(A ** -1)


def S_inverse(args: Args, _w: int, o: Values) -> Number:
    """Compute the independent route S check for inverse."""
    n = int(args[0])
    A = mat(args[1:], n, n)
    X = mpmath.matrix([[o[i * n + j] for j in range(n)] for i in range(n)])
    E = A * X - mpmath.eye(n)
    return max(abs(v) for v in flat(E))


def scale_inverse(args: Args, _w: int, _o: Values) -> list[Number]:
    """Compute the condition scale for inverse."""
    n = int(args[0])
    A = mat(args[1:], n, n)
    Ai = absm(A ** -1)
    return flat(Ai * absm(A) * Ai)


# ---------------------------------------------------------------- Markov chains


def F_is_row_stochastic(args: Args, _w: int) -> Number:
    """Compute route O for is_row_stochastic after validating inputs."""
    n, tol = int(args[0]), args[1]
    dims_ok("n", n)
    need_ge("tol", tol, 0)
    need_len("p", args[2:], n * n)
    P = mat(args[2:], n, n)
    ok = all(P[i, j] >= 0 for i in range(n) for j in range(n))
    ok = ok and all(abs(mpmath.fsum(P[i, j] for j in range(n)) - 1) <= M(tol) for i in range(n))
    return mpf(1) if ok else mpf(0)


def S_is_row_stochastic(args: Args, _w: int) -> Number:
    """Compute the independent route S check for is_row_stochastic."""
    n, tol = int(args[0]), M(args[1])
    vals = [M(v) for v in args[2:]]
    for i in range(n):
        row = vals[i * n:(i + 1) * n]
        if min(row) < 0 or abs(sum(row) - 1) > tol:
            return mpf(0)
    return mpf(1)


def F_distribution_after(args: Args, _w: int) -> list[Number]:
    """Compute route O for distribution_after after validating inputs."""
    n, steps = int(args[0]), args[1]
    dims_ok("n", n)
    need_len("p", args[2: 2 + n * n], n * n)
    need_len("start", args[2 + n * n:], n)
    P = mat(args[2: 2 + n * n], n, n)
    s = mat(args[2 + n * n:], 1, n)
    return flat(s * mpow_sq(P, int(steps)))


def S_distribution_after(args: Args, _w: int) -> list[Number]:
    """Compute the independent route S check for distribution_after."""
    n, steps = int(args[0]), int(args[1])
    P = mat(args[2: 2 + n * n], n, n)
    s = mat(args[2 + n * n:], 1, n)
    for _ in range(steps):
        s = s * P
    return flat(s)


def scale_distribution_after(args: Args, _w: int, _o: Values) -> list[Number]:
    """Compute the condition scale for distribution_after."""
    n, steps = int(args[0]), int(args[1])
    P = absm(mat(args[2: 2 + n * n], n, n))
    s = absm(mat(args[2 + n * n:], 1, n))
    return flat(s * mpow_sq(P, steps))


def stationary_system(n: int, P: Matrix) -> tuple[Matrix, Matrix]:
    """Build the normalized stationary-distribution linear system."""
    A = P.T - mpmath.eye(n)
    for j in range(n):
        A[n - 1, j] = 1
    b = mpmath.matrix([0] * (n - 1) + [1])
    return A, b


def F_stationary_distribution(args: Args, _w: int) -> list[Number]:
    """Compute route O for stationary_distribution after validating inputs."""
    n = int(args[0])
    dims_ok("n", n)
    need_len("p", args[1:], n * n)
    A, b = stationary_system(n, mat(args[1:], n, n))
    if singular(A):
        msg = "Singular"
        raise FixtureError(msg)
    return list(mpmath.lu_solve(A, b))


def S_stationary_distribution(args: Args, _w: int, o: Values) -> Number:
    """Compute the independent route S check for stationary_distribution."""
    n = int(args[0])
    P = mat(args[1:], n, n)
    pi = mpmath.matrix([list(o)])
    d = flat(pi * P - pi)[: n - 1]
    return max([abs(v) for v in d] + [abs(mpmath.fsum(o) - 1)])


def scale_stationary_distribution(args: Args, _w: int, o: Values) -> list[Number]:
    """Compute the condition scale for stationary_distribution."""
    n = int(args[0])
    A, b = stationary_system(n, mat(args[1:], n, n))
    x = mpmath.matrix([abs(v) for v in o])
    return list(absm(A ** -1) * (absm(A) * x + absm(b)))


def absorbing_q(args: Args, t: int) -> Matrix:
    """Build the transient-state matrix after validating its dimension."""
    dims_ok("t", t)
    return mat(args, t, t)


def F_fundamental_matrix(args: Args, _w: int) -> list[Number]:
    """Compute route O for fundamental_matrix after validating inputs."""
    t = int(args[0])
    dims_ok("t", t)
    need_len("q", args[1:], t * t)
    A = mpmath.eye(t) - mat(args[1:], t, t)
    if singular(A):
        msg = "Singular"
        raise FixtureError(msg)
    return flat(A ** -1)


def S_fundamental_matrix(args: Args, _w: int, o: Values) -> Number:
    """Compute the independent route S check for fundamental_matrix."""
    t = int(args[0])
    A = mpmath.eye(t) - mat(args[1:], t, t)
    X = mpmath.matrix([[o[i * t + j] for j in range(t)] for i in range(t)])
    return max(abs(v) for v in flat(A * X - mpmath.eye(t)))


def iq_abs(t: int, q: Args) -> Matrix:
    """Build the componentwise bound for the absorbing-chain system."""
    return mpmath.eye(t) + absm(mat(q, t, t))


def scale_fundamental_matrix(args: Args, _w: int, _o: Values) -> list[Number]:
    """Compute the condition scale for fundamental_matrix."""
    t = int(args[0])
    A = mpmath.eye(t) - mat(args[1:], t, t)
    Ni = absm(A ** -1)
    return flat(Ni * iq_abs(t, args[1:]) * Ni)


def F_expected_steps(args: Args, _w: int) -> list[Number]:
    """Compute route O for expected_steps after validating inputs."""
    t = int(args[0])
    dims_ok("t", t)
    need_len("q", args[1:], t * t)
    A = mpmath.eye(t) - mat(args[1:], t, t)
    if singular(A):
        msg = "Singular"
        raise FixtureError(msg)
    return list(A ** -1 * mpmath.matrix([1] * t))


def S_expected_steps(args: Args, _w: int, o: Values) -> Number:
    """Compute the independent route S check for expected_steps."""
    t = int(args[0])
    A = mpmath.eye(t) - mat(args[1:], t, t)
    return max(abs(v) for v in (A * mpmath.matrix(o) - mpmath.matrix([1] * t)))


def scale_expected_steps(args: Args, _w: int, o: Values) -> list[Number]:
    """Compute the condition scale for expected_steps."""
    t = int(args[0])
    A = mpmath.eye(t) - mat(args[1:], t, t)
    x = mpmath.matrix([abs(v) for v in o])
    return list(absm(A ** -1) * (iq_abs(t, args[1:]) * x + mpmath.matrix([1] * t)))


def F_absorption_probabilities(args: Args, _w: int) -> list[Number]:
    """Compute route O for absorption_probabilities after validating inputs."""
    t, a = int(args[0]), int(args[1])
    dims_ok("t", t)
    dims_ok("a", a)
    need_len("q", args[2: 2 + t * t], t * t)
    need_len("r", args[2 + t * t:], t * a)
    A = mpmath.eye(t) - mat(args[2: 2 + t * t], t, t)
    if singular(A):
        msg = "Singular"
        raise FixtureError(msg)
    return flat(A ** -1 * mat(args[2 + t * t:], t, a))


def S_absorption_probabilities(args: Args, _w: int, o: Values) -> Number:
    """Compute the independent route S check for absorption_probabilities."""
    t, a = int(args[0]), int(args[1])
    A = mpmath.eye(t) - mat(args[2: 2 + t * t], t, t)
    R = mat(args[2 + t * t:], t, a)
    B = mpmath.matrix([[o[i * a + j] for j in range(a)] for i in range(t)])
    return max(abs(v) for v in flat(A * B - R))


def scale_absorption_probabilities(args: Args, _w: int, o: Values) -> list[Number]:
    """Compute the condition scale for absorption_probabilities."""
    t, a = int(args[0]), int(args[1])
    A = mpmath.eye(t) - mat(args[2: 2 + t * t], t, t)
    R = absm(mat(args[2 + t * t:], t, a))
    B = mpmath.matrix([[abs(o[i * a + j]) for j in range(a)] for i in range(t)])
    return flat(absm(A ** -1) * (iq_abs(t, args[2: 2 + t * t]) * B + R))


# ---------------------------------------------------------------- numpy references (route X)


def np_matrix(fn: str, args: Args, kind: str) -> list[Number] | None:
    """Evaluate a matrix reference with NumPy."""
    with numpy.errstate(all="ignore"):
        if fn in ("add", "multiply", "power"):
            return _np_products(fn, args, kind)
        if fn in ("determinant", "solve", "inverse"):
            return _np_linsys(fn, args, kind)
        return _np_chains(fn, args, kind)


def _np_chains(fn: str, args: Args, kind: str) -> list[Number] | None:
    """Evaluate a NumPy Markov-chain reference."""
    t = NP[kind]
    if fn == "distribution_after":
        n, steps = int(args[0]), int(args[1])
        p = numpy.array(args[2: 2 + n * n], dtype=t).reshape(n, n)
        s = numpy.array(args[2 + n * n:], dtype=t)
        return list(s @ numpy.linalg.matrix_power(p, steps))
    if fn == "stationary_distribution":
        n = int(args[0])
        p = numpy.array(args[1:], dtype=numpy.float64).reshape(n, n)
        vals, vecs = numpy.linalg.eig(p.T)
        i = int(numpy.argmin(abs(vals - 1)))
        v = numpy.real(vecs[:, i])
        return [t(x) for x in v / v.sum()]
    if fn in ("fundamental_matrix", "expected_steps", "absorption_probabilities"):
        tt = int(args[0])
        off = 2 if fn == "absorption_probabilities" else 1
        q = numpy.array(args[off: off + tt * tt], dtype=t).reshape(tt, tt)
        a = numpy.eye(tt, dtype=t) - q
        if fn == "fundamental_matrix":
            return list(numpy.linalg.inv(a).ravel())
        if fn == "expected_steps":
            return list(numpy.linalg.solve(a, numpy.ones(tt, dtype=t)))
        na = int(args[1])
        r = numpy.array(args[off + tt * tt:], dtype=t).reshape(tt, na)
        return list(numpy.linalg.solve(a, r).ravel())
    return None


def _np_products(fn: str, args: Args, kind: str) -> list[Number] | None:
    """Evaluate NumPy matrix addition, multiplication or power."""
    t = NP[kind]
    if fn == "add":
        r, c = int(args[0]), int(args[1])
        a = numpy.array(args[2: 2 + r * c], dtype=t)
        b = numpy.array(args[2 + r * c:], dtype=t)
        return list(a + b)
    if fn == "multiply":
        m, k, p = (int(v) for v in args[:3])
        a = numpy.array(args[3: 3 + m * k], dtype=t).reshape(m, k)
        b = numpy.array(args[3 + m * k:], dtype=t).reshape(k, p)
        return list((a @ b).ravel())
    if fn == "power":
        n, e = int(args[0]), int(args[1])
        a = numpy.array(args[2:], dtype=t).reshape(n, n)
        return list(numpy.linalg.matrix_power(a, e).ravel())
    return None


def _np_linsys(fn: str, args: Args, kind: str) -> list[Number] | None:
    """Evaluate a NumPy determinant, solve or inverse."""
    t = NP[kind]
    if fn == "determinant":
        n = int(args[0])
        return [numpy.linalg.det(numpy.array(args[1:], dtype=t).reshape(n, n))]
    if fn == "solve":
        n = int(args[0])
        a = numpy.array(args[1: 1 + n * n], dtype=t).reshape(n, n)
        return list(numpy.linalg.solve(a, numpy.array(args[1 + n * n:], dtype=t)))
    if fn == "inverse":
        n = int(args[0])
        return list(numpy.linalg.inv(numpy.array(args[1:], dtype=t).reshape(n, n)).ravel())
    return None


def gepp_singular(n: int, vals: Args, kind: str) -> bool:
    """Apply input rule I7 in the requested floating-point type.

    A partial-pivoting pivot with |pivot| <= n * eps * max |a_ij| means Singular.
    """
    t = NP[kind]
    a = numpy.array(vals, dtype=t).reshape(n, n).copy()
    lim = t(n) * t(EPS[kind]) * numpy.max(numpy.abs(a))
    for c in range(n):
        p = c + int(numpy.argmax(numpy.abs(a[c:, c])))
        if abs(a[p, c]) <= lim:
            return True
        a[[c, p]] = a[[p, c]]
        for r in range(c + 1, n):
            f = a[r, c] / a[c, c]
            a[r, c:] = a[r, c:] - f * a[c, c:]
    return False


# ---------------------------------------------------------------- cases

R_TVM = [0.0, 1e-12, 1e-9, 1e-6, 1e-4, 0.05 / 12, 0.01, 0.05, 0.1, 0.5, 1.0, 10.0,
         -1e-9, -1e-4, -0.01, -0.05, -0.5, -0.9]
N_TVM = [0, 1, 12, 360, 1200]
AB_TVM = [(-100.0, -100.0), (-1854.0247200054619, 200000.0), (0.0, 1000.0), (50.0, 0.0)]
BAD_TVM = [(-1.0, 12, 1.0, 1.0), (-2.0, 12, 1.0, 1.0), (math.nan, 12, 1.0, 1.0),
           (math.inf, 12, 1.0, 1.0), (0.01, -1, 1.0, 1.0), (0.01, math.nan, 1.0, 1.0),
           (0.01, 12, math.inf, 1.0), (0.01, 12, 1.0, math.nan)]
BOTH = (0, 1)

HILBERT4 = [1 / (i + j + 1) for i in range(4) for j in range(4)]
A2 = [4.0, 3.0, 6.0, 3.0]
B2 = [1.0, -2.0, 0.5, 7.0]
A3 = [2.0, -1.0, 0.0, -1.0, 2.0, -1.0, 0.0, -1.0, 2.0]
A3P = [0.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.0]
S2 = [1.0, 2.0, 2.0, 4.0]
S3 = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]
P2 = [0.9, 0.1, 0.5, 0.5]
P3 = [0.5, 0.25, 0.25, 0.5, 0.0, 0.5, 0.25, 0.25, 0.5]
P4 = [0.1, 0.2, 0.3, 0.4, 0.25, 0.25, 0.25, 0.25, 0.0, 0.5, 0.5, 0.0, 0.7, 0.1, 0.1, 0.1]
FLIP = [0.0, 1.0, 1.0, 0.0]
QDRUNK = [0.0, 0.5, 0.0, 0.5, 0.0, 0.5, 0.0, 0.5, 0.0]
RDRUNK = [0.5, 0.0, 0.0, 0.0, 0.0, 0.5]
Q2 = [0.2, 0.3, 0.4, 0.1]
R2 = [0.5, 0.0, 0.1, 0.4]


def cases() -> list[Case]:
    """Return every case in fixture file order."""
    out: list[Case] = []
    _cases_1(out)
    _cases_2(out)
    _cases_3(out)
    _cases_4(out)
    _cases_5(out)
    _cases_6(out)
    _cases_7(out)
    _cases_8(out)
    _cases_9(out)
    _cases_10(out)
    return out


def _cases_1(out: list[Case]) -> None:
    """Append the next case family in the original order."""
    for fn in ("fv", "pv", "pmt"):
        for r in R_TVM:
            for n in N_TVM:
                for a, b in AB_TVM:
                    out.extend((fn, w, [r, n, a, b]) for w in BOTH)
        out.append((fn, 0, [0.05 / 12, 10000, -100.0, -100.0]))
        out.append((fn, 0, [1e-6, 10000, -1854.0247200054619, 200000.0]))
        out.append((fn, 1, [1.0, 2000, -1.0, -1.0]))
        out.extend((fn, 0, list(bad)) for bad in BAD_TVM)
    out += [("fv", 0, [0.05 / 12, 120, -100.0, -100.0]),
            ("pmt", 0, [0.075 / 12, 180, 200000.0, 0.0]),
            ("pmt", 0, [0.0, 10, 100.0, -20.0]),
            ("pv", 0, [0.05 / 12, 120, -100.0, 15692.93])]


def _cases_2(out: list[Case]) -> None:
    """Append the next case family in the original order."""
    for r in [0.0, 1e-9, 1e-4, 0.05 / 12, 0.07 / 12, 0.05, -0.01, 0.5]:
        for c in [(-150.0, 8000.0, 0.0), (-100.0, -100.0, 15692.93), (100.0, -1000.0, 0.0),
                  (-1000.0, 0.0, 50000.0)]:
            out.extend(("nper", w, [r, *c]) for w in BOTH)
    out += [("nper", 0, [0.0, 0.0, 100.0, 0.0]), ("nper", 0, [-1.0, -150.0, 8000.0, 0.0]),
            ("nper", 0, [0.01, math.nan, 8000.0, 0.0])]
    # Negative solutions from density-10 probes exercise nper beyond fv's domain.
    for r in [0.0, 1e-9, 1e-4, -0.01]:
        out.extend(("nper", w, [r, 20.0, -640.0, 6277.1720000000005]) for w in BOTH)
    for c in [(120, -100.0, -100.0, 15692.93), (180, -1854.0247200054619, 200000.0, 0.0),
              (12, -100.0, 1200.0, 0.0), (10, 0.0, -100.0, 200.0), (5, -10.0, 100.0, 0.0),
              (360, -500.0, 100000.0, 0.0), (1, 0.0, -100.0, 50.0), (24, -50.0, 1000.0, 0.0),
              (10, -100.0, -100.0, -100.0), (10, 100.0, 100.0, 100.0)]:
        out.extend(("rate", w, list(c)) for w in BOTH)
    out += [("rate", 0, [0, -100.0, 1000.0, 0.0]), ("rate", 0, [12, math.nan, 1000.0, 0.0])]


def _cases_3(out: list[Case]) -> None:
    """Append the next case family in the original order."""
    for fn in ("ipmt", "ppmt"):
        out.extend((fn, 0, [0.0824 / 12, per, 12, 2500.0, 0.0]) for per in range(1, 13))
        for r in [0.0, 1e-9, 0.05 / 12, 0.1, -0.01]:
            for per in [1, 2, 180, 359, 360]:
                out.extend((fn, w, [r, per, 360, 200000.0, 0.0]) for w in BOTH)
        out.extend((fn, w, [0.05 / 12, 60, 120, -100.0, 15692.93]) for w in BOTH)
        out += [(fn, 0, [0.01, 0, 12, 1000.0, 0.0]), (fn, 0, [0.01, 13, 12, 1000.0, 0.0]),
                (fn, 0, [-1.0, 1, 12, 1000.0, 0.0]), (fn, 0, [0.01, 1, 12, math.nan, 0.0])]
    flows = [[-40000.0, 5000.0, 8000.0, 12000.0, 30000.0], [-4000.0, 500.0, 800.0],
             [-5000.0] + [100.0] * 59, [-100.0, 39.0, 59.0, 55.0, 20.0], [1000.0]]
    for vs in flows:
        out.extend(("npv", -1, [r, *vs]) for r in [0.08, 0.0, 1e-10, 0.05, -0.5, 2.0])
    out += [("npv", -1, [-1.0, 1.0, 2.0]), ("npv", -1, [math.nan, 1.0]), ("npv", -1, [0.1]),
            ("npv", -1, [0.1, 1.0, math.inf])]


def _cases_4(out: list[Case]) -> None:
    """Append the next case family in the original order."""
    out.extend(
        ("irr", -1, vs)
        for vs in [[-100.0, 39.0, 59.0, 55.0, 20.0], [-100.0, 0.0, 0.0, 74.0], [-100.0, 100.0,
                      0.0, -7.0],
               [-100.0, 100.0, 0.0, 7.0], [-5.0, 10.5, 1.0, -8.0, 1.0], [-1000.0] + [100.0] * 12,
               [-100.0, 110.0], [100.0, -110.0], [-100.0, 100.0], [-100.0, 50.0, 40.0],
               [-100.0, 230.0, -132.0], [-5000.0] + [100.0] * 59, [-100.0, -50.0], [100.0, 50.0],
               [1.0, -2.0, 2.0], [-100.0], [-100.0, math.nan]]
    )
    out.extend(
        ("mirr", -1, [fr, rr, *vs])
        for (fr, rr, vs) in [(0.1, 0.12, [-100.0, 50.0, -60.0, 70.0]), (0.05, 0.08,
                    [-4500.0, -800.0, 800.0, 800.0, 600.0]), (0.08, 0.1, [-120000.0,
                    39000.0, 30000.0, 21000.0, 37000.0]), (0.1, 0.12, [100.0, 200.0, -50.0,
                    300.0, -200.0]), (0.05, 0.05, [-1000.0, 300.0, 300.0, 300.0, 300.0]),
                    (0.0, 0.0, [-1000.0, 300.0, 300.0, 300.0, 300.0]), (1e-09, 1e-09,
                    [-1000.0, 300.0, 300.0, 300.0, 300.0]), (0.1, 0.12, [-100.0, -50.0,
                    -60.0, -70.0]), (0.1, 0.12, [100.0, 50.0, 60.0, 70.0]), (-1.0, 0.12,
                    [-100.0, 50.0]), (0.1, 0.12, [-100.0])]
    )
    for p in [1000.0, -500.0]:
        for r in [0.0, 0.05, -0.02, 1e-9]:
            out.extend(("simple_interest", -1, [p, r, t]) for t in [0.0, 0.5, 10.0])
    out += [("simple_interest", -1, [math.nan, 0.05, 1.0]), ("simple_interest", -1, [1000.0,
        0.05, -1.0])]
    for j in [0.0, 1e-10, 0.05, 0.12, -0.05, 2.0]:
        for m in [1, 4, 12, 365]:
            out.extend(("compound_amount", -1, [1000.0, j, m, t]) for t in [0.0, 1.0, 30.0, 100.0])
    out += [("compound_amount", -1, [1000.0, 0.05, 0, 1.0]), ("compound_amount", -1,
               [1000.0, -12.0, 12, 1.0]), ("compound_amount", -1, [1000.0, 0.05, 12, -1.0])]


def _cases_5(out: list[Case]) -> None:
    """Append the next case family in the original order."""
    for j in [0.0, 1e-10, 0.05, -0.05, 1.0]:
        out.extend(("continuous_amount", -1, [1000.0, j, t]) for t in [0.0, 1.0, 30.0, 100.0])
    out += [("continuous_amount", -1, [1000.0, math.inf, 1.0]), ("continuous_amount", -1,
        [1000.0, 0.05, -1.0])]
    for j in [1e-12, 1e-6, 0.05, 0.12, 1.0, -0.05, 0.0]:
        for m in [1, 2, 12, 365, 8760]:
            out.append(("effective_rate", -1, [j, m]))
            out.append(("nominal_rate", -1, [j, m]))
    out += [("effective_rate", -1, [0.05, 0]), ("effective_rate", -1, [-12.0, 12]),
            ("nominal_rate", -1, [0.05, 0]), ("nominal_rate", -1, [-1.0, 12])]
    # Dense-grid inverse regression and the adjacent rounding boundary.
    out += [("effective_rate", -1, [-11.004166666666666, 12]),
            ("effective_rate", -1, [-11.0, 12]),
            ("effective_rate", -1, [-0.9, 365])]
    for r in [0.01, 0.05, 0.07, 1e-9, -0.05]:
        out.extend(("time_to_multiple", -1, [r, mult]) for mult in [2.0, 3.0, 0.5, 1.0])
    out += [("time_to_multiple", -1, [0.0, 2.0]), ("time_to_multiple", -1, [0.05, 0.0]),
            ("time_to_multiple", -1, [-1.0, 2.0])]


def _cases_6(out: list[Case]) -> None:
    """Append the next case family in the original order."""
    for fn in ("annuity_pv", "annuity_fv"):
        for r in [0.0, 1e-10, 0.004, 0.05, 0.5, -0.02]:
            for n in [1, 12, 360]:
                out.extend((fn, w, [r, n, 100.0]) for w in BOTH)
        out += [(fn, 0, [-1.0, 12, 100.0]), (fn, 0, [0.05, -1, 100.0]), (fn, 0, [0.05, 12,
            math.nan])]
    for r, g in [(0.05, 0.02), (0.08, 0.05), (0.05, 0.05), (0.05, 0.0499999999), (0.05, -0.03),
                    (1e-9, 0.0)]:
        out.extend(("growing_annuity_pv", -1, [r, g, n, 100.0]) for n in [1, 10, 30])
    out += [("growing_annuity_pv", -1, [0.05, -1.0, 10, 100.0]), ("growing_annuity_pv", -1,
        [0.05, 0.02, 10, math.inf])]
    for r in [0.05, 1e-6, 2.0, 0.0, -0.1]:
        out.extend(("perpetuity", w, [r, 100.0]) for w in BOTH)
    out += [("perpetuity", 0, [-1.0, 100.0])]


def _cases_7(out: list[Case]) -> None:
    """Append the next case family in the original order."""
    out.extend(
        ("growing_perpetuity", -1, [r, g, 100.0])
        for (r, g) in [(0.08, 0.03), (0.05, 0.0499), (0.05, -0.02), (0.03, 0.05), (0.05, 0.05)]
    )
    out += [("growing_perpetuity", -1, [0.05, -1.0, 100.0])]
    for r in [0.0, 1e-10, 0.004, 0.05, -0.02]:
        for n in [1, 12, 360]:
            out.extend(("sinking_fund_payment", w, [r, n, 10000.0]) for w in BOTH)
    out += [("sinking_fund_payment", 0, [0.05, 0, 10000.0]), ("sinking_fund_payment", 0, [-1.0,
        12, 10000.0])]
    loans = [(0.0824 / 12, 12, 2500.0), (0.075 / 12, 180, 200000.0), (0.0, 10, 1000.0),
             (1e-9, 360, 100000.0), (0.02, 3, 100.0), (0.5, 40, 1000.0)]
    for r, n, p in loans:
        ks = range(1, n + 1) if n <= 12 else [1, 2, n // 2, n - 1, n]
        out.extend(("schedule", -1, [r, n, p, k]) for k in ks)
        out.extend(("balance_after", -1, [r, n, p, k]) for k in sorted({0, *ks}))
        out.append(("total_interest", -1, [r, n, p]))
        out.append(("total_paid", -1, [r, n, p]))
    out += [("schedule", -1, [0.01, 0, 1000.0, 1]), ("schedule", -1, [-1.0, 12, 1000.0, 1]),
            ("schedule", -1, [0.01, 12, math.nan, 1]), ("balance_after", -1, [0.01, 12,
                1000.0, 13]),
            ("balance_after", -1, [0.01, 0, 1000.0, 0]), ("total_interest", -1, [0.01, 0, 1000.0]),
            ("total_paid", -1, [math.nan, 12, 1000.0])]
    out.extend(
        ("straight_line", -1, [c, s, life])
        for (c, s, life) in [(10000.0, 1000.0, 5), (1.0, 0.0, 3), (1e6, 1e5, 30)]
    )
    out += [("straight_line", -1, [10000.0, 1000.0, 0]), ("straight_line", -1, [1000.0, 2000.0, 5]),
            ("straight_line", -1, [math.nan, 0.0, 5])]


def _cases_8(out: list[Case]) -> None:
    """Append the next case family in the original order."""
    for fn, sets in [("declining_balance", [(10000.0, 1000.0, 5), (10000.0, 0.0, 5),
                    (1000000.0, 999999.0, 10)]), ("double_declining_balance", [(10000.0,
                    1000.0, 5), (10000.0, 0.0, 10), (1000.0, 900.0, 4), (500.0, 0.0, 1)]),
                    ("sum_of_years_digits", [(10000.0, 1000.0, 5), (1000000.0, 0.0, 30)])]:
        for c, s, life in sets:
            ks = range(1, life + 1) if life <= 10 else [1, 15, 30]
            out.extend((fn, -1, [c, s, life, k]) for k in ks)
        out += [(fn, -1, [10000.0, 1000.0, 0, 1]), (fn, -1, [10000.0, 1000.0, 5, 0]),
                (fn, -1, [10000.0, 1000.0, 5, 6]), (fn, -1, [1000.0, 2000.0, 5, 1]),
                (fn, -1, [-1.0, 0.0, 5, 1])]
    out += [("add", -1, [2, 2, *A2, *B2]), ("add", -1, [2, 3, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0,
               0.1, 0.2, 0.3, -4.0, -5.0, -6.0]), ("add", -1, [1, 1, 1e+308, 1e+308]),
               ("add", -1, [0, 2]), ("add", -1, [2, 2, 1.0, 2.0, 3.0, *B2]), ("add", -1, [2,
               2, *A2, 1.0, 2.0, 3.0, math.nan])]
    out += [("multiply", -1, [2, 2, 2, *A2, *B2]), ("multiply", -1, [2, 3, 2, 1.0, 2.0, 3.0,
               4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0]), ("multiply", -1, [3, 3, 3,
               *A3, *A3P]), ("multiply", -1, [1, 3, 1, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
               ("multiply", -1, [4, 4, 4, *HILBERT4, *HILBERT4]), ("multiply", -1, [0, 1, 1,
               1.0, 1.0]), ("multiply", -1, [2, 2, 2, *A2, 1.0, 2.0, 3.0])]
    out += [("power", -1, [2, 0, *A2]), ("power", -1, [2, 1, *A2]), ("power", -1, [2, 10, *A2]),
            ("power", -1, [3, 5, *A3]), ("power", -1, [2, 20, *P2]), ("power", -1, [3, 64, *P3]),
            ("power", -1, [4, 7, *HILBERT4]), ("power", -1, [0, 2]), ("power", -1, [2, 2, 1.0,
                2.0, 3.0])]
    out.extend(
        ("determinant", -1, [n, *a])
        for (n, a) in [(1, [5.0]), (2, A2), (3, A3), (3, A3P), (4, HILBERT4), (2, S2), (3, S3)]
    )
    out += [("determinant", -1, [0]), ("determinant", -1, [2, 1.0, 2.0, 3.0]), ("determinant",
        -1, [2, 1.0, 2.0, math.inf, 4.0])]
    out.extend(
        ("solve", -1, [n, *a, *b])
        for (n, a, b) in [(1, [5.0], [2.0]), (2, A2, [1.0, 2.0]), (3, A3, [1.0, 0.0, 1.0]),
                    (3, A3P, [3.0, 3.0, 3.0]), (4, HILBERT4, [1.0, 1.0, 1.0, 1.0]), (2, S2,
                    [1.0, 2.0]), (3, S3, [1.0, 2.0, 3.0]), (1, [0.0], [1.0])]
    )
    out += [("solve", -1, [2, *A2, 1.0]), ("solve", -1, [0])]
    out.extend(
        ("inverse", -1, [n, *a])
        for (n, a) in [(1, [2.0]), (2, A2), (3, A3), (3, A3P), (4, HILBERT4), (2, S2), (3, S3)]
    )
    out += [("inverse", -1, [2, 1.0, 2.0, 3.0]), ("inverse", -1, [0])]
    out += [("is_row_stochastic", -1, [2, 1e-4, *P2]), ("is_row_stochastic", -1, [3, 1e-4, *P3]),
            ("is_row_stochastic", -1, [4, 1e-4, *P4]), ("is_row_stochastic", -1, [2, 1e-4, 0.9,
                0.2, 0.5, 0.5]),
            ("is_row_stochastic", -1, [2, 1e-4, 1.1, -0.1, 0.5, 0.5]), ("is_row_stochastic", -1,
                [2, 0.2, 0.9, 0.2, 0.5, 0.5]),
            ("is_row_stochastic", -1, [2, -1.0, *P2]), ("is_row_stochastic", -1, [2, 1e-4, 1.0,
                2.0, 3.0])]
    out.extend(
        ("distribution_after", -1, [n, steps, *p, *s])
        for (n, p, s, steps) in [(2, P2, [1.0, 0.0], 0), (2, P2, [1.0, 0.0], 1), (2, P2,
                    [1.0, 0.0], 10), (2, P2, [0.5, 0.5], 100), (3, P3, [0.0, 1.0, 0.0], 3),
                    (3, P3, [0.0, 1.0, 0.0], 50), (4, P4, [0.25, 0.25, 0.25, 0.25], 20)]
    )
    out += [("distribution_after", -1, [2, 1, *P2, 1.0]), ("distribution_after", -1, [0, 1])]
    out.extend(
        ("stationary_distribution", -1, [n, *p])
        for (n, p) in [(2, P2), (3, P3), (4, P4), (2, FLIP), (2, [1.0, 0.0, 0.0, 1.0])]
    )
    out += [("stationary_distribution", -1, [2, 1.0, 0.0, 0.0]), ("stationary_distribution", -1,
        [0])]


def _cases_9(out: list[Case]) -> None:
    """Append the next case family in the original order."""
    for fn in ("fundamental_matrix", "expected_steps"):
        out.extend((fn, -1, [t, *q]) for (t, q) in [(3, QDRUNK), (1, [0.5]), (2, Q2), (1, [1.0])])
        out += [(fn, -1, [2, 0.1, 0.2, 0.3]), (fn, -1, [0])]
    out.extend(
        ("absorption_probabilities", -1, [t, a, *q, *r])
        for (t, a, q, r) in [(3, 2, QDRUNK, RDRUNK), (1, 1, [0.5], [0.5]), (2, 2, Q2, R2), (1,
                        1, [1.0], [0.0])]
    )
    out += [("absorption_probabilities", -1, [2, 2, *Q2, 0.5]), ("absorption_probabilities", -1,
        [0, 1])]


QUOTA_SEED = 20261207


class _SeededRandom(random.Random):
    """A seeded generator for reproducible fixture inputs, not for security."""


def _rand_stochastic(g: random.Random, n: int, floor: float = 0.05) -> list[float]:
    """Return a row-stochastic matrix with every entry above floor (rows sum to 1 in binary)."""
    out: list[float] = []
    for _ in range(n):
        w = [floor + g.random() for _ in range(n)]
        row_ = [round(v / sum(w), 4) for v in w]
        row_[-1] = round(1.0 - sum(row_[:-1]), 4)
        out.extend(row_)
    return out


def _rand_absorbing(g: random.Random, t: int, a: int) -> tuple[list[float], list[float]]:
    """Return transient block Q and absorbing block R of an absorbing chain (rows sum to 1)."""
    q: list[float] = []
    r: list[float] = []
    for _ in range(t):
        w = [0.05 + g.random() for _ in range(t + a)]
        row_ = [round(v / sum(w), 4) for v in w]
        row_[-1] = round(1.0 - sum(row_[:-1]), 4)
        q.extend(row_[:t])
        r.extend(row_[t:])
    return q, r


def _rand_dominant(g: random.Random, n: int) -> list[float]:
    """Return a diagonally dominant matrix (well conditioned), entries with two decimals."""
    a = [round(g.uniform(-5.0, 5.0), 2) for _ in range(n * n)]
    for i in range(n):
        off = sum(abs(a[i * n + j]) for j in range(n) if j != i)
        a[i * n + i] = round(off + g.uniform(1.0, 4.0), 2)
    return a


def _hilbert(n: int) -> list[float]:
    """Return the n by n Hilbert matrix (the ill-conditioned M9 regime)."""
    return [1 / (i + j + 1) for i in range(n) for j in range(n)]


def _cases_10(out: list[Case]) -> None:
    """Append independent generated coverage for the functions below 20 rows (D7.3)."""
    g = _SeededRandom(QUOTA_SEED)
    _quota_scalars(out, g)
    _quota_matrices(out, g)
    _quota_chains(out, g)


def _quota_scalars(out: list[Case], g: random.Random) -> None:
    """Add cash-flow, perpetuity, loan-total and depreciation cases."""
    for _ in range(20):
        n = g.randint(2, 12)
        pay = [round(g.uniform(10.0, 500.0), 2) for _ in range(n)]
        out.append(("irr", -1, [-round(sum(pay) * g.uniform(0.3, 0.95), 2), *pay]))
    out += [("irr", -1, [-1000.0, 1e-6, 1e-6, 1001.0]), ("irr", -1, [-1.0, 1e6, 1e6])]
    for _ in range(20):
        n = g.randint(3, 10)
        flows = [round(g.uniform(-300.0, 600.0), 2) for _ in range(n)]
        flows[0], flows[-1] = -abs(flows[0]) - 100.0, abs(flows[-1]) + 100.0
        out.append(("mirr", -1, [round(g.uniform(0.0, 0.2), 3), round(g.uniform(0.0, 0.2), 3),
                                 *flows]))
    for r in (1e-12, 1e-9, 1e-6, 1e-3, 0.01, 0.05, 0.2, 1.0, 5.0, 100.0):
        out.extend(("perpetuity", w, [r, round(g.uniform(1.0, 5000.0), 2)]) for w in BOTH)
    for _ in range(18):
        rr = round(g.uniform(0.01, 0.4), 4)
        out.append(("growing_perpetuity", -1, [rr, round(rr * g.uniform(-0.5, 0.99), 4),
                                               round(g.uniform(1.0, 5000.0), 2)]))
    out += [("growing_perpetuity", -1, [0.5, 0.4999999, 100.0]),
            ("growing_perpetuity", -1, [1e-6, -1e-6, 100.0])]
    for _ in range(24):
        r, n, p = (round(g.uniform(0.0, 0.02), 5), g.randint(1, 480),
                   round(g.uniform(100.0, 1e6), 2))
        out.extend((("total_interest", -1, [r, n, p]), ("total_paid", -1, [r, n, p])))
    for _ in range(20):
        life = g.randint(1, 40)
        c = round(g.uniform(100.0, 1e7), 2)
        out.append(("straight_line", -1, [c, round(c * g.uniform(0.0, 0.9), 2), life]))
    for _ in range(14):
        life = g.randint(1, 40)
        c = round(g.uniform(100.0, 1e7), 2)
        out.append(("sum_of_years_digits", -1,
                    [c, round(c * g.uniform(0.0, 0.9), 2), life, g.randint(1, life)]))


def _quota_matrices(out: list[Case], g: random.Random) -> None:
    """Add matrix-algebra cases, including ill-conditioned and wide-range regimes."""
    def rnd(count: int, *, wide: bool = False) -> list[float]:
        if wide:
            return [round(g.choice([-1, 1]) * 10.0 ** g.randint(-8, 8) * g.uniform(1, 9), 6)
                    for _ in range(count)]
        return [round(g.uniform(-9.0, 9.0), 3) for _ in range(count)]

    for i in range(20):
        r, c = g.randint(1, 5), g.randint(1, 5)
        out.append(("add", -1, [r, c, *rnd(2 * r * c, wide=i % 4 == 3)]))
    for i in range(20):
        m, k, p = g.randint(1, 5), g.randint(1, 5), g.randint(1, 5)
        out.append(("multiply", -1, [m, k, p, *rnd(m * k + k * p, wide=i % 4 == 3)]))
    out.append(("multiply", -1, [5, 5, 5, *_hilbert(5), *_hilbert(5)]))
    for _ in range(20):
        n, e = g.randint(1, 5), g.randint(0, 12)
        out.append(("power", -1, [n, e, *[round(v / 4, 3) for v in rnd(n * n)]]))
    out += [("power", -1, [5, 9, *_hilbert(5)]), ("power", -1, [3, 100, *P3])]
    for n in (1, 2, 3, 4, 5, 6):
        out.extend((("determinant", -1, [n, *_rand_dominant(g, n)]),
                    ("determinant", -1, [n, *rnd(n * n)]),
                    ("determinant", -1, [n, *_hilbert(n)])))
    out += [("determinant", -1, [5, *rnd(25, wide=True)]),
            ("determinant", -1, [3, *rnd(9, wide=True)])]
    for n in (1, 2, 3, 4, 5, 6):
        a = _rand_dominant(g, n)
        out.append(("solve", -1, [n, *a, *rnd(n)]))
        if n <= 4:  # Hilbert 5 and 6 are singular under rule I7 in binary32
            out.append(("solve", -1, [n, *_hilbert(n), *rnd(n)]))
        out.extend((("solve", -1, [n, *rnd(n * n), *rnd(n)]), ("inverse", -1, [n, *a])))
        if n <= 4:
            out.append(("inverse", -1, [n, *_hilbert(n)]))
        out.append(("inverse", -1, [n, *rnd(n * n)]))
    out += [("solve", -1, [4, *_rand_dominant(g, 4), *rnd(4, wide=True)]),
            ("inverse", -1, [4, *_rand_dominant(g, 4)])]


def _quota_chains(out: list[Case], g: random.Random) -> None:
    """Add Markov-chain cases: stochastic checks, powers, stationary and absorbing chains."""
    for _ in range(12):
        n = g.randint(2, 6)
        out.append(("is_row_stochastic", -1, [n, 1e-4, *_rand_stochastic(g, n)]))
    for _ in range(10):
        n = g.randint(2, 6)
        p = _rand_stochastic(g, n)
        p[g.randrange(n * n)] += round(g.choice([-1, 1]) * g.uniform(1e-6, 0.3), 6)
        out.append(("is_row_stochastic", -1, [n, round(g.choice([1e-8, 1e-4, 1e-2]), 8), *p]))
    for _ in range(20):
        n = g.randint(2, 6)
        s = _rand_stochastic(g, n)[:n]
        out.append(("distribution_after", -1, [n, g.choice([0, 1, 2, 7, 30, 100, 500]),
                                               *_rand_stochastic(g, n), *s]))
    for _ in range(20):
        n = g.randint(2, 6)
        out.append(("stationary_distribution", -1, [n, *_rand_stochastic(g, n)]))
    for fn in ("fundamental_matrix", "expected_steps"):
        for _ in range(20):
            t = g.randint(1, 6)
            q, _r = _rand_absorbing(g, t, g.randint(1, 3))
            out.append((fn, -1, [t, *q]))
    for _ in range(20):
        t, a = g.randint(1, 6), g.randint(1, 4)
        q, r = _rand_absorbing(g, t, a)
        out.append(("absorption_probabilities", -1, [t, a, *q, *r]))


# function: (route O, route S, S kind, integer argument positions, k_min, scale, float ref)
# S kind "value": S returns the value(s), compared with O; "residual": S(args, w, o) returns a
# relative residual that must be below AGREE.
FUNCS = {"fv": (F_fv, S_fv, "value", (), 16, None, "tvm"), "pv": (F_pv, S_pv, "value", (),
            16, None, "tvm"), "pmt": (F_pmt, S_pmt, "value", (), 16, None, "tvm"),
            "nper": (F_nper, S_nper, "residual", (), 32, None, None), "rate": (F_rate,
            S_rate, "residual", (), 64, scale_rate, None), "ipmt": (F_ipmt, S_ipmt, "value",
            (1,), 32, None, None), "ppmt": (F_ppmt, S_ppmt, "value", (1,), 32, None, None),
            "npv": (F_npv, S_npv, "value", (), 16, scale_npv, None), "irr": (F_irr, S_irr,
            "residual", (), 64, scale_irr, None), "mirr": (F_mirr, S_mirr, "value", (), 32,
            None, None), "simple_interest": (F_simple_interest, S_simple_interest, "value",
            (), 16, None, None), "compound_amount": (F_compound_amount, S_compound_amount,
            "value", (2,), 16, None, None), "continuous_amount": (F_continuous_amount,
            S_continuous_amount, "value", (), 16, None, None),
            "effective_rate": (F_effective_rate, S_effective_rate, "value", (1,), 16, None,
            None), "nominal_rate": (F_nominal_rate, S_nominal_rate, "value", (1,), 16, None,
            None), "time_to_multiple": (F_time_to_multiple, S_time_to_multiple, "residual",
            (), 16, None, None), "annuity_pv": (F_annuity_pv, S_annuity_pv, "value", (), 16,
            None, None), "annuity_fv": (F_annuity_fv, S_annuity_fv, "value", (), 16, None,
            None), "growing_annuity_pv": (F_growing_annuity_pv, S_growing_annuity_pv,
            "value", (), 32, None, None), "perpetuity": (F_perpetuity, S_perpetuity,
            "value", (), 16, None, None), "growing_perpetuity": (F_growing_perpetuity,
            S_growing_perpetuity, "value", (), 16, None, None),
            "sinking_fund_payment": (F_sinking_fund_payment, S_sinking_fund_payment,
            "value", (), 16, None, None), "schedule": (F_schedule, S_schedule, "value", (1,
            3), 64, scale_loan, None), "balance_after": (F_balance_after, S_balance_after,
            "value", (1, 3), 64, scale_loan, None), "total_interest": (F_total_interest,
            S_total_interest, "value", (1,), 16, scale_total_interest, None),
            "total_paid": (F_total_paid, S_total_paid, "value", (1,), 16, None, None),
            "straight_line": (F_straight_line, S_straight_line, "value", (2,), 16, None,
            None), "declining_balance": (F_declining_balance, S_declining_balance, "value",
            (2, 3), 32, None, None),
            "double_declining_balance": (F_double_declining_balance,
            S_double_declining_balance, "value", (2, 3), 16, None, None),
            "sum_of_years_digits": (F_sum_of_years_digits, S_sum_of_years_digits, "value",
            (2, 3), 16, None, None), "add": (F_add, S_add, "value", (0, 1), 16, scale_add,
            "np"), "multiply": (F_multiply, S_multiply, "value", (0, 1, 2), 16,
            scale_multiply, "np"), "power": (F_power, S_power, "value", (0, 1), 16,
            scale_power, "np"), "determinant": (F_determinant, S_determinant, "value", (0,),
            16, scale_determinant, "np"), "solve": (F_solve, S_solve, "residual", (0,), 32,
            scale_solve, "np"), "inverse": (F_inverse, S_inverse, "residual", (0,), 32,
            scale_inverse, "np"), "is_row_stochastic": (F_is_row_stochastic,
            S_is_row_stochastic, "value", (0,), 16, None, None),
            "distribution_after": (F_distribution_after, S_distribution_after, "value", (0,
            1), 16, scale_distribution_after, "np"),
            "stationary_distribution": (F_stationary_distribution,
            S_stationary_distribution, "residual", (0,), 32, scale_stationary_distribution,
            "np"), "fundamental_matrix": (F_fundamental_matrix, S_fundamental_matrix,
            "residual", (0,), 32, scale_fundamental_matrix, "np"),
            "expected_steps": (F_expected_steps, S_expected_steps, "residual", (0,), 32,
            scale_expected_steps, "np"),
            "absorption_probabilities": (F_absorption_probabilities,
            S_absorption_probabilities, "residual", (0, 1), 32,
            scale_absorption_probabilities, "np")}
VEC = {"add", "multiply", "power", "solve", "inverse", "distribution_after",
    "stationary_distribution",
       "fundamental_matrix", "expected_steps", "absorption_probabilities", "schedule"}


def pow2ceil(v: Number) -> int:
    """Round a positive bound up to a power of two."""
    k = 1
    while k < v:
        k *= 2
    return k


def round_args(args: Args, ints: set[int], kind: str) -> list[Number]:
    """Round floating inputs to the requested binary type."""
    if kind == "f64":
        return list(args)
    with numpy.errstate(all="ignore"):
        return [a if i in ints else float(numpy.float32(a)) for i, a in enumerate(args)]


def cond_scale(fo: ValueOracle, args: Args, w: int, ints: set[int], o: Number) -> Number:
    """Sum the absolute input sensitivities of a scalar oracle."""
    s = abs(o)
    for i, a in enumerate(args):
        if i in ints or a == 0:
            continue

        def g(t: Number, i: int = i) -> Number:
            b = list(args)
            b[i] = t
            return as_list(fo(b, w))[0]

        with mpmath.workdps(DPS + 20):
            for direction in (0, 1, -1):
                try:
                    s += abs(M(a) * mpmath.diff(g, M(a), direction=direction))
                    break
                except FixtureError:
                    continue
            else:
                msg = f"no derivative: {args} {i}"
                raise SystemExit(msg)
    return s


def as_list(v: Number | Sequence[Number]) -> list[Number]:
    """Normalize a scalar or sequence result to a list."""
    return list(v) if isinstance(v, (list, tuple)) else [v]


def fmt(v: Number) -> str:
    """Format an input or reference value for the fixture file."""
    if isinstance(v, int):
        return str(v)
    return repr(float(v))


def check_route_s(
    probe: Probe, fs: ValueOracle | ResidualOracle, skind: str, o: list[Number], when: str
) -> None:
    """Check the independent route S value or residual."""
    fn, args, ww = probe
    if skind == "value":
        s = as_list(fs(args, ww))
        for a, b in zip(o, s, strict=False):
            if abs(a - b) > AGREE * (1 + abs(a)):
                msg = f"route O and S differ: {fn} {args} {when}: {a} vs {b}"
                raise SystemExit(msg)
    else:
        res = fs(args, ww, o if fn in VEC else o[0])
        if res > AGREE:
            msg = f"route S residual too large: {fn} {args} {when}: {res}"
            raise SystemExit(msg)


def row_scale(
    probe: Probe, fo: ValueOracle, fscale: ScaleOracle | None, ints: set[int], o: list[Number]
) -> list[Number]:
    """Select the function-specific or derivative-based scale."""
    fn, args, ww = probe
    if fn == "is_row_stochastic":
        sc = [mpf(0)]
    elif fscale is not None:
        sc = as_list(fscale(args, ww, o if fn in VEC else o[0]))
    else:
        sc = [cond_scale(fo, args, ww, ints, o[0])]
    return sc


def reference_tolerance(
    probe: Probe,
    kind: str,
    values: tuple[list[Number], list[Number]],
    kmin: Number,
    fref: str | None,
) -> tuple[int, str | None]:
    """Measure reference error and select a power-of-two bound."""
    fn, args, ww = probe
    o, sc = values
    eps = EPS[kind]
    k = kmin
    if fn in ("schedule", "balance_after", "total_interest"):
        k = k_loan(args, kmin)
    if fn == "npv":
        k = max(k, 2 * (len(args) + 4))
    if fn == "power":
        k = max(k, 8 * args[0] * (int(args[1]).bit_length() + 1))
    if fn == "distribution_after":
        k = max(k, 2 * args[0] * (int(args[1]) + 1))
    x = None
    if fref == "tvm":
        y = np_tvm(fn, args, ww, kind)
        k = max(k, 4 * rel_err(y, o[0], sc[0], eps, (fn, args)))
    elif fref == "np":
        xs = np_matrix(fn, args, kind)
        if xs is None:
            msg = f"missing numpy matrix reference: {fn}"
            raise SystemExit(msg)
        if fn in ("solve", "inverse") and gepp_singular(
            args[0], args[1 : 1 + int(args[0]) ** 2], kind
        ):
            msg = f"float rule I7 says Singular, mpmath does not: {fn} {args}"
            raise SystemExit(msg)
        errs = [
            rel_err(a, b, c, eps, (fn, args))
            for a, b, c in zip(xs, o, sc * len(o) if len(sc) == 1 else sc, strict=False)
        ]
        k = max(k, 4 * max(errs))
        x = ",".join(fmt(v) for v in xs)
    k = pow2ceil(k)
    return k, x


def property_tolerance(
    probe: Probe,
    kind: str,
    values: tuple[list[Number], list[Number]],
    reference: tuple[int, str | None],
    stats: dict[str, int],
) -> str:
    """Select the inverse tolerance and count naive-form failures."""
    fn, args, ww = probe
    o, sc = values
    k, fref = reference
    eps = EPS[kind]
    ptol = "-"
    if fn == "effective_rate":
        # The inverse amplifies rounding near -1 by (1 + j/m)/(1 + i).
        i = float(NP[kind](float(o[0])))
        if i > -1:
            j, m = (M(v) for v in args)
            ptol = fmt(4 * k * M(eps) *
                       (abs(j) + (abs(o[0]) + sc[0]) * abs(1 + j / m) / (1 + M(i))))
    if fref == "tvm":
        pt = p_tol((fn, args, ww), o[0], sc[0], k, eps)
        if pt <= MAXV[kind] / NEAR_OVERFLOW:
            ptol = fmt(pt)
            if check_p(fn, args, ww, kind, float(ptol)) is False:
                ptol = "-"
                stats["no_p"] = stats.get("no_p", 0) + 1
        else:
            stats["no_p"] = stats.get("no_p", 0) + 1
        stats.setdefault(f"naive_fail_{fn}", 0)
        yn = np_tvm(fn, args, ww, kind, naive=True)
        if not (abs(float(yn) - float(o[0])) <= k * eps * float(sc[0])):
            stats[f"naive_fail_{fn}"] += 1
    return ptol


def row(fn: str, w: int, args: Args, kind: str, stats: dict[str, int]) -> list[str] | None:
    """Build one fixture row, or omit a value near the type limits."""
    fo, fs, skind, ints, kmin, fscale, fref = FUNCS[fn]
    ints = set(ints)
    if fn in ("add", "multiply", "power", "determinant", "solve", "inverse", "is_row_stochastic",
              "distribution_after", "stationary_distribution", "fundamental_matrix",
              "expected_steps", "absorption_probabilities"):
        ints = set(ints)
        args = [int(a) if i in ints else a for i, a in enumerate(args)]
    else:
        args = [int(a) if i in ints and isf(a) else a for i, a in enumerate(args)]
    args = round_args(args, ints, kind)
    when = {0: "end", 1: "begin", -1: "-"}[w]
    ww = max(w, 0)
    try:
        o = as_list(fo(args, ww))
    except FixtureError as e:
        tag = str(e)
        if (
            tag == "Singular"
            and fn in ("solve", "inverse")
            and not gepp_singular(args[0], args[1 : 1 + int(args[0]) ** 2], kind)
        ):
            msg = f"mpmath says Singular, float rule I7 does not: {fn} {args} {kind}"
            raise SystemExit(msg) from e
        return [fn, when, ",".join(fmt(a) for a in args), f"err:{tag}", "-", "-", "-", "-"]
    check_route_s((fn, args, ww), fs, skind, o, when)
    sc = row_scale((fn, args, ww), fo, fscale, ints, o)
    big = max(*(abs(v) for v in o), *(abs(v) for v in sc))
    if max(abs(v) for v in o) > MAXV[kind]:
        stats["overflow"] += 1
        return [fn, when, ",".join(fmt(a) for a in args), "err:NoValue", "-", "-", "-", "-"]
    if big > MAXV[kind] / NEAR_OVERFLOW or 0 < big < MINV[kind] * NEAR_OVERFLOW:
        stats["dropped"] += 1
        return None
    k, x = reference_tolerance((fn, args, ww), kind, (o, sc), kmin, fref)
    ptol = property_tolerance((fn, args, ww), kind, (o, sc), (k, fref), stats)
    return [fn, when, ",".join(fmt(a) for a in args), ",".join(fmt(v) for v in o),
            ",".join(fmt(v) for v in sc), str(k), ptol, x if x is not None else "-"]


def rel_err(y: Number, o: Number, sc: Number, eps: Number, context: tuple[str, Args]) -> Number:
    """Measure reference error in units of epsilon times scale."""
    fn, args = context
    y = float(y)
    if not math.isfinite(y):
        msg = f"the numpy float reference is not finite: {fn} {args}: {y}"
        raise SystemExit(msg)
    if sc == 0:
        return 0.0 if M(y) == o else math.inf
    return float(abs(M(y) - o) / (M(eps) * sc))


def p_tol(probe: Probe, o: Number, sc: Number, k: Number, eps: Number) -> Number:
    """Propagate forward and inverse scales into a property tolerance."""
    fn, args, w = probe
    r, n, a, _b = (M(v) for v in args)
    g, A = tvm_gA(r, n)
    c = 1 + r * w
    if fn == "fv":
        inv = cond_scale(F_pv, [args[0], args[1], args[2], float(o)], w, set(), o_pv(r, n, a, o, w))
        return 4 * k * eps * (inv + sc / g)
    if fn == "pv":
        inv = cond_scale(F_fv, [args[0], args[1], args[2], float(o)], w, set(), o_fv(r, n, a, o, w))
        return 4 * k * eps * (inv + sc * g)
    inv = cond_scale(F_fv, [args[0], args[1], float(o), args[2]], w, set(), o_fv(r, n, o, a, w))
    return 4 * k * eps * (inv + sc * abs(c * A))


def check_p(fn: str, args: Args, w: int, kind: str, tol: Number) -> bool | None:
    """Check a time-value inverse property when representable."""
    y = np_tvm(fn, args, w, kind)
    r, n, a, b = args
    if fn == "fv":
        back, want = np_tvm("pv", [r, n, a, float(y)], w, kind), b
    elif fn == "pv":
        back, want = np_tvm("fv", [r, n, a, float(y)], w, kind), b
    else:
        back, want = np_tvm("fv", [r, n, float(y), a], w, kind), b
    if not math.isfinite(float(back)):
        # The header excludes inverse checks not computable in the type.
        return False
    if not abs(float(back) - want) <= tol:
        msg = f"route P check fails for the numpy stable form: {fn} {args} {w} {kind}"
        raise SystemExit(msg)
    return None


def sha256(path: Path) -> str:
    """Return the SHA-256 digest of a file."""
    with path.open("rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


DENSE_PERIODS = {"fv": (1,), "pv": (1,), "pmt": (1,), "rate": (0,),
                 "ipmt": (2,), "ppmt": (2,), "annuity_pv": (1,),
                 "annuity_fv": (1,), "growing_annuity_pv": (2,),
                 "sinking_fund_payment": (1,), "compound_amount": (3,)}
DENSE_SHAPES = {"add": (0, 1), "multiply": (0, 1, 2), "power": (0,),
                "determinant": (0,), "solve": (0,), "inverse": (0,),
                "is_row_stochastic": (0,), "distribution_after": (0,),
                "stationary_distribution": (0,), "fundamental_matrix": (0,),
                "expected_steps": (0,), "absorption_probabilities": (0, 1)}


def between(timing: tuple[str, int], a: Args, b: Args, count: int, seen: Seen) -> Iterator[Case]:
    """Interpolate distinct probes while preserving integer coordinates."""
    fn, w = timing
    integral = set(FUNCS[fn][3]) | set(DENSE_PERIODS.get(fn, ()))
    for j in range(1, count + 1):
        t = j / (count + 1)
        c = [x if x == y else (1 - t) * x + t * y for x, y in zip(a, b, strict=False)]
        c = [round(x) if i in integral else x for i, x in enumerate(c)]
        # A schedule samples an existing payment, so its period must exist.
        if fn == "schedule" and not 1 <= c[3] <= c[1]:
            continue
        key = (fn, w, tuple(c))
        if key not in seen:
            seen.add(key)
            yield fn, w, c


def dense_cases(base: Sequence[Case], density: int) -> Iterator[Case]:
    """Refine coordinate grids and same-shape samples, keeping original probes."""
    yield from base
    if density == 1:
        return
    seen = {(fn, w, tuple(a)) for fn, w, a in base}
    grids, samples = _dense_grids(base)
    for (fn, w, _i, left, right), grid_values in grids.items():
        values = sorted(grid_values)
        if len(values) < 2:
            continue
        extra, remainder = divmod((density - 1) * len(values), len(values) - 1)
        for j, (x, y) in enumerate(itertools.pairwise(values)):
            yield from between(
                (fn, w), [*left, x, *right], [*left, y, *right], extra + (j < remainder), seen
            )
    for (fn, w, _, _), values in samples.items():
        for a, b in itertools.pairwise(values):
            yield from between((fn, w), a, b, density - 1, seen)
    # A rectangular matrix shape can have just one sampled row. Interpolate
    # between its existing entry values rather than repeating that row.
    yield from _dense_rectangles(base, density, seen)


def _dense_grids(base: Sequence[Case]) -> tuple[dict, dict]:
    """Collect coordinate grids and samples without changing insertion order."""
    grids, samples = {}, {}
    for fn, w, a in base:
        if not all(isf(v) for v in a):
            continue
        fixed = DENSE_SHAPES.get(fn, ())
        shape = (fn, w, len(a), tuple(a[i] for i in fixed if i < len(a)))
        samples.setdefault(shape, []).append(a)
        for i in range(len(a)):
            if i not in fixed:
                key = (fn, w, i, tuple(a[:i]), tuple(a[i + 1:]))
                grids.setdefault(key, set()).add(a[i])
    return grids, samples


def _dense_rectangles(base: Sequence[Case], density: int, seen: Seen) -> Iterator[Case]:
    """Interpolate matrix entries when a shape has a single sample."""
    for fn, w, a in base:
        if fn not in ("add", "multiply") or not all(isf(v) for v in a):
            continue
        offset = 2 if fn == "add" else 3
        dims = a[:offset]
        expected = (2 * dims[0] * dims[1] if fn == "add"
                    else dims[0] * dims[1] + dims[1] * dims[2])
        if min(dims) < 1 or len(a) != offset + expected:
            continue
        entries = a[offset:]
        yield from between((fn, w), a, [*dims, *entries[1:], entries[0]], density - 1, seen)


def _arguments() -> tuple[argparse.Namespace, Path]:
    """Parse options and protect the canonical fixture directory."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out")
    ap.add_argument("--density", type=int, default=1)
    args = ap.parse_args()
    if args.density < 1:
        ap.error("--density must be a positive integer")
    if args.density > 1 and args.out is None:
        ap.error("--out is required when --density is greater than 1")
    args.out = args.out or "tests/fixtures"
    root = Path(__file__).absolute().parents[2]
    fixtures = (root / "tests" / "fixtures").resolve()
    output = Path(args.out).resolve()
    if args.density > 1 and output.is_relative_to(fixtures):
        ap.error("dense output must be outside tests/fixtures/")
    return args, root


def main() -> None:
    """Write both fixture files and their source manifest."""
    args, root = _arguments()
    mpmath.mp.dps = DPS
    Path(args.out).mkdir(parents=True, exist_ok=True)
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {numpy.__version__}; "
        f"numpy_financial not installed (no route X for the time-value functions); date {args.date}"
    )
    written = []
    for kind, name in (("f64", "finite.tsv"), ("f32", "finite_f32.tsv")):
        stats = {"overflow": 0, "dropped": 0}
        rows, counters = [], {}
        for fn, w, a in dense_cases(cases(), args.density):
            r = row(fn, w, a, kind, stats)
            if r is None:
                continue
            counters[fn] = counters.get(fn, 0) + 1
            rows.append([r[0], str(counters[fn]), *r[1:]])
        for fn in ("fv", "pv", "pmt"):
            if stats.get(f"naive_fail_{fn}", 0) == 0:
                msg = f"the naive form passes every {fn} row of the {kind} file"
                raise SystemExit(msg)
        path = Path(args.out) / name
        with path.open("w", encoding="utf-8", newline="\n") as fh:
            fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
            if args.density > 1:
                fh.write(f"# density: {args.density}\n")
            fh.write(
                f"# file: {kind} reference values; {len(rows)} rows; "
                f"route O: mpmath at {DPS} digits; "
                f"route S agrees within 1e-45 (relative)\n"
            )
            fh.writelines(f"# {rule}\n" for rule in RULES)
            fh.write(
                f"# rows with err:NoValue from overflow of the type: {stats['overflow']}; "
                "rows left out near "
                f"overflow: {stats['dropped']}\n"
            )
            fh.write("# rows where the naive form ((1 + r)^n - 1) / r fails the route O check: "
                     + ", ".join(f"{fn} {stats[f'naive_fail_{fn}']}" for fn in ("fv", "pv",
                         "pmt")) + "\n")
            fh.write("\t".join(COLUMNS) + "\n")
            for r in rows:
                fh.write("\t".join(r) + "\n")
        written.append((path, len(rows)))
        print(f"{path}: {len(rows)} rows; {stats}")
    with (Path(args.out) / "MANIFEST").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# sha256 of each fixture file and of the generator source; rows = data "
            "rows (0 for a source "
            "file). Written by tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py.\n"
        )
        for path, n in (*written, (Path(__file__).absolute(), 0)):
            fh.write(f"{sha256(path)}  {n}  {os.path.relpath(path.absolute(), root)}\n")


if __name__ == "__main__":
    main()
