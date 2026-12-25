# Copyright (c) 2026 Kevin J. Rice
"""Given dated cash flows, replay tests/fixtures/dated.tsv and one invalid input."""

import datetime
import math
from pathlib import Path

import pyrmathfinitemath as fm
import pytest

ROOT = Path(__file__).resolve().parents[2]
EPS = 2.220446049250313e-16


def rows(kind: str) -> list[list[float]]:
    """Read the rows of one kind of the reference file in place."""
    lines = (ROOT / "tests/fixtures/dated.tsv").read_text().splitlines()
    return [
        [float(v) for v in line.split("\t")[1:]]
        for line in lines
        if line.startswith(kind + "\t")
    ]


def test_xnpv_rows() -> None:
    """Given xnpv rows, when replayed, then within 64 eps of the scale (tests/dated.rs)."""
    data = rows("xnpv")
    assert len(data) >= 21
    for v in data:
        k = int(v[1])
        amounts, days = v[2 : 2 + k], [int(d) for d in v[2 + k : 2 + 2 * k]]
        want, scale = v[2 + 2 * k], v[3 + 2 * k]
        got = fm.xnpv(v[0], amounts, days)
        assert abs(got - want) <= 64 * EPS * scale
        years = [d / 365.0 for d in days]
        assert abs(fm.npv_dated(v[0], amounts, years) - want) <= 64 * EPS * scale
        dates = (
            [datetime.date.fromordinal(d) for d in days if d > 0]
            if min(days) > 0
            else None
        )
        if dates:
            assert fm.xnpv(v[0], amounts, dates) == got


def test_xirr_rows() -> None:
    """Given xirr rows, when replayed, then within 64 times the rounding the sum allows."""
    data = rows("xirr")
    assert len(data) >= 18
    for v in data:
        k = int(v[0])
        amounts, days = v[1 : 1 + k], [int(d) for d in v[1 + k : 1 + 2 * k]]
        root, scale, slope = v[1 + 2 * k : 4 + 2 * k]
        x = 1 + root
        allowed = max(EPS * scale / abs(slope) * x, EPS * x)
        assert abs(fm.xirr(amounts, days, 0.1) - root) <= 64 * allowed


def test_dates_and_time_of_day() -> None:
    """Given dates and date-times, when valued, then the time of day is cut."""
    a = [-100.0, 110.0]
    day = datetime.date(2026, 1, 1)
    plain = fm.xnpv(0.1, a, [day, datetime.date(2027, 1, 1)])
    timed = fm.xnpv(
        0.1,
        a,
        [datetime.datetime(2026, 1, 1, 23, 59), datetime.datetime(2027, 1, 1, 1)],
    )
    assert plain == timed
    assert math.isclose(plain, 0.0, abs_tol=1e-9)


def test_other_functions() -> None:
    """Given a one-year flow, when asked, then roots, uncertainty and f32 agree."""
    a, d = [-100.0, 110.0], [0, 365]
    assert fm.xirr_all(a, d, -0.5, 5.0) == pytest.approx([0.1], abs=1e-9)
    value, std = fm.xirr_u(a, [1.0, 1.0], d)
    assert value == pytest.approx(0.1, abs=1e-9)
    assert std > 0
    value, std = fm.xnpv_u(0.1, 0.0, a, [1.0, 1.0], d)
    assert abs(value) < 1e-9
    assert std > 0
    assert abs(fm.xnpv_f32(0.1, a, d)) < 1e-3
    assert abs(fm.xnpv_with(0.1, a, [0, 360], 360.0)) < 1e-9
    assert fm.irr_dated(a, [0.0, 1.0]) == pytest.approx(0.1, abs=1e-9)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_input(suffix: str) -> None:
    """Given a day before the first day, when called, then InvalidInputError names day_numbers."""
    with pytest.raises(fm.InvalidInputError) as caught:
        getattr(fm, "xnpv" + suffix)(0.1, [-100.0, 110.0], [10, 5])
    assert caught.value.name == "day_numbers"
    with pytest.raises(fm.LengthMismatchError):
        getattr(fm, "xnpv" + suffix)(0.1, [-100.0, 110.0], [10])


def test_readme_example() -> None:
    """Given the example of python/README.md, when run, then the page shows its output."""
    amounts, days = [-10000, 2750, 4250, 3250, 2750], [0, 60, 303, 411, 456]
    page = (ROOT / "python/README.md").read_text()
    assert f"{fm.xnpv(0.09, amounts, days):.6f}" in page
    assert f"{fm.xirr(amounts, days):.6f}" in page
