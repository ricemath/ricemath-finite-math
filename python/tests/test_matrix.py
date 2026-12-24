# Copyright (c) 2026 Kevin J. Rice
"""Given matrix examples and invalid shapes, verify both public precisions."""

import struct
from unittest import TestCase

import pyrmathfinitemath as fm
import pytest
from pyrmathfinitemath import _native as c
from test_replay import MATRICES, invoke, rows

eq = TestCase().assertEqual


@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_matrix_bits(precision: str) -> None:
    """Given one fixture case per matrix function, when run, then match Rust bits."""
    seen = set()
    for record in rows():
        name = record[2]
        if (
            record[1] == precision
            and name in MATRICES
            and record[6] == "0"
            and name not in seen
        ):
            eq(
                ",".join(struct.pack(">d", value).hex() for value in invoke(record)),
                record[7],
            )
            seen.add(name)
    eq(seen, set(MATRICES))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_matrix_errors(suffix: str) -> None:
    """Given singular inputs, when inverted, then retain the empty singular detail."""
    with pytest.raises(fm.SingularError) as caught:
        getattr(fm, "inverse" + suffix)(2, [1, 2, 2, 4])
    eq((caught.value.status, caught.value.name, caught.value.reason), (3, "", ""))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_shape_checks(suffix: str, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given invalid dimensions or lengths, when called, then reject before C."""

    def fail(*args: object) -> None:
        pytest.fail(f"unexpected C call: {args}")

    monkeypatch.setattr(c.LIB, "rm_finite_multiply" + suffix, fail)
    monkeypatch.setattr(c.LIB, "rm_finite_inverse" + suffix, fail)
    for invalid in (0, -1):
        with pytest.raises(fm.InvalidInputError) as caught:
            getattr(fm, "inverse" + suffix)(invalid, [])
        eq((caught.value.name, caught.value.reason), ("n", "must be at least 1"))
        eq((caught.value.status, caught.value.status_name), (1, "invalid_input"))
    for length in (3, 5):
        with pytest.raises(fm.LengthMismatchError) as caught:
            getattr(fm, "multiply" + suffix)(2, 2, 2, [1] * length, [1] * 4)
        error = caught.value
        eq(
            (error.name, error.expected, error.found, error.reason),
            ("a", 4, length, ""),
        )
        eq((error.status, error.status_name), (2, "length_mismatch"))


def test_stationary_example() -> None:
    """Given the C chain example, when stationary, then match its printed values."""
    eq(
        [f"{x:.15g}" for x in fm.stationary_distribution(2, [0.9, 0.1, 0.5, 0.5])],
        ["0.833333333333333", "0.166666666666667"],
    )
