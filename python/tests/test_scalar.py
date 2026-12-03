# Copyright (c) 2026 Kevin J. Rice
"""Given scalar inputs, verify the Rust C binding contract."""

import ricemath_finite_math as fm


def test_scalar_available() -> None:
    """Given the package, when scalar APIs are called, then expose their results."""
    assert fm.simple_interest(1000, 0.05, 2) == 100
