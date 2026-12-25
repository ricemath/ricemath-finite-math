# Copyright (c) 2026 Kevin J. Rice
"""Given scalar inputs, verify the Rust C binding contract."""

import ctypes
import struct
from dataclasses import FrozenInstanceError, astuple
from unittest import TestCase

import pyrmathfinitemath as fm
import pytest
from pyrmathfinitemath import _native as c

eq = TestCase().assertEqual

# Expected bytes recorded from one run through the Rust core C interface,
# using documented fixture inputs from tests/fixtures/finite.tsv.
CASES = [
    ("simple_interest", (1000.0, 0.05, 10.0), "0000000000407f40", "0000fa43"),
    ("compound_amount", (1000.0, 0.05, 4, 30.0), "a0f82b963658b140", "b5c18a45"),
    ("continuous_amount", (1000.0, 0.05, 30.0), "a1e6e966b081b140", "830d8c45"),
    ("effective_rate", (0.05, 2), "ec51b81e85eba93f", "2a5c4f3d"),
    ("nominal_rate", (0.05, 2), "a64e6889aa49a93f", "544d4a3d"),
    ("time_to_multiple", (0.01, 2.0), "6874822f496a5140", "4a528b42"),
    ("annuity_pv", (0.05, 12.0, 100.0, 0), "e6a465ef99b28b40", "d0945d44"),
    ("annuity_fv", (0.05, 12.0, 100.0, 0), "121e75c1d9de9840", "cef6c644"),
    ("growing_annuity_pv", (0.05, 0.02, 10.0, 100.0), "b959a1097c368a40", "e0b35144"),
    ("perpetuity", (0.05, 100.0, 0), "0000000000409f40", "0000fa44"),
    ("growing_perpetuity", (0.08, 0.03, 100.0), "0000000000409f40", "0100fa44"),
    ("sinking_fund_payment", (0.05, 12.0, 10000.0, 0), "6d9fb06508a28340", "43101d44"),
    ("straight_line", (10000.0, 1000.0, 5), "0000000000209c40", "0000e144"),
    ("declining_balance", (10000.0, 1000.0, 5, 2), "6c1df8e30031a240", "07881145"),
    (
        "double_declining_balance",
        (10000.0, 1000.0, 5, 2),
        "0000000000c0a240",
        "00001645",
    ),
    ("sum_of_years_digits", (10000.0, 1000.0, 5, 2), "0000000000c0a240", "01001645"),
    (
        "balance_after",
        (0.006866666666666667, 12, 2500.0, 1),
        "0539190ed6f6a140",
        "b1b60f45",
    ),
    (
        "total_interest",
        (0.006866666666666667, 12, 2500.0),
        "00772adaea3e5c40",
        "60f7e142",
    ),
    ("total_paid", (0.006866666666666667, 12, 2500.0), "b853d156f769a440", "bb4f2345"),
]


def test_native_bits() -> None:
    """Given documented inputs, when scalar twins run, then match Rust bits."""
    for name, args, bits64, bits32 in CASES:
        for suffix, fmt, expected in (("", "<d", bits64), ("_f32", "<f", bits32)):
            function = getattr(fm, name + suffix)
            eq(struct.pack(fmt, function(*args)).hex(), expected)
            if "when" in c.SCALAR_ARGUMENTS[name]:
                eq(function(*args[:-1]), function(*args[:-1], when=fm.When.END))
                with pytest.raises(ValueError, match="when"):
                    function(*args[:-1], when=2)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid inputs, when called, then retain C argument and reason."""
    outside = "is outside its range"
    overflow = "the formula gives no finite value for these inputs"
    for name, args, cls, argument, reason in [
        (
            "straight_line",
            (1, 2, 3),
            fm.InvalidInputError,
            "salvage",
            "must not exceed cost",
        ),
        (
            "compound_amount",
            (100, 0.1, 0, 1),
            fm.InvalidInputError,
            "periods_per_year",
            outside,
        ),
        ("schedule", (0.01, 0, 1000), fm.InvalidInputError, "nper", outside),
        ("continuous_amount", (100, 1000, 1000), fm.NoValueError, "", overflow),
    ]:
        with pytest.raises(cls) as caught:
            getattr(fm, name + suffix)(*args)
        eq((caught.value.name, caught.value.reason), (argument, reason))
        eq(caught.value.status, cls.status)
        eq(caught.value.status_name, {1: "invalid_input", 4: "no_value"}[cls.status])


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_integer_validation(suffix: str, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given invalid u32 inputs, when called, then reject before entering C."""

    def fail(*args: object) -> None:
        pytest.fail(f"unexpected C call: {args}")

    for name, args, *_ in [*CASES, ("schedule", (0.01, 3, 1000))]:
        native = getattr(c.LIB, "rm_finite_" + name + suffix)
        for index, typ in enumerate(native.argtypes[:-2]):
            if typ is ctypes.c_uint32:
                monkeypatch.setattr(c.LIB, "rm_finite_" + name + suffix, fail)
                for invalid in (-1, 2**32, 1.5):
                    inputs = list(args)
                    inputs[index] = invalid
                    with pytest.raises(
                        ValueError, match=c.SCALAR_ARGUMENTS[name][index]
                    ):
                        getattr(fm, name + suffix)(*inputs)
                monkeypatch.setattr(c.LIB, "rm_finite_" + name + suffix, native)


def test_schedule() -> None:
    """Given a three-period loan, when scheduled, then match the C example."""
    periods = fm.schedule(0.01, 3, 1000)
    actual = [
        f"{p.number}: {p.payment:.15g} {p.interest:.15g} {p.principal:.15g} {p.balance:.15g}"
        for p in periods
    ]
    expected = [
        "1: 340.022111481469 10 330.022111481469 669.977888518531",
        "2: 340.022111481469 6.69977888518531 333.322332596284 336.655555922247",
        "3: 340.022111481469 3.36655555922247 336.655555922247 0",
    ]
    eq(actual, expected)
    with pytest.raises(FrozenInstanceError):
        periods[0].balance = 0
    eq(
        [
            struct.pack("<Iffff", *astuple(p)).hex()
            for p in fm.schedule_f32(0.01, 3, 1000)
        ],
        [
            "01000000d502aa4300002041d502a543967e2744",
            "02000000d502aa439764d64043a9a643e953a843",
            "03000000d402aa43a5755740e953a84300000000",
        ],
    )
