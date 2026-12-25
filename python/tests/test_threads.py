# Copyright (c) 2026 Kevin J. Rice
"""Given serial results, verify concurrent bits and caller-owned error details."""

import ctypes
import struct
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from time import monotonic
from unittest import TestCase

import pyrmathfinitemath as fm
import pytest
from pyrmathfinitemath import _native as c
from pyrmathfinitemath._errors import check
from test_replay import invoke, rows

eq, ok = TestCase().assertEqual, TestCase().assertTrue
REPLAY_SECONDS = 20


def capture(call: Callable[[], list[float]]) -> tuple[object, ...]:
    """Capture all result bits or all public fields of this call's exception."""
    try:
        return ("bits", *(struct.pack(">d", value) for value in call()))
    except fm.FiniteMathError as error:
        lengths = (
            (error.expected, error.found)
            if isinstance(error, fm.LengthMismatchError)
            else ()
        )
        return (
            type(error),
            error.status,
            error.status_name,
            error.name,
            error.reason,
            *lengths,
        )


def outcome(record: list[str]) -> tuple[object, ...]:
    """Replay one fixture row with the shared adapter."""
    return capture(lambda: invoke(record))


def test_concurrent_replay() -> None:
    """Given eight threads, when replayed four times, then serial bits and errors agree."""
    records = rows()
    serial = [outcome(record) for record in records]
    ok(any(result[0] == "bits" for result in serial))
    ok(any(result[0] != "bits" for result in serial))
    # As docs/c-api.md specifies, the C library has no shared mutable state.
    # Codes carry kind and position; each call owns its detail struct, with no
    # stored error data. ctypes releases the Python lock during each C call.
    started = monotonic()
    with ThreadPoolExecutor(max_workers=8) as pool:
        concurrent = list(pool.map(outcome, records * 4))
    eq(concurrent, serial * 4)
    ok(
        monotonic() - started < REPLAY_SECONDS,
        "concurrent replay must finish in under 20 seconds",
    )


def test_code_crosses_threads() -> None:
    """Given only a code, when another thread decodes it, then no detail is borrowed."""

    def produce() -> int:
        out, detail = ctypes.c_double(), c.ErrorDetail()
        return c.LIB.rm_finite_fv(
            -1, 120, -100, -100, 0, ctypes.byref(out), ctypes.byref(detail)
        )

    def consume(code: int) -> None:
        with pytest.raises(fm.InvalidInputError) as other:
            fm.pmt(0, 0, 100, 0)
        eq(other.value.name, "nper")
        with pytest.raises(fm.InvalidInputError) as caught:
            check(code, c.ARGUMENTS["fv"])
        error = caught.value
        eq(
            (type(error), error.status, error.status_name, error.name, error.reason),
            (fm.InvalidInputError, 1, "invalid_input", "rate", ""),
        )

    with (
        ThreadPoolExecutor(max_workers=1) as first,
        ThreadPoolExecutor(max_workers=1) as second,
    ):
        second.submit(consume, first.submit(produce).result()).result()


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_mixed_error_fields(suffix: str) -> None:
    """Given mixed calls, when concurrent, then each error retains its own fields."""
    add = getattr(fm, "add" + suffix)
    fv = getattr(fm, "fv" + suffix)
    pmt = getattr(fm, "pmt" + suffix)
    calls = [
        lambda: add(1, 2, [1], [1, 2]),
        lambda: add(1, 3, [1, 2, 3], []),
        lambda: [fv(-1, 12, -100, -100)],
        lambda: [pmt(0, 0, 100, 0)],
        lambda: add(1, 1, [1], [2]),
    ]
    serial = [capture(call) for call in calls]
    eq(serial[0], (fm.LengthMismatchError, 2, "length_mismatch", "a", "", 2, 1))
    eq(serial[1], (fm.LengthMismatchError, 2, "length_mismatch", "b", "", 3, 0))
    eq(serial[2][3:], ("rate", "must be finite and greater than -1"))
    eq(serial[3][3:], ("nper", "must be finite and greater than 0"))
    with ThreadPoolExecutor(max_workers=8) as pool:
        eq(list(pool.map(capture, calls * 32)), serial * 32)
