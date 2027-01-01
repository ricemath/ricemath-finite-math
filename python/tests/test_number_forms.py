# Copyright (c) 2026 Kevin J. Rice
"""Given typed real arguments, verify dispatch without changing float results."""

from fractions import Fraction

import pyrmathfinitemath as fm
import pytest


def test_checked_integer() -> None:
    """Given an inexact integer, when mixed with floats, then reject rounding."""
    with pytest.raises(ValueError, match="representable"):
        fm.simple_interest(2**53 + 1, 0.05, 2.0)


def test_ratio_and_bool() -> None:
    """Given exact inputs, when dispatched, then retain the ratio or reject bool."""
    assert fm.simple_interest(100, Fraction(1, 20), 2) == fm.simple_interest(100.0, 0.05, 2.0)
    with pytest.raises(TypeError, match="bool"):
        fm.simple_interest(principal=True, rate=0.05, time=2.0)
