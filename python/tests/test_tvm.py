# Copyright (c) 2026 Kevin J. Rice
"""Given C bindings, verify results, validation and per-call errors."""

import ctypes
import struct
from concurrent.futures import ThreadPoolExecutor
from unittest import TestCase

import pyrmathfinitemath as fm
import pytest
from pyrmathfinitemath import _native as c
from pyrmathfinitemath._errors import check

eq, ok = TestCase().assertEqual, TestCase().assertTrue


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid inputs, when called, then retain C kind, argument and reason."""
    classes = {1: fm.InvalidInputError, 4: fm.NoValueError, 5: fm.NoSolutionError}
    domain = "must be finite and greater than "
    for name, args, kind, argument, reason in [
        ("fv", (-1, 12, -100, -100), 1, "rate", domain + "-1"),
        ("pmt", (0, 0, 100, 0), 1, "nper", domain + "0"),
        (
            "fv",
            (1, 2000, -1, -1),
            4,
            "",
            "the formula gives no finite value for these inputs",
        ),
        (
            "rate",
            (12, 1, 1, 1),
            5,
            "",
            "the equation has no sign change on the search grid",
        ),
    ]:
        with pytest.raises(classes[kind]) as caught:
            getattr(fm, name + suffix)(*args)
        error = caught.value
        eq((error.status, error.name, error.reason), (kind, argument, reason))
        eq(
            error.status_name,
            {1: "invalid_input", 4: "no_value", 5: "no_solution"}[error.status],
        )
        ok(not hasattr(error, "expected"))


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("per", [-1, 2**32, 1.5])
def test_validation(suffix: str, per: float, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given invalid timing or period, when called, then reject before C."""

    def fail(*args: object) -> None:
        pytest.fail(f"unexpected C call: {args}")

    for name in ("fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt"):
        monkeypatch.setattr(c.LIB, "rm_finite_" + name + suffix, fail)
        args = (0, 1, 12, 100, 0) if name in {"ipmt", "ppmt"} else (0, 12, 100, 0)
        with pytest.raises(ValueError, match="when"):
            getattr(fm, name + suffix)(*args, when=2)
    for name in ("ipmt", "ppmt"):
        with pytest.raises(ValueError, match="per"):
            getattr(fm, name + suffix)(0, per, 12, 100, 0)


def test_details_and_threads() -> None:
    """Given a code from another thread, when decoded, then no stored detail leaks."""
    eq(ctypes.sizeof(c.ErrorDetail), 208)
    error = fm.LengthMismatchError("a", 4, 3)
    eq((error.name, error.expected, error.found), ("a", 4, 3))

    def produce() -> int:
        out = ctypes.c_double()
        return c.LIB.rm_finite_fv(-1, 12, -100, -100, 0, ctypes.byref(out), None)

    def consume(code: int) -> None:
        with pytest.raises(fm.InvalidInputError):
            fm.pmt(0, 0, 100, 0)
        with pytest.raises(fm.InvalidInputError) as caught:
            check(code, c.ARGUMENTS["fv"])
        eq((caught.value.name, caught.value.reason), ("rate", ""))

    with (
        ThreadPoolExecutor(max_workers=1) as first,
        ThreadPoolExecutor(max_workers=1) as second,
    ):
        second.submit(consume, first.submit(produce).result()).result()


def test_native_bits() -> None:
    """Given documented cases, when computed, then return the Rust core bits."""
    # Expected bytes recorded from one run through the Rust core C interface.
    for name, args, bits64, bits32 in [
        ("fv", (0.05 / 12, 120, -100, -100), "e67402e676a6ce40", "b8337546"),
        ("pmt", (0.075 / 12, 180, 200000, 0), "517c335019f89cc0", "cbc0e7c4"),
        ("pv", (0.01, 12, -100, 0), "1ec1ebee07969140", "3fb08c44"),
        ("nper", (0.005, -150, 8000, 0), "d2f13fb1cc174f40", "66be7842"),
        ("rate", (120, -100, 8000, 0), "a548ba8ac2a87d3f", "1346ed3b"),
        ("ipmt", (0.005, 2, 120, 8000, 0), "db8cb7ebc1e043c0", "0e061fc2"),
        ("ppmt", (0.005, 2, 120, 8000, 0), "c567e2ecbd8748c0", "f03d44c2"),
    ]:
        for suffix, fmt, expected in (("", "<d", bits64), ("_f32", "<f", bits32)):
            value = getattr(fm, name + suffix)(*args)
            eq(struct.pack(fmt, value).hex(), expected)
            eq(struct.unpack(fmt, struct.pack(fmt, value))[0], value)
