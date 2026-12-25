# Copyright (c) 2026 Kevin J. Rice
"""Replay the bond and day count reference files through the Python functions."""

import sys
from fractions import Fraction
from pathlib import Path

import pyrmathfinitemath as fm
import pytest

EPS = sys.float_info.epsilon
FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures"


def rows(file: str, kind: str) -> list[list[str]]:
    """Return the fields of every row of one kind."""
    lines = (FIXTURES / file).read_text().splitlines()
    return [line.split("\t")[1:] for line in lines if line.startswith(kind + "\t")]


def date(fields: list[int]) -> fm.Date:
    """Return three integers as a date."""
    return (fields[0], fields[1], fields[2])


def rel(y: float, o: float) -> float:
    """Return the relative error."""
    return abs(y - o) / max(abs(o), 1e-300)


def test_price_and_duration_replay() -> None:
    """Price within 16 eps, duration measures within 256 eps."""
    data = rows("bonds.tsv", "price")
    assert len(data) > 150
    for r in data:
        v = [float(x) for x in r]
        b = (v[0], v[1], int(v[2]), int(v[3]), v[4], v[5])
        p = fm.bond_price(*b, v[6])
        assert all(rel(y, o) <= 16 * EPS for y, o in zip(p, v[7:10], strict=True)), r
        d = fm.bond_duration(*b, v[6])
        assert all(rel(y, o) <= 256 * EPS for y, o in zip(d, v[10:14], strict=True)), r


def test_yield_and_zero_coupon_replay() -> None:
    """Yields within 16 eps of the condition scale."""
    for r in rows("bonds.tsv", "yield"):
        v = [float(x) for x in r]
        b = (v[0], v[1], int(v[2]), int(v[3]), v[4], v[5])
        y = fm.bond_yield(v[6], *b)
        scale = abs(v[7]) + 1.0 / fm.bond_duration(*b, v[7]).modified
        assert abs(y - v[7]) <= 16 * EPS * scale, r
    zeros = rows("bonds.tsv", "zero")
    assert zeros
    for r in zeros:
        face, freq, years, y, price, want = (float(x) for x in r)
        assert rel(fm.zero_coupon_price(face, y, int(freq), years), price) <= 16 * EPS
        got = fm.zero_coupon_yield(price, face, int(freq), years)
        assert abs(got - want) <= 16 * EPS * (abs(want) + 1.0 / years)


def test_day_count_replay() -> None:
    """Whole-number fractions equal the reference; the factor is within 4 eps."""
    pairs = rows("daycount.tsv", "pair")
    assert len(pairs) == 2000
    for r in pairs:
        d = [int(x) for x in r[:7]]
        a, b = date(d[0:3]), date(d[3:6])
        assert fm.days_between(a, b) == d[6]
        for code, text in enumerate(r[7:13]):
            f = fm.day_count_factor(a, b, code)
            want = Fraction(text)
            assert Fraction(f.numerator, f.denominator) == want, r
            assert abs(f.factor - float(want)) <= 4 * EPS * abs(float(want))
    icma = rows("daycount.tsv", "icma")
    assert len(icma) == 300
    for r in icma:
        d = [int(x) for x in r[:10]]
        f = fm.day_count_factor(
            date(d[0:3]),
            date(d[3:6]),
            fm.Convention.ACTUAL_ACTUAL_ICMA,
            date(d[6:9]),
            d[9],
        )
        assert Fraction(f.numerator, f.denominator) == Fraction(r[10])


def test_invalid_input_and_leap_year() -> None:
    """A zero frequency, a bad date and a bad convention raise InvalidInputError."""
    with pytest.raises(fm.InvalidInputError):
        fm.bond_price(100.0, 0.05, 0, 10, 100.0, 1.0, 0.04)
    with pytest.raises(fm.InvalidInputError):
        fm.days_between((2023, 2, 30), (2023, 3, 1))
    with pytest.raises(fm.InvalidInputError):
        fm.day_count_factor((2023, 1, 1), (2023, 2, 1), 9)
    with pytest.raises(ValueError, match="frequency"):
        fm.zero_coupon_price(100.0, 0.05, -1, 1.0)
    assert fm.is_leap_year(2024)
    assert not fm.is_leap_year(1900)
    assert fm.bond_price_f32(100.0, 0.05, 1, 1, 100.0, 1.0, 0.0).dirty == pytest.approx(
        105.0, rel=1e-6
    )
