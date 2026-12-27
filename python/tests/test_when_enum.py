# Copyright (c) 2026 Kevin J. Rice
"""Given the When IntEnum, verify members are ints, equal results and the wrong-integer error."""

import copy
import pickle
import struct
from io import BytesIO
from typing import Any

import pytest
from pyrmathfinitemath import When
from pyrmathfinitemath import _ctypes_layer as ctypes_fm

ctypes_any: Any = ctypes_fm

ARGS = (0.01, 12, -100.0, 0.0)


class _WhenUnpickler(pickle.Unpickler):
    """Load only the When enum used by the round-trip test."""

    def find_class(self, module: str, name: str) -> type[When]:
        """Resolve When and reject every other pickle global."""
        if module == When.__module__ and name == When.__name__:
            return When
        message = "Only When members can be unpickled"
        raise pickle.UnpicklingError(message)


def bits(value: float) -> bytes:
    """Return the exact bits of a float result."""
    return struct.pack("d", value)


def test_members_are_ints() -> None:
    """Given the enum, when read, then each member is an int and an IntEnum member."""
    assert isinstance(When.END, int)
    assert isinstance(When.BEGIN, int)
    assert When.END == 0
    assert When.BEGIN == 1


@pytest.mark.parametrize("name", ["fv", "pv", "pmt"])
def test_member_and_plain_int_give_equal_bits(name: str) -> None:
    """Given a member and its integer, when called, then the results have equal bits."""
    args = (0.01, 12, -100.0, 0.0) if name == "fv" else (0.01, 12, -100.0, 1000.0)
    fn = getattr(ctypes_fm, name)
    assert bits(fn(*args, When.BEGIN)) == bits(fn(*args, 1))
    assert bits(fn(*args, When.END)) == bits(fn(*args, 0))


def test_wrong_integer_gives_value_error() -> None:
    """Given an integer that is no member, when called, then ValueError with the same text."""
    fv = ctypes_any.fv
    with pytest.raises(ValueError, match="when must be 0 or 1") as caught:
        fv(*ARGS, 2)
    assert str(caught.value) == "when must be 0 or 1"


def test_pickle_and_copy_of_member() -> None:
    """Given a member, when pickled or copied, then the same member comes back."""
    unpickler = _WhenUnpickler(BytesIO(pickle.dumps(When.BEGIN)))
    assert unpickler.find_class(When.__module__, When.__name__) is When
    assert unpickler.load() is When.BEGIN
    assert copy.copy(When.END) is When.END
    assert copy.deepcopy(When.BEGIN) is When.BEGIN


def test_unpickler_rejects_other_globals() -> None:
    """Given another pickled class, when loaded, then its global is rejected."""
    data = BytesIO(pickle.dumps(ValueError("not a When member")))
    with pytest.raises(pickle.UnpicklingError, match="Only When members"):
        _WhenUnpickler(data).load()
