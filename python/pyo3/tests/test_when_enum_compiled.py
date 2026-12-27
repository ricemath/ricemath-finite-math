# Copyright (c) 2026 Kevin J. Rice
"""Given the compiled layer, verify When members are ints and match the ctypes layer."""

import importlib
import struct
from typing import Any

import pytest
from pyrmathfinitemath import When
from pyrmathfinitemath import _ctypes_layer as ctypes_fm

ctypes_any: Any = ctypes_fm

fm: Any = importlib.import_module("pyrmathfinitemath._native_pyo3")


def bits(value: float) -> bytes:
    """Return the exact bits of a float result."""
    return struct.pack("d", value)


def test_members_are_ints() -> None:
    """Given the compiled layer, when read, then each When member is an int."""
    assert isinstance(When.END, int)
    assert isinstance(When.BEGIN, int)
    assert When.BEGIN == 1


@pytest.mark.parametrize("name", ["fv", "fv_f32", "pv", "pmt", "nper", "rate"])
def test_member_plain_int_and_ctypes_agree(name: str) -> None:
    """Given a member, the plain integer and the ctypes layer, when called, then bits are equal."""
    args = {"fv": (0.01, 12, -100.0, 0.0), "pv": (0.01, 12, -100.0, 1000.0),
            "pmt": (0.01, 12, 1000.0, 0.0), "nper": (0.01, -100.0, -1000.0, 0.0),
            "rate": (12, -100.0, -1000.0, 2000.0)}  # fmt: skip
    base = name.removesuffix("_f32")
    arguments = args[base]
    fn = getattr(fm, name)
    reference = getattr(ctypes_fm, base)
    assert bits(fn(*arguments, When.BEGIN)) == bits(fn(*arguments, 1))
    if not name.endswith("_f32"):  # the f32 form has its own rounding; compare f64 only
        assert bits(fn(*arguments, 1)) == bits(reference(*arguments, 1))
    assert bits(fn(*arguments, When.END)) == bits(fn(*arguments, 0))


def test_wrong_integer_gives_value_error() -> None:
    """Given an integer that is no member, when called, then ValueError with the same text."""
    fv_compiled = fm.fv
    fv_ctypes = ctypes_any.fv
    with pytest.raises(ValueError, match="when must be 0 or 1") as caught:
        fv_compiled(0.01, 12, -100.0, 0.0, 2)
    with pytest.raises(ValueError, match="when must be 0 or 1") as ref:
        fv_ctypes(0.01, 12, -100.0, 0.0, 2)
    assert str(caught.value) == str(ref.value)
