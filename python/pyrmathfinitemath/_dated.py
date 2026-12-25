# Copyright (c) 2026 Kevin J. Rice
"""Present value and rate of return for cash flows on dates (ctypes over the C library)."""

import ctypes
import datetime
from collections.abc import Sequence

from . import _native as c
from ._errors import LengthMismatchError, check

ARGUMENTS = {
    "npv_dated": ("rate", "amounts", "times", "count"),
    "irr_dated": ("amounts", "times", "count"),
    "xnpv": ("rate", "amounts", "day_numbers", "count"),
    "xnpv_with": ("rate", "amounts", "day_numbers", "count", "year_days"),
    "xirr": ("amounts", "day_numbers", "count", "guess"),
    "xirr_all": ("amounts", "day_numbers", "count", "low", "high"),
    "xnpv_u": (
        "rate",
        "rate_std_dev",
        "amounts",
        "amount_std_devs",
        "day_numbers",
        "count",
    ),
    "xirr_u": ("amounts", "amount_std_devs", "day_numbers", "count", "guess"),
}
SCALARS = {"rate", "year_days", "guess", "low", "high", "rate_std_dev"}
ARRAYS = {"amounts", "times", "amount_std_devs"}
MAX_ROOTS = 64


def day_number(value: "int | datetime.date") -> int:
    """Return the day number of a date (a time of day is cut) or a whole day number."""
    if isinstance(value, datetime.date):
        return value.toordinal()
    return int(value)


def _bind(name: str, scalar: type) -> None:
    """Set the C signature of one dated function."""
    function = getattr(c.LIB, "rm_finite_" + name)
    base = name.removesuffix("_f32")
    types: list[object] = []
    for arg in ARGUMENTS[base]:
        if arg in ARRAYS:
            types.append(ctypes.POINTER(scalar))
        elif arg == "day_numbers":
            types.append(ctypes.POINTER(ctypes.c_int64))
        elif arg == "count":
            types.append(ctypes.c_size_t)
        else:
            types.append(scalar)
    if base == "xirr_all":
        types += [
            ctypes.POINTER(scalar),
            ctypes.c_size_t,
            ctypes.POINTER(ctypes.c_size_t),
        ]
    elif base.endswith("_u"):
        types += [ctypes.POINTER(scalar), ctypes.POINTER(scalar)]
    else:
        types.append(ctypes.POINTER(scalar))
    function.argtypes = [*types, ctypes.POINTER(c.ErrorDetail)]
    function.restype = ctypes.c_int32


for _name in ARGUMENTS:
    _bind(_name, ctypes.c_double)
    _bind(_name + "_f32", ctypes.c_float)


def _call(name: str, f32: bool, **given: object) -> tuple[float, ...]:
    scalar = ctypes.c_float if f32 else ctypes.c_double
    names = ARGUMENTS[name]
    length = len(given["amounts"])  # type: ignore[arg-type]
    args: list[object] = []
    for arg in names:
        if arg == "count":
            args.append(length)
        elif arg in SCALARS:
            args.append(given[arg])
        elif arg == "day_numbers":
            days = [day_number(v) for v in given[arg]]  # type: ignore[attr-defined]
            _same_length(arg, length, len(days))
            args.append((ctypes.c_int64 * max(1, length))(*days))
        else:
            values = list(given[arg])  # type: ignore[call-overload]
            if arg != "amounts":
                _same_length(arg, length, len(values))
            args.append((scalar * max(1, len(values)))(*values))
    detail = c.ErrorDetail()
    function = getattr(c.LIB, "rm_finite_" + name + ("_f32" if f32 else ""))
    if name == "xirr_all":
        roots = (scalar * MAX_ROOTS)()
        found = ctypes.c_size_t()
        code = function(
            *args, roots, MAX_ROOTS, ctypes.byref(found), ctypes.byref(detail)
        )
        check(code, names, detail)
        return tuple(roots[: found.value])
    out = [scalar() for _ in range(2 if name.endswith("_u") else 1)]
    code = function(*args, *(ctypes.byref(o) for o in out), ctypes.byref(detail))
    check(code, names, detail)
    return tuple(o.value for o in out)


def _same_length(name: str, expected: int, found: int) -> None:
    if expected != found:
        raise LengthMismatchError(name, expected, found, "wrong array length")


def npv_dated(rate: float, amounts: Sequence[float], times: Sequence[float]) -> float:
    """Return the present value of amounts at times in years."""
    return _call("npv_dated", False, rate=rate, amounts=amounts, times=times)[0]


def npv_dated_f32(
    rate: float, amounts: Sequence[float], times: Sequence[float]
) -> float:
    """Return the present value of amounts at times in years, in binary32."""
    return _call("npv_dated", True, rate=rate, amounts=amounts, times=times)[0]


def irr_dated(amounts: Sequence[float], times: Sequence[float]) -> float:
    """Return the rate per year at which amounts at times in years have value 0."""
    return _call("irr_dated", False, amounts=amounts, times=times)[0]


