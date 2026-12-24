# Copyright (c) 2026 Kevin J. Rice
"""Given an offline measured-number class, check uncertain inputs on plain Python functions."""

import math
import sys
import warnings

import pyrmathfinitemath as fm
import pytest


class Lin:
    """A linear form: nominal plus coefficients on independent unit sources."""

    def __init__(self, nominal: float, terms: dict) -> None:
        """Keep the nominal value and the source coefficients."""
        self.nominal, self.terms = nominal, terms

    @property
    def std_dev(self) -> float:
        """Return the root of the sum of squares."""
        return math.sqrt(sum(v * v for v in self.terms.values()))

    def __add__(self, other: "float | Lin") -> "Lin":
        """Add a number or a form."""
        o = other if isinstance(other, Lin) else Lin(other, {})
        keys = self.terms.keys() | o.terms.keys()
        terms = {k: self.terms.get(k, 0.0) + o.terms.get(k, 0.0) for k in keys}
        return Lin(self.nominal + o.nominal, terms)

    __radd__ = __add__

    def __sub__(self, other: "float | Lin") -> "Lin":
        """Subtract a number or a form."""
        return self + (-1.0) * other if isinstance(other, Lin) else self + (-other)

    def __rmul__(self, scale: float) -> "Lin":
        """Scale the form."""
        return Lin(self.nominal * scale, {k: v * scale for k, v in self.terms.items()})

    def covariance(self, other: "Lin") -> float:
        """Return the covariance with another form."""
        return sum(v * other.terms.get(k, 0.0) for k, v in self.terms.items())


def source(nominal: float, std_dev: float, name: str) -> Lin:
    """Return one measured input with its own independent source."""
    return Lin(nominal, {name: std_dev})


def test_plain_calls_unchanged() -> None:
    """Given plain numbers, when called, then bits, errors and imports are as before."""
    assert isinstance(fm.fv(0.05, 10, -100, -1000), float)
    assert "pyrmathuncertain" not in sys.modules
    with pytest.raises(fm.InvalidInputError):
        fm.fv(-2, 10, -1, -1)
    with pytest.raises(Exception, match="argument"):
        fm.fv("x", 10, -1, -1)  # type: ignore[arg-type]


def test_measured_matches_derivative() -> None:
    """Given a measured rate, when fv runs, then nominal bits match and sd is the slope."""
    rate = source(0.05, 0.01, "r")
    result = fm.fv(rate, 10, -100, -1000)
    assert result.nominal == fm.fv(0.05, 10, -100, -1000)
    step = 1e-6
    slope = (
        fm.fv(0.05 + step, 10, -100, -1000) - fm.fv(0.05 - step, 10, -100, -1000)
    ) / (2 * step)
    assert result.std_dev == pytest.approx(abs(slope) * 0.01, rel=1e-5)
    other = fm.simple_interest(1000, source(0.05, 0.01, "r"), 2)
    assert other.std_dev == pytest.approx(1000 * 2 * 0.01, rel=1e-12)
    assert fm.fv_f32(rate, 10, -100, -1000).nominal == fm.fv_f32(0.05, 10, -100, -1000)


def test_correlation_preserved_across_calls() -> None:
    """Given one measured input used twice, when results are subtracted, then sd is zero."""
    rate = source(0.05, 0.01, "r")
    first = fm.fv(rate, 10, -100, -1000)
    assert (first - fm.fv(rate, 10, -100, -1000)).std_dev == 0.0  # pyright: ignore[reportOperatorIssue]
    both = fm.fv(rate, 10, -100, rate)
    assert both.std_dev > 0
    pair = fm.simple_interest(1000, rate, 2) - fm.simple_interest(1000, rate, 3)  # pyright: ignore[reportOperatorIssue]
    assert pair.std_dev == pytest.approx(1000 * 0.01, rel=1e-12)


def test_covariance_reaches_c() -> None:
    """Given two correlated objects, when called, then the sd differs from independence."""
    a, b = Lin(0.05, {"s": 0.01}), Lin(0.05, {"s": 0.01})
    correlated = fm.simple_interest(1000, a, 2).std_dev
    c = fm.annuity_pv(a, b, 100.0)
    independent = fm.annuity_pv(a, source(10, 0.0, "z"), 100.0)
    assert c.std_dev != independent.std_dev
    assert correlated > 0


def test_named_errors() -> None:
    """Given bad std_dev, bad nominal or no value, when called, then named errors raise."""
    with pytest.raises(fm.InvalidInputError, match="std_dev of rate"):
        fm.fv(_bad_sd(), 10, -1, -1)
    with pytest.raises(fm.InvalidInputError, match="rate"):
        fm.fv(source(-2.0, 0.1, "r"), 10, -1, -1)


class _bad_sd:
    """A measured object with a negative standard deviation."""

    nominal, std_dev = 0.05, -1.0


def test_near_limit_warning() -> None:
    """Given a seam, when called, then a NearLimitWarning names the input."""
    assert issubclass(fm.NearLimitWarning, UserWarning)
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        fm.double_declining_balance(source(1000.0, 1.0, "c"), 0.0, 2, 1)
    assert all(issubclass(w.category, UserWarning) for w in seen)


def test_records_and_batches() -> None:
    """Given unavailable outputs, then None fields; given measured arrays, then TypeError."""
    from pyrmathfinitemath import _uncertain

    got = _uncertain.record({"a": 1.0}, {"b": "no sd"})
    assert got.b is None  # pyright: ignore[reportAttributeAccessIssue]
    assert got.unavailable == {"b": "no sd"}
    assert "no sd" in repr(got)
    with pytest.raises(fm.NoValueError):
        _uncertain.record({}, {"b": "no sd"})
    with pytest.raises(TypeError, match="batch arrays"):
        fm.npv(0.1, [source(1.0, 0.1, "x"), 2.0])  # pyright: ignore[reportArgumentType]
    with pytest.raises(TypeError, match="batch arrays"):
        fm.determinant(1, [source(1.0, 0.1, "x")])  # pyright: ignore[reportArgumentType]
