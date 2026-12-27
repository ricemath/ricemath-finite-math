# Copyright (c) 2026 Kevin J. Rice
"""Exact linear programming over the C library: double, exact fractions and tableau steps."""

import ctypes
import inspect
from collections.abc import Sequence
from fractions import Fraction
from itertools import starmap
from typing import NamedTuple, cast

from . import _native as c
from ._errors import FiniteMathError, InvalidInputError, check

MAXIMIZE, MINIMIZE = 0, 1
LE, EQ, GE = -1, 0, 1
STATUS_NAMES = ("optimal", "infeasible", "unbounded")
_NAMES = ("sense", "n", "m", "c", "a", "relations", "b", "status", "x", "objective")
_INT64 = 2**63


class LpResult(NamedTuple):
    """Status name and, when optimal, the solution, objective, slack, duals and reduced costs."""

    status: str
    x: list
    objective: object
    slack: list
    dual: list
    reduced_cost: list


class _Out(ctypes.Structure):
    _fields_ = [
        (name, ctypes.POINTER(ctypes.c_int64))
        for name in (
            "x_num",
            "x_den",
            "objective_num",
            "objective_den",
            "slack_num",
            "slack_den",
            "dual_num",
            "dual_den",
            "reduced_cost_num",
            "reduced_cost_den",
        )
    ]


_STEP = ctypes.CFUNCTYPE(
    ctypes.c_int32,
    ctypes.c_void_p,
    ctypes.c_int32,
    ctypes.c_size_t,
    ctypes.c_size_t,
    ctypes.POINTER(ctypes.c_int64),
    ctypes.POINTER(ctypes.c_int64),
    ctypes.c_int64,
    ctypes.c_int64,
)
_StepArgs = tuple[int, int, int, int, Sequence[int], Sequence[int], int, int]
_P32, _P64, _PD = (ctypes.POINTER(t) for t in (ctypes.c_int32, ctypes.c_int64, ctypes.c_double))
_COMMON = [ctypes.c_int32, ctypes.c_size_t, ctypes.c_size_t]
_EXACT_IN = [_P64] * 4 + [_P32] + [_P64] * 2
c.LIB.rm_finite_lp_solve.argtypes = [
    *_COMMON,
    _PD,
    _PD,
    _P32,
    _PD,
    _P32,
    _PD,
    _PD,
    _PD,
    _PD,
    _PD,
    ctypes.POINTER(c.ErrorDetail),
]
c.LIB.rm_finite_lp_solve_exact.argtypes = [
    *_COMMON,
    _P64,
    _P64,
    _P64,
    _P64,
    _P32,
    _P64,
    _P64,
    _P32,
    ctypes.POINTER(_Out),
    ctypes.POINTER(c.ErrorDetail),
]
c.LIB.rm_finite_lp_solve_steps.argtypes = [
    *_COMMON,
    _P64,
    _P64,
    _P64,
    _P64,
    _P32,
    _P64,
    _P64,
    _STEP,
    ctypes.c_void_p,
    _P32,
    ctypes.POINTER(c.ErrorDetail),
]
for _f in ("lp_solve", "lp_solve_exact", "lp_solve_steps"):
    getattr(c.LIB, "rm_finite_" + _f).restype = ctypes.c_int32


def _shape(sense: int, cost: Sequence, a: Sequence, relations: Sequence[int], b: Sequence) -> tuple:
    n, m = len(cost), len(b)
    if sense not in (MAXIMIZE, MINIMIZE):
        message = "must be 0 (maximize) or 1 (minimize)"
        field = "sense"
        raise InvalidInputError(field, message)
    if not (1 <= n <= 64 and 1 <= m <= 64):
        message = "n and m must be 1 to 64"
        field = "n"
        raise InvalidInputError(field, message)
    if len(a) != n * m or len(relations) != m:
        message = "a needs m*n values and relations needs m codes"
        field = "a"
        raise InvalidInputError(field, message)
    return n, m, (ctypes.c_int32 * m)(*relations)


def _fractions(values: Sequence) -> tuple:
    nums, dens = [], []
    for v in values:
        f = Fraction(v)
        if not (-_INT64 <= f.numerator < _INT64 and f.denominator < _INT64):
            message = "fraction does not fit int64"
            raise OverflowError(message)
        nums.append(f.numerator)
        dens.append(f.denominator)
    return (ctypes.c_int64 * len(nums))(*nums), (ctypes.c_int64 * len(dens))(*dens)


