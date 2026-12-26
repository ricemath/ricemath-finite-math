# Copyright (c) 2026 Kevin J. Rice
"""Whole loan and savings tasks in one call (ctypes over the C library).

Each function gives one frozen record. The schedule is not in the record: call ``schedule``.
Rates are percent a year. A caller with measured inputs uses the ``_u`` functions of the loan
functions, for example ``total_interest_u``.
"""

import ctypes
import datetime as dt
import inspect
from dataclasses import dataclass
from typing import Literal

from . import _native as c
from ._errors import check
from ._tvm import When

_U32 = ctypes.c_uint32
_D = ctypes.c_double
_ARGS = {
    "loan_summary": (
        "principal",
        "rate_percent_per_year",
        "payments_per_year",
        "payments",
        "year",
        "month",
        "day",
        "out",
    ),
    "loan_compare": ("a", "b", "out"),
    "extra_payment_effect": (
        "principal",
        "rate_percent_per_year",
        "payments_per_year",
        "payments",
        "extra_payment",
        "out",
    ),
    "savings_goal": (
        "target",
        "start_balance",
        "rate_percent_per_year",
        "deposits_per_year",
        "deposits",
        "when",
        "out",
    ),
}


class _Terms(ctypes.Structure):
    _fields_ = [
        ("principal", _D),
        ("rate_percent_per_year", _D),
        ("payments_per_year", _U32),
        ("payments", _U32),
        ("fees", _D),
    ]


class _SummaryOut(ctypes.Structure):
    _fields_ = [
        (n, _D)
        for n in (
            "payment",
            "total_paid",
            "total_interest",
            "first_interest",
            "first_principal",
        )
    ] + [("last_year", ctypes.c_int32), ("last_month", _U32), ("last_day", _U32)]


class _CompareOut(ctypes.Structure):
    _fields_ = [
        (n, _D)
        for n in (
            "payment_a",
            "payment_b",
            "total_cost_a",
            "total_cost_b",
            "payment_difference",
            "cost_difference",
        )
    ] + [("cheaper", ctypes.c_int32)]


class _ExtraOut(ctypes.Structure):
    _fields_ = [
        ("payment", _D),
        ("payments_before", _U32),
        ("payments_after", _U32),
        ("payments_saved", _U32),
        ("interest_before", _D),
        ("interest_after", _D),
        ("interest_saved", _D),
        ("last_payment_amount", _D),
    ]


class _GoalOut(ctypes.Structure):
    _fields_ = [
        (n, _D)
        for n in (
            "deposit",
            "total_deposits",
            "value_of_start",
            "interest_earned",
        )
    ] + [("reached_without_deposits", ctypes.c_int32)]


def _bind(name: str, *types: object) -> object:
    function = getattr(c.LIB, "rm_finite_" + name)
    function.argtypes = [*types, ctypes.POINTER(c.ErrorDetail)]
    function.restype = ctypes.c_int32
    return function


def _call(name: str, *args: object) -> None:
    detail = c.ErrorDetail()
    check(getattr(c.LIB, "rm_finite_" + name)(*args, ctypes.byref(detail)), _ARGS[name], detail)


_bind("loan_summary", _D, _D, _U32, _U32, ctypes.c_int32, _U32, _U32, ctypes.POINTER(_SummaryOut))
_bind("loan_compare", ctypes.POINTER(_Terms), ctypes.POINTER(_Terms), ctypes.POINTER(_CompareOut))
_bind("extra_payment_effect", _D, _D, _U32, _U32, _D, ctypes.POINTER(_ExtraOut))
_bind("savings_goal", _D, _D, _D, _U32, _U32, ctypes.c_int32, ctypes.POINTER(_GoalOut))


def _unsigned(name: str, value: int) -> int:
    """Return a count as a C unsigned 32-bit value or raise ``ValueError`` naming the argument."""
    if isinstance(value, bool) or not isinstance(value, int) or not 0 <= value < 2**32:
        message = f"{name} must be an integer in 0..2**32"
        raise ValueError(message)
    return value


@dataclass(frozen=True)
class LoanSummary:
    """The whole picture of one loan. Money is in one currency and is not rounded to cents.

    ``last_payment`` is the date of the last payment. The schedule is not in the record.
    """

    payment: float
    total_paid: float
    total_interest: float
    first_interest: float
    first_principal: float
    last_payment: dt.date


@dataclass(frozen=True)
class LoanTerms:
    """The terms of one loan: amount, rate in percent a year, payments a year, count and fees."""

    principal: float
    rate_percent_per_year: float
    payments_per_year: int
    payments: int
    fees: float = 0.0


@dataclass(frozen=True)
class LoanComparison:
    """Two loans compared; differences are ``b - a``; ``cheaper`` is first, second or equal."""

    payment_a: float
    payment_b: float
    total_cost_a: float
    total_cost_b: float
    payment_difference: float
    cost_difference: float
    cheaper: Literal["first", "second", "equal"]


@dataclass(frozen=True)
class ExtraPaymentEffect:
    """What an extra payment in each period changes: payments and interest before and after."""

    payment: float
    payments_before: int
    payments_after: int
    payments_saved: int
    interest_before: float
    interest_after: float
    interest_saved: float
    last_payment_amount: float


