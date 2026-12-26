# Copyright (c) 2026 Kevin J. Rice
"""Given the whole-task functions, check the worked examples, the C results and bad inputs."""

import datetime as dt
import math

import pyrmathfinitemath as fm
import pytest


def close(got: float, want: float, tol: float = 1e-9) -> None:
    """Assert a relative difference of at most tol."""
    assert abs(got - want) <= tol * abs(want), (got, want)


def test_loan_summary_examples() -> None:
    """Given the worked loans, when summarised, then the fields agree to 1e-9."""
    s = fm.loan_summary(
        principal=310000,
        rate_percent_per_year=6.4,
        payments_per_year=12,
        payments=360,
        first_payment=dt.date(2027, 2, 1),
    )
    close(s.payment, 1939.068318709)
    close(s.total_paid, 698064.594735223)
    close(s.first_interest, 1653.333333333)
    assert s.last_payment == dt.date(2057, 1, 1)
    t = fm.loan_summary(
        principal=18000,
        rate_percent_per_year=7.9,
        payments_per_year=12,
        payments=60,
        first_payment=dt.date(2027, 1, 31),
    )
    assert t.last_payment == dt.date(2031, 12, 31)
    assert s.total_interest == fm.total_interest(0.064 / 12, 360, 310000)
    with pytest.raises(AttributeError):
        s.payment = 1.0  # type: ignore[misc]


def test_loan_compare_example() -> None:
    """Given two loans, when compared, then the second is cheaper by the stated amount."""
    c = fm.loan_compare(
        a=fm.LoanTerms(200000, 6.0, 12, 360, 0), b=fm.LoanTerms(200000, 5.5, 12, 360, 4000)
    )
    close(c.payment_difference, -63.523047612)
    close(c.cost_difference, -18868.297140145)
    assert c.cheaper == "second"


def test_extra_payment_and_goal_examples() -> None:
    """Given the worked examples, when called, then counts and amounts agree."""
    e = fm.extra_payment_effect(
        principal=310000,
        rate_percent_per_year=6.4,
        payments_per_year=12,
        payments=360,
        extra_payment=300,
    )
    assert (e.payments_after, e.payments_saved) == (253, 107)
    close(e.interest_saved, 133600.3868266)
    g = fm.savings_goal(
        target=20000,
        start_balance=2000,
        rate_percent_per_year=3.0,
        deposits_per_year=12,
        deposits=60,
    )
    close(g.deposit, 273.436431953)
    z = fm.savings_goal(
        target=10000,
        start_balance=0,
        rate_percent_per_year=0.0,
        deposits_per_year=12,
        deposits=40,
        when=fm.When.END,
    )
    assert z.deposit == 250.0
    assert z.interest_earned == 0.0
    assert not z.reached_without_deposits


def test_invalid_input_names_the_argument() -> None:
    """Given NaN or a bad frequency, when called, then the error names the argument."""
    with pytest.raises(fm.InvalidInputError) as info:
        fm.extra_payment_effect(
            principal=math.nan,
            rate_percent_per_year=6.0,
            payments_per_year=12,
            payments=12,
            extra_payment=1,
        )
    assert "principal" in str(info.value)
    with pytest.raises(fm.InvalidInputError) as info:
        fm.savings_goal(
            target=100, start_balance=0, rate_percent_per_year=1, deposits_per_year=5, deposits=10
        )
    assert "deposits_per_year" in str(info.value)
    with pytest.raises(ValueError, match="payments"):
        fm.loan_summary(
            principal=1,
            rate_percent_per_year=1,
            payments_per_year=12,
            payments=-1,
            first_payment=dt.date(2027, 1, 1),
        )