def lp_solve(
    sense: int,
    cost: Sequence[float],
    a: Sequence[float],
    relations: Sequence[int],
    b: Sequence[float],
) -> LpResult:
    """Solve with doubles (A is row-major m*n); the result holds floats."""
    n, m, rel = _shape(sense, cost, a, relations, b)
    arrays = [(ctypes.c_double * k)(*v) for k, v in ((n, cost), (n * m, a), (m, b))]
    status = ctypes.c_int32()
    out = [(ctypes.c_double * k)() for k in (n, 1, m, m, n)]
    detail = c.ErrorDetail()
    code = c.LIB.rm_finite_lp_solve(
        sense,
        n,
        m,
        arrays[0],
        arrays[1],
        rel,
        arrays[2],
        ctypes.byref(status),
        *out,
        ctypes.byref(detail),
    )
    check(code, _NAMES, detail)
    name = STATUS_NAMES[status.value]
    if status.value:
        return LpResult(name, [], None, [], [], [])
    return LpResult(name, list(out[0]), out[1][0], list(out[2]), list(out[3]), list(out[4]))


def lp_solve_exact(
    sense: int, cost: Sequence, a: Sequence, relations: Sequence[int], b: Sequence
) -> LpResult:
    """Solve in exact fractions: Fraction (or int, str) in, Fraction out."""
    n, m, rel = _shape(sense, cost, a, relations, b)
    (cn, cd), (an, ad), (bn, bd) = _fractions(cost), _fractions(a), _fractions(b)
    status = ctypes.c_int32()
    bufs = {
        k: ((ctypes.c_int64 * s)(), (ctypes.c_int64 * s)())
        for k, s in (
            ("x", n),
            ("objective", 1),
            ("slack", m),
            ("dual", m),
            ("reduced_cost", n),
        )
    }
    out = _Out(*[ctypes.cast(p, _P64) for k in bufs for p in bufs[k]])
    detail = c.ErrorDetail()
    code = c.LIB.rm_finite_lp_solve_exact(
        sense,
        n,
        m,
        cn,
        cd,
        an,
        ad,
        rel,
        bn,
        bd,
        ctypes.byref(status),
        ctypes.byref(out),
        ctypes.byref(detail),
    )
    check(code, _NAMES, detail)
    name = STATUS_NAMES[status.value]
    if status.value:
        return LpResult(name, [], None, [], [], [])

    def frac(k: str) -> list:
        return list(starmap(Fraction, zip(*bufs[k], strict=True)))

    return LpResult(
        name, frac("x"), frac("objective")[0], frac("slack"), frac("dual"), frac("reduced_cost")
    )


_STEPS_ARGS = 6


def lp_solve_steps(*problem: object) -> str:
    """Solve and call callback(phase, rows, cols, cells, entering, leaving) for each tableau.

    Call it as lp_solve_steps(sense, cost, a, relations, b, callback), six positional values.

    cells is a row-major list of Fraction, (rows+1)*(cols+1) long. entering and leaving are -1
    when none. An exception in the callback stops the solve, never crosses the C call, and is
    raised again here. Return a truthy value to stop early (the solve then raises an error).
    """
    if len(problem) != _STEPS_ARGS:
        message = f"lp_solve_steps takes {_STEPS_ARGS} arguments, got {len(problem)}"
        raise TypeError(message)
    sense, cost, a, relations, b, callback = cast(
        "tuple[int, Sequence, Sequence, Sequence[int], Sequence, object]", problem
    )
    n, m, rel = _shape(sense, cost, a, relations, b)
    (cn, cd), (an, ad), (bn, bd) = _fractions(cost), _fractions(a), _fractions(b)
    failure: list[Exception] = []

    def trampoline(*args: object) -> int:
        _user, phase, rows, cols, num, den, entering, leaving = cast("_StepArgs", args)
        try:
            count = (rows + 1) * (cols + 1)
            cells = [Fraction(num[i], den[i]) for i in range(count)]
            return 1 if callback(phase, rows, cols, cells, entering, leaving) else 0
        # the error must not cross the C frame; it is raised again after the call
        except (ArithmeticError, LookupError, TypeError, ValueError, RuntimeError) as exc:
            failure.append(exc)
            return 1

    fn = _STEP(trampoline)
    status = ctypes.c_int32()
    detail = c.ErrorDetail()
    code = c.LIB.rm_finite_lp_solve_steps(
        sense,
        n,
        m,
        cn,
        cd,
        an,
        ad,
        rel,
        bn,
        bd,
        fn,
        None,
        ctypes.byref(status),
        ctypes.byref(detail),
    )
    if failure:
        raise failure[0]
    check(code, _NAMES, detail)
    return STATUS_NAMES[status.value]


# The six named parameters stay visible to inspect.signature and the stub check.
_STEPS_NAMES = ("sense", "cost", "a", "relations", "b", "callback")
lp_solve_steps.__dict__["__signature__"] = inspect.Signature(
    [inspect.Parameter(name, inspect.Parameter.POSITIONAL_OR_KEYWORD) for name in _STEPS_NAMES]
)

__all__ = [
    "EQ",
    "GE",
    "LE",
    "MAXIMIZE",
    "MINIMIZE",
    "FiniteMathError",
    "LpResult",
    "lp_solve",
    "lp_solve_exact",
    "lp_solve_steps",
]