@dataclass(frozen=True)
class SavingsGoal:
    """The deposit that reaches a target, with the interest earned."""

    deposit: float
    total_deposits: float
    value_of_start: float
    interest_earned: float
    reached_without_deposits: bool


def loan_summary(
    principal: float,
    rate_percent_per_year: float,
    payments_per_year: int,
    payments: int,
    first_payment: dt.date,
) -> LoanSummary:
    """Tell you the whole picture of a loan in one record.

    Units: money in one currency; the rate in percent a year (6.4 is 6.4 %); ``payments_per_year``
    is 1, 2, 3, 4, 6, 12, 26 or 52. Raises ``InvalidInputError`` that names the argument.

    Example: ``loan_summary(principal=310000, rate_percent_per_year=6.4, payments_per_year=12,
    payments=360, first_payment=datetime.date(2027, 2, 1)).payment`` is 1939.068318709.
    """
    out = _SummaryOut()
    _call(
        "loan_summary",
        principal,
        rate_percent_per_year,
        _unsigned("payments_per_year", payments_per_year),
        _unsigned("payments", payments),
        first_payment.year,
        first_payment.month,
        first_payment.day,
        ctypes.byref(out),
    )
    last = dt.date(out.last_year, out.last_month, out.last_day)
    return LoanSummary(
        out.payment,
        out.total_paid,
        out.total_interest,
        out.first_interest,
        out.first_principal,
        last,
    )


def loan_compare(a: LoanTerms, b: LoanTerms) -> LoanComparison:
    """Tell you which of two loans costs less, with payments and total costs (fees included).

    Units: as ``loan_summary``; ``fees`` are paid once. Raises ``InvalidInputError`` that names the
    argument (``a`` or ``b`` terms are checked as ``principal``, ``payments`` and so on).

    Example: ``loan_compare(a=LoanTerms(200000, 6.0, 12, 360), b=LoanTerms(200000, 5.5, 12, 360,
    4000)).cheaper`` is ``"second"``.
    """
    ta, tb = (
        _Terms(
            t.principal,
            t.rate_percent_per_year,
            _unsigned("payments_per_year", t.payments_per_year),
            _unsigned("payments", t.payments),
            t.fees,
        )
        for t in (a, b)
    )
    out = _CompareOut()
    _call("loan_compare", ctypes.byref(ta), ctypes.byref(tb), ctypes.byref(out))
    cheaper = ("first", "second", "equal")[out.cheaper]
    return LoanComparison(
        out.payment_a,
        out.payment_b,
        out.total_cost_a,
        out.total_cost_b,
        out.payment_difference,
        out.cost_difference,
        cheaper,
    )  # type: ignore[arg-type]


def extra_payment_effect(
    principal: float,
    rate_percent_per_year: float,
    payments_per_year: int,
    payments: int,
    extra_payment: float,
) -> ExtraPaymentEffect:
    """Tell you how an extra payment in each period shortens a loan and saves interest.

    Units: money in one currency; the rate in percent a year. Raises ``InvalidInputError`` that
    names the argument.

    Example: ``extra_payment_effect(principal=310000, rate_percent_per_year=6.4,
    payments_per_year=12, payments=360, extra_payment=300).payments_saved`` is 107.
    """
    out = _ExtraOut()
    _call(
        "extra_payment_effect",
        principal,
        rate_percent_per_year,
        _unsigned("payments_per_year", payments_per_year),
        _unsigned("payments", payments),
        extra_payment,
        ctypes.byref(out),
    )
    return ExtraPaymentEffect(
        out.payment,
        out.payments_before,
        out.payments_after,
        out.payments_saved,
        out.interest_before,
        out.interest_after,
        out.interest_saved,
        out.last_payment_amount,
    )


def savings_goal(*args: float, **named: float | When) -> SavingsGoal:
    """Tell you the deposit that reaches a savings target, with the interest earned.

    Units: money in one currency; the rate in percent a year; ``when`` is ``When.END`` or
    ``When.BEGIN``. Raises ``InvalidInputError`` that names the argument.

    Example: ``savings_goal(target=20000, start_balance=2000, rate_percent_per_year=3.0,
    deposits_per_year=12, deposits=60).deposit`` is 273.436431953.
    """
    bound = _GOAL_SIGNATURE.bind(*args, **named)
    bound.apply_defaults()
    target, start_balance, rate_percent_per_year, deposits_per_year, deposits, when = (
        bound.arguments.values()
    )
    out = _GoalOut()
    _call(
        "savings_goal",
        target,
        start_balance,
        rate_percent_per_year,
        _unsigned("deposits_per_year", deposits_per_year),
        _unsigned("deposits", deposits),
        int(when),
        ctypes.byref(out),
    )
    return SavingsGoal(
        out.deposit,
        out.total_deposits,
        out.value_of_start,
        out.interest_earned,
        bool(out.reached_without_deposits),
    )


# Six inputs, as in the stub file: the signature is declared here so that the names stay keywords.
_GOAL_SIGNATURE = inspect.Signature(
    [
        inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=t)
        for n, t in (
            ("target", float),
            ("start_balance", float),
            ("rate_percent_per_year", float),
            ("deposits_per_year", int),
            ("deposits", int),
        )
    ]
    + [inspect.Parameter("when", inspect.Parameter.POSITIONAL_OR_KEYWORD, default=When.END)]
)
savings_goal.__signature__ = _GOAL_SIGNATURE  # type: ignore[attr-defined]