def irr_dated_f32(amounts: Sequence[float], times: Sequence[float]) -> float:
    """Return the rate per year at which amounts at times in years have value 0, in binary32."""
    return _call("irr_dated", True, amounts=amounts, times=times)[0]


def xnpv(
    rate: float, amounts: Sequence[float], dates: Sequence["int | datetime.date"]
) -> float:
    """Return the present value of amounts on dates (365-day year), at the first date."""
    return _call("xnpv", False, rate=rate, amounts=amounts, day_numbers=dates)[0]


def xnpv_f32(
    rate: float, amounts: Sequence[float], dates: Sequence["int | datetime.date"]
) -> float:
    """Return the present value of amounts on dates, in binary32."""
    return _call("xnpv", True, rate=rate, amounts=amounts, day_numbers=dates)[0]


def xnpv_with(
    rate: float,
    amounts: Sequence[float],
    dates: Sequence["int | datetime.date"],
    year_days: float,
) -> float:
    """Return the present value with a year of year_days days."""
    return _call(
        "xnpv_with",
        False,
        rate=rate,
        amounts=amounts,
        day_numbers=dates,
        year_days=year_days,
    )[0]


def xnpv_with_f32(
    rate: float,
    amounts: Sequence[float],
    dates: Sequence["int | datetime.date"],
    year_days: float,
) -> float:
    """Return the present value with a year of year_days days, in binary32."""
    return _call(
        "xnpv_with",
        True,
        rate=rate,
        amounts=amounts,
        day_numbers=dates,
        year_days=year_days,
    )[0]


def xirr(
    amounts: Sequence[float], dates: Sequence["int | datetime.date"], guess: float = 0.1
) -> float:
    """Return the rate per year where the present value is 0, nearest to guess."""
    return _call("xirr", False, amounts=amounts, day_numbers=dates, guess=guess)[0]


def xirr_f32(
    amounts: Sequence[float], dates: Sequence["int | datetime.date"], guess: float = 0.1
) -> float:
    """Return the rate per year where the present value is 0, in binary32."""
    return _call("xirr", True, amounts=amounts, day_numbers=dates, guess=guess)[0]


def xirr_all(
    amounts: Sequence[float],
    dates: Sequence["int | datetime.date"],
    low: float,
    high: float,
) -> list[float]:
    """Return all rates between low and high (at most 64) where the present value is 0."""
    return list(
        _call("xirr_all", False, amounts=amounts, day_numbers=dates, low=low, high=high)
    )


def xirr_all_f32(
    amounts: Sequence[float],
    dates: Sequence["int | datetime.date"],
    low: float,
    high: float,
) -> list[float]:
    """Return all rates between low and high in binary32."""
    return list(
        _call("xirr_all", True, amounts=amounts, day_numbers=dates, low=low, high=high)
    )


def xnpv_u(
    rate: float,
    rate_std_dev: float,
    amounts: Sequence[float],
    amount_std_devs: Sequence[float],
    dates: Sequence["int | datetime.date"],
) -> tuple[float, float]:
    """Return the present value and its standard deviation (independent inputs)."""
    value, std_dev = _call(
        "xnpv_u",
        False,
        rate=rate,
        rate_std_dev=rate_std_dev,
        amounts=amounts,
        amount_std_devs=amount_std_devs,
        day_numbers=dates,
    )
    return value, std_dev


def xnpv_u_f32(
    rate: float,
    rate_std_dev: float,
    amounts: Sequence[float],
    amount_std_devs: Sequence[float],
    dates: Sequence["int | datetime.date"],
) -> tuple[float, float]:
    """Return the present value and its standard deviation, in binary32."""
    value, std_dev = _call(
        "xnpv_u",
        True,
        rate=rate,
        rate_std_dev=rate_std_dev,
        amounts=amounts,
        amount_std_devs=amount_std_devs,
        day_numbers=dates,
    )
    return value, std_dev


def xirr_u(
    amounts: Sequence[float],
    amount_std_devs: Sequence[float],
    dates: Sequence["int | datetime.date"],
    guess: float = 0.1,
) -> tuple[float, float]:
    """Return the rate and its standard deviation (independent inputs)."""
    value, std_dev = _call(
        "xirr_u",
        False,
        amounts=amounts,
        amount_std_devs=amount_std_devs,
        day_numbers=dates,
        guess=guess,
    )
    return value, std_dev


def xirr_u_f32(
    amounts: Sequence[float],
    amount_std_devs: Sequence[float],
    dates: Sequence["int | datetime.date"],
    guess: float = 0.1,
) -> tuple[float, float]:
    """Return the rate and its standard deviation, in binary32."""
    value, std_dev = _call(
        "xirr_u",
        True,
        amounts=amounts,
        amount_std_devs=amount_std_devs,
        day_numbers=dates,
        guess=guess,
    )
    return value, std_dev
