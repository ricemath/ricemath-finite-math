# Copyright (c) 2026 Kevin J. Rice
"""Given both bindings, compare time-value results and error details."""

import struct
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_finite_math as ctypes_fm
import ricemath_finite_math_pyo3 as fm

ok = TestCase().assertTrue
FUNCTIONS = ("fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt")
ROOT = Path(__file__).resolve().parents[3]


def compare(name: str, args: list[float | int], when: int) -> None:
    """Compare widened result bits or the complete applicable error details."""
    timing = fm.When.BEGIN if when else fm.When.END
    try:
        expected = getattr(ctypes_fm, name)(*args, when=when)
    except ctypes_fm.FiniteMathError as error:
        with pytest.raises(getattr(fm, type(error).__name__)) as caught:
            getattr(fm, name)(*args, when=timing)
        for field in ("status", "status_name", "name", "reason", "expected", "found"):
            ok(getattr(caught.value, field) == getattr(error, field, 0))
    else:
        actual = getattr(fm, name)(*args, when=timing)
        ok(struct.pack("d", actual) == struct.pack("d", expected))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_fixtures(suffix: str) -> None:
    """Given every time-value fixture, when both run, then bits or errors agree."""
    path = ROOT / "tests" / "fixtures" / f"finite{suffix}.tsv"
    for line in path.read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        row = line.split("\t")
        if row[0] not in FUNCTIONS:
            continue
        args = [float(value) for value in row[3].split(",")]
        if row[0] in {"ipmt", "ppmt"}:
            args[1] = int(args[1])
        compare(row[0] + suffix, args, int(row[2] == "begin"))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_documented_cases(suffix: str) -> None:
    """Given the ctypes examples, when both run, then result bits agree."""
    for name, args in [
        ("fv", [0.05 / 12, 120, -100, -100]),
        ("pmt", [0.075 / 12, 180, 200000, 0]),
        ("pv", [0.01, 12, -100, 0]),
        ("nper", [0.005, -150, 8000, 0]),
        ("rate", [120, -100, 8000, 0]),
        ("ipmt", [0.005, 2, 120, 8000, 0]),
        ("ppmt", [0.005, 2, 120, 8000, 0]),
    ]:
        for when in (0, 1):
            compare(name + suffix, args, when)


@pytest.mark.parametrize("name", ["ipmt", "ppmt", "ipmt_f32", "ppmt_f32"])
@pytest.mark.parametrize("per", [-1, 2**32])
def test_period_overflow(name: str, per: int) -> None:
    """Given an integer outside u32, when converted, then raise OverflowError."""
    with pytest.raises(OverflowError):
        getattr(fm, name)(0, per, 12, 100, 0)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_details(suffix: str) -> None:
    """Given invalid inputs, when called, then typed errors retain core details."""
    for name, args in [
        ("fv", [-1, 12, -100, -100]),
        ("pmt", [0, 0, 100, 0]),
        ("fv", [1, 2000, -1, -1]),
        ("rate", [12, 1, 1, 1]),
        ("ipmt", [0, 0, 12, 100, 0]),
        ("ppmt", [0, 13, 12, 100, 0]),
        ("fv", [float("nan"), 12, -100, -100]),
        ("pv", [0, float("inf"), -100, 0]),
        ("fv", [0, 1, 0, 1e39]),
    ]:
        compare(name + suffix, args, 0)
