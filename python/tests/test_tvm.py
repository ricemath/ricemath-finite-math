"""Given C bindings, verify results, validation and per-call errors."""

import ctypes
from concurrent.futures import ThreadPoolExecutor

import pytest
import ricemath_finite_math as fm
from ricemath_finite_math import _native
from ricemath_finite_math._errors import check


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid inputs, when called, then retain C kind, argument and reason."""
    for name, args, cls, argument, reason in [
        (
            "fv",
            (-1, 12, -100, -100),
            fm.InvalidInputError,
            "rate",
            "must be finite and greater than -1",
        ),
        ("pmt", (0, 0, 100, 0), fm.InvalidInputError, "nper", "must be finite and greater than 0"),
        (
            "fv",
            (1, 2000, -1, -1),
            fm.NoValueError,
            "",
            "the formula gives no finite value for these inputs",
        ),
        (
            "rate",
            (12, 1, 1, 1),
            fm.NoSolutionError,
            "",
            "the equation has no sign change on the search grid",
        ),
    ]:
        with pytest.raises(cls) as caught:
            getattr(fm, name + suffix)(*args)
        error = caught.value
        assert (error.name, error.reason) == (argument, reason)
        assert (
            error.status_name == {1: "invalid_input", 4: "no_value", 5: "no_solution"}[error.status]
        )
        assert not hasattr(error, "expected")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("per", [-1, 2**32, 1.5])
def test_validation(suffix: str, per: float, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given invalid timing or period, when called, then reject before C."""

    def fail(*args: object) -> None:
        pytest.fail(f"unexpected C call: {args}")

    for name in ("fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt"):
        monkeypatch.setattr(_native.LIB, "rm_finite_" + name + suffix, fail)
        args = (0, 1, 12, 100, 0) if name in {"ipmt", "ppmt"} else (0, 12, 100, 0)
        with pytest.raises(ValueError, match="when"):
            getattr(fm, name + suffix)(*args, when=2)
    for name in ("ipmt", "ppmt"):
        with pytest.raises(ValueError, match="per"):
            getattr(fm, name + suffix)(0, per, 12, 100, 0)


def test_details_and_threads() -> None:
    """Given a code from another thread, when decoded, then no stored detail leaks."""
    assert ctypes.sizeof(_native.ErrorDetail) == 208
    error = fm.LengthMismatchError("a", 4, 3)
    assert (error.name, error.expected, error.found) == ("a", 4, 3)

    def produce() -> int:
        out = ctypes.c_double()
        return _native.LIB.rm_finite_fv(-1, 12, -100, -100, 0, ctypes.byref(out), None)

    def consume(code: int) -> None:
        with pytest.raises(fm.InvalidInputError):
            fm.pmt(0, 0, 100, 0)
        with pytest.raises(fm.InvalidInputError) as caught:
            check(code, _native.ARGUMENTS["fv"])
        assert (caught.value.name, caught.value.reason) == ("rate", "")

    with ThreadPoolExecutor(max_workers=1) as first, ThreadPoolExecutor(max_workers=1) as second:
        second.submit(consume, first.submit(produce).result()).result()
