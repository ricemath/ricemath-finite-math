# Copyright (c) 2026 Kevin J. Rice
"""Given scalar inputs, verify the Rust C binding contract."""

import ctypes
import struct
from dataclasses import FrozenInstanceError

import pytest
import ricemath_finite_math as fm
from ricemath_finite_math import _native as c

# Expected bytes recorded from one run through the Rust core C interface,
# using documented fixture inputs from tests/fixtures/finite.tsv.
CASES = [
    ("simple_interest", (1000.0, 0.05, 0.5), "0000000000003940", "0000c841"),
    ("compound_amount", (1000.0, 1e-10, 1, 0.0), "0000000000408f40", "00007a44"),
    ("continuous_amount", (1000.0, 1e-10, 0.0), "0000000000408f40", "00007a44"),
    ("effective_rate", (1e-12, 1), "11ea2d819997713d", "ccbc8c2b"),
    ("nominal_rate", (1e-12, 1), "11ea2d819997713d", "ccbc8c2b"),
    ("time_to_multiple", (0.01, 2.0), "6874822f496a5140", "4a528b42"),
    ("annuity_pv", (1e-10, 1.0, 100.0, 0), "3943f5ffffff5840", "0000c842"),
    ("annuity_fv", (1e-10, 1.0, 100.0, 0), "0000000000005940", "0000c842"),
    ("growing_annuity_pv", (0.05, 0.02, 1.0, 100.0), "f33ccff33ccf5740", "e879be42"),
    ("perpetuity", (0.05, 100.0, 0), "0000000000409f40", "0000fa44"),
    ("growing_perpetuity", (0.08, 0.03, 100.0), "0000000000409f40", "0100fa44"),
    ("sinking_fund_payment", (1e-10, 1.0, 10000.0, 0), "000000000088c340", "00401c46"),
    ("straight_line", (10000.0, 1000.0, 5), "0000000000209c40", "0000e144"),
    ("declining_balance", (10000.0, 1000.0, 5, 1), "47637165dad4ac40", "d2a66645"),
    ("double_declining_balance", (10000.0, 1000.0, 5, 1), "000000000040af40", "00007a45"),
    ("sum_of_years_digits", (10000.0, 1000.0, 5, 1), "000000000070a740", "00803b45"),
    ("balance_after", (0.006866666666666667, 12, 2500.0, 0), "000000000088a340", "00401c45"),
    ("total_interest", (0.006866666666666667, 12, 2500.0), "00772adaea3e5c40", "60f7e142"),
    ("total_paid", (0.006866666666666667, 12, 2500.0), "b853d156f769a440", "bb4f2345"),
]


def test_native_bits() -> None:
    """Given documented inputs, when scalar twins run, then match Rust bits."""
    for name, args, bits64, bits32 in CASES:
        for suffix, fmt, expected in (("", "<d", bits64), ("_f32", "<f", bits32)):
            assert struct.pack(fmt, getattr(fm, name + suffix)(*args)).hex() == expected


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid inputs, when called, then retain C argument and reason."""
    for name, args, cls, argument, reason in [
        ("straight_line", (1, 2, 3), fm.InvalidInputError, "salvage", "must not exceed cost"),
        (
            "compound_amount",
            (100, 0.1, 0, 1),
            fm.InvalidInputError,
            "periods_per_year",
            "is outside its range",
        ),
        ("schedule", (0.01, 0, 1000), fm.InvalidInputError, "nper", "is outside its range"),
        (
            "continuous_amount",
            (100, 1000, 1000),
            fm.NoValueError,
            "",
            "the formula gives no finite value for these inputs",
        ),
    ]:
        with pytest.raises(cls) as caught:
            getattr(fm, name + suffix)(*args)
        assert (caught.value.name, caught.value.reason) == (argument, reason)
        assert caught.value.status == cls.status
        assert caught.value.status_name == {1: "invalid_input", 4: "no_value"}[cls.status]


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
                    with pytest.raises(ValueError, match=c.SCALAR_ARGUMENTS[name][index]):
                        getattr(fm, name + suffix)(*inputs)
                monkeypatch.setattr(c.LIB, "rm_finite_" + name + suffix, native)


def test_schedule() -> None:
    """Given a three-period loan, when scheduled, then match the C example."""
    periods = fm.schedule(0.01, 3, 1000)
    assert [
        f"{p.number}: {p.payment:.15g} {p.interest:.15g} {p.principal:.15g} {p.balance:.15g}"
        for p in periods
    ] == [
        "1: 340.022111481469 10 330.022111481469 669.977888518531",
        "2: 340.022111481469 6.69977888518531 333.322332596284 336.655555922247",
        "3: 340.022111481469 3.36655555922247 336.655555922247 0",
    ]
    with pytest.raises(FrozenInstanceError):
        periods[0].balance = 0
    assert all(isinstance(p, fm.Period) for p in fm.schedule_f32(0.01, 3, 1000))
