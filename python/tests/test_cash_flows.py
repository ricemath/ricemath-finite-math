# Copyright (c) 2026 Kevin J. Rice
"""Given cash flows, verify binary results and per-call error details."""

import struct

import pytest
import ricemath_finite_math as fm


@pytest.mark.parametrize("suffix,fmt", [("", "<d"), ("_f32", "<f")])
def test_cash_bits(suffix: str, fmt: str) -> None:
    """Given cash-flow examples, when evaluated, then match Rust core bits."""
    # Expected bytes recorded from one run through the Rust core C interface.
    for name, args, bits64, bits32 in [
        ("npv", (0.08, [-40000, 5000, 8000, 12000, 30000]), "ea49900172f2a740", "8c933f45"),
        ("irr", ([-100, 39, 59, 55, 20],), "e8ab2f160ffbd13f", "79d88f3e"),
        ("mirr", ([-100, 39, 59, 55, 20], 0.05, 0.08), "999fe14908b6c73f", "3eb03d3e"),
    ]:
        assert struct.pack(fmt, getattr(fm, name + suffix)(*args)).hex() == (
            bits32 if suffix else bits64
        )
    assert f"{fm.irr((-100, 39, 59, 55, 20)):.15g}" == "0.280948421159961"


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_cash_errors(suffix: str) -> None:
    """Given empty or unsigned flows, when called, then preserve C diagnostics."""
    for name, args, cls, argument, reason in [
        ("npv", (0.1, []), fm.InvalidInputError, "values", "has too few values"),
        (
            "irr",
            ([1, 2, 3],),
            fm.NoSolutionError,
            "",
            "cash flows must contain both positive and negative values",
        ),
        ("irr", ([],), fm.InvalidInputError, "values", "has too few values"),
        ("mirr", ([], 0.1, 0.1), fm.InvalidInputError, "values", "has too few values"),
    ]:
        with pytest.raises(cls) as caught:
            getattr(fm, name + suffix)(*args)
        assert (caught.value.name, caught.value.reason) == (argument, reason)
        assert caught.value.status == cls.status
        assert caught.value.status_name == {1: "invalid_input", 5: "no_solution"}[cls.status]
