# Copyright (c) 2026 Kevin J. Rice
"""Cash-flow functions with copied, non-null input arrays."""

import ctypes
from collections.abc import Sequence

from . import _native as c
from . import _uncertain
from ._errors import check


def _call(name: str, values: Sequence[float], *rates: float) -> float:
    scalar = ctypes.c_float if name.endswith("_f32") else ctypes.c_double
    try:
        array = (scalar * max(1, len(values)))(*values)
    except TypeError:
        _uncertain.reject_measured_array(name, values)
        raise
    out, detail = scalar(), c.ErrorDetail()
    args = (
        (array, len(values), *rates)
        if name.startswith("mirr")
        else (*rates, array, len(values))
    )
    code = getattr(c.LIB, "rm_finite_" + name)(
        *args, ctypes.byref(out), ctypes.byref(detail)
    )
    check(code, c.CASH_ARGUMENTS[name.removesuffix("_f32")], detail)
    return out.value


def npv(rate: float, values: Sequence[float]) -> float:
    """Return the net present value at the given rate."""
    return _call("npv", values, rate)


def npv_f32(rate: float, values: Sequence[float]) -> float:
    """Return the net present value in binary32."""
    return _call("npv_f32", values, rate)


def irr(values: Sequence[float]) -> float:
    """Return the internal rate of return."""
    return _call("irr", values)


def irr_f32(values: Sequence[float]) -> float:
    """Return the internal rate of return in binary32."""
    return _call("irr_f32", values)


def mirr(values: Sequence[float], finance_rate: float, reinvest_rate: float) -> float:
    """Return the modified internal rate of return."""
    return _call("mirr", values, finance_rate, reinvest_rate)


def mirr_f32(
    values: Sequence[float], finance_rate: float, reinvest_rate: float
) -> float:
    """Return the modified internal rate of return in binary32."""
    return _call("mirr_f32", values, finance_rate, reinvest_rate)
