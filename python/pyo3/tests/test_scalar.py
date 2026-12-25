# Copyright (c) 2026 Kevin J. Rice
"""Given both bindings, compare scalar results, schedules and error details."""

import struct
from collections.abc import Callable, Iterator
from pathlib import Path
from unittest import TestCase

import pytest
from pyrmathfinitemath import _ctypes_layer as ctypes_fm
from pyrmathfinitemath import _native_pyo3 as fm

ok = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[3]
FIELDS = ("status", "status_name", "name", "reason", "expected", "found")
INTEGERS = {
    "compound_amount": {2},
    "effective_rate": {1},
    "nominal_rate": {1},
    "balance_after": {1, 3},
    "total_interest": {1},
    "total_paid": {1},
    "straight_line": {2},
    "declining_balance": {2, 3},
    "double_declining_balance": {2, 3},
    "sum_of_years_digits": {2, 3},
}
TIMED = {"annuity_pv", "annuity_fv", "perpetuity", "sinking_fund_payment"}
MAX_SCHEDULE_PERIODS = 2000


def bits(value: object) -> object:
    """Return a comparable form: float bits, a list of them, or the value."""
    if isinstance(value, float):
        return struct.pack("d", value)
    if isinstance(value, list):
        return [bits(item) for item in value]
    if isinstance(value, fm.Period | ctypes_fm.Period):
        return (value.number, *(bits(getattr(value, f)) for f in FIELDS_OF_PERIOD))
    return value


FIELDS_OF_PERIOD = ("payment", "interest", "principal", "balance")


def compare(name: str, ctypes_call: Callable, pyo3_call: Callable) -> None:
    """Compare results bit for bit, or the error class and every detail field."""
    try:
        expected = ctypes_call(getattr(ctypes_fm, name))
    except ctypes_fm.FiniteMathError as error:
        with pytest.raises(getattr(fm, type(error).__name__)) as caught:
            pyo3_call(getattr(fm, name))
        for field in FIELDS:
            ok(getattr(caught.value, field) == getattr(error, field, 0))
    else:
        ok(bits(pyo3_call(getattr(fm, name))) == bits(expected))


def fixture_rows(suffix: str) -> Iterator[tuple[str, list[float], str]]:
    """Yield (function, args, when) for each data row of the fixture file."""
    path = ROOT / "tests" / "fixtures" / f"finite{suffix}.tsv"
    for line in path.read_text().splitlines():
        if line and not line.startswith(("#", "function")):
            row = line.split("\t")
            yield row[0], [float(value) for value in row[3].split(",") if value], row[2]


def scalar_arguments(
    name: str, args: list[float], when: str
) -> tuple[list[float | int], dict]:
    """Return positional arguments with integers and the ctypes/pyo3 `when` keywords."""
    values = [int(v) if i in INTEGERS.get(name, ()) else v for i, v in enumerate(args)]
    return values, {"when": 1 if when == "begin" else 0} if name in TIMED else {}


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_fixtures(suffix: str) -> None:
    """Given every scalar fixture row, when both run, then bits or errors agree."""
    for name, args, when in fixture_rows(suffix):
        if (
            name == "schedule"
            or name not in dir(fm)
            or name in {"fv", "pv", "pmt", "nper"}
        ):
            continue
        if name not in INTEGERS.keys() | TIMED | {
            "simple_interest",
            "continuous_amount",
            "time_to_multiple",
            "growing_annuity_pv",
            "growing_perpetuity",
        }:
            continue
        values, keywords = scalar_arguments(name, args, when)
        pyo3_keywords = (
            {"when": fm.When.BEGIN if keywords["when"] else fm.When.END}
            if keywords
            else {}
        )
        compare(
            name + suffix,
            lambda f, v=values, k=keywords: f(*v, **k),
            lambda f, v=values, k=pyo3_keywords: f(*v, **k),
        )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_schedule(suffix: str) -> None:
    """Given schedule rows and (0.01, 3, 1000), when both run, then Periods are equal."""
    cases = [(0.01, 3, 1000.0), (0.0, 2, 100.0), (-1.0, 3, 1.0), (0.01, 0, 1.0)]
    for name, args, _ in fixture_rows(suffix):
        if name == "schedule" and args[3] == 0 and args[1] <= MAX_SCHEDULE_PERIODS:
            cases.append((args[0], int(args[1]), args[2]))
    for case in cases:
        compare(
            "schedule" + suffix,
            lambda f, c=case: f(*c),
            lambda f, c=case: f(*c),
        )
    nper = 3
    periods = getattr(fm, "schedule" + suffix)(0.01, nper, 1000)
    ok(len(periods) == nper)
    ok(periods[0] == getattr(fm, "schedule" + suffix)(0.01, nper, 1000)[0])
    with pytest.raises(AttributeError):
        periods[0].balance = 1.0  # type: ignore[misc]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_documented_cases(suffix: str) -> None:
    """Given examples and invalid inputs, when both run, then bits or errors agree."""
    for name, args in (
        ("simple_interest", [1000, 0.05, 2]),
        ("simple_interest", [1000, 0.05, -2]),
        ("compound_amount", [1000, 0.05, 12, 10]),
        ("compound_amount", [1000, 0.05, 0, 10]),
        ("effective_rate", [0.06, 12]),
        ("nominal_rate", [-1, 12]),
        ("time_to_multiple", [0.07, 2]),
        ("straight_line", [1000, 100, 0]),
        ("declining_balance", [1000, 100, 5, 9]),
        ("balance_after", [0.01, 12, 1000, 13]),
        ("total_paid", [float("nan"), 12, 1000]),
        ("growing_perpetuity", [0.05, 0.05, 100]),
    ):
        compare(name + suffix, lambda f, a=args: f(*a), lambda f, a=args: f(*a))
    for when in (0, 1):
        compare(
            "annuity_pv" + suffix,
            lambda f, w=when: f(0.01, 12, 100, when=w),
            lambda f, w=when: f(
                0.01, 12, 100, when=fm.When.BEGIN if w else fm.When.END
            ),
        )
