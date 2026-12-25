# Copyright (c) 2026 Kevin J. Rice
"""Bond price, yield and duration, zero-coupon bonds and day count factors over the C ABI."""

import ctypes
from enum import IntEnum
from typing import NamedTuple

from . import _native as c
from ._errors import check

Date = tuple[int, int, int]


class Convention(IntEnum):
    """Day count convention; the values are the C codes."""

    THIRTY_360_BOND_BASIS = 0
    THIRTY_360_EUROPEAN = 1
    ACTUAL_360 = 2
    ACTUAL_365_FIXED = 3
    ACTUAL_364 = 4
    ACTUAL_ACTUAL_ISDA = 5
    ACTUAL_ACTUAL_ICMA = 6


class BondPrice(NamedTuple):
    """Dirty price, accrued interest and clean price."""

    dirty: float
    accrued: float
    clean: float


class BondDuration(NamedTuple):
    """Macaulay and modified duration, convexity, and the price change for 1 basis point."""

    macaulay: float
    modified: float
    convexity: float
    price_change_1bp: float


class DayCountFactor(NamedTuple):
    """The exact fraction of a year (numerator over denominator) and its floating-point value."""

    numerator: int
    denominator: int
    factor: float


_BOND = ("face", "coupon_rate", "frequency", "periods", "redemption", "next_coupon_fraction")
_NAMES = {
    "bond_price": (*_BOND, "yield_rate", "out"),
    "bond_yield": ("dirty_price", *_BOND, "out"),
    "bond_duration": (*_BOND, "yield_rate", "out"),
    "zero_coupon_price": ("face", "yield_rate", "frequency", "years", "out"),
    "zero_coupon_yield": ("price", "face", "frequency", "years", "out"),
    "day_count_factor": (
        "start_year", "start_month", "start_day", "end_year", "end_month", "end_day",
        "convention", "next_year", "next_month", "next_day", "frequency", "out", "fraction",
    ),  # fmt: skip
    "days_between": (
        "start_year", "start_month", "start_day", "end_year", "end_month", "end_day", "out",
    ),  # fmt: skip
    "is_leap_year": ("year", "out"),
}
_U32 = ("frequency", "periods", "start_month", "start_day", "end_month", "end_day")
_U32 += ("next_month", "next_day")
_I32 = ("year", "start_year", "end_year", "next_year", "convention")


def _bind(name: str, scalar: type) -> ctypes._NamedFuncPointer:
    function = getattr(c.LIB, "rm_finite_" + name)
    types = []
    for arg in _NAMES[name.removesuffix("_f32")]:
        if arg in _U32:
            types.append(ctypes.c_uint32)
        elif arg in _I32:
            types.append(ctypes.c_int32)
        elif arg == "fraction":
            types.append(ctypes.POINTER(ctypes.c_int64))
        elif arg == "out":
            kind = {"days_between": ctypes.c_int64, "is_leap_year": ctypes.c_int32}.get(
                name.removesuffix("_f32"), scalar
            )
            types.append(ctypes.POINTER(kind))
        else:
            types.append(scalar)
    function.argtypes = [*types, ctypes.POINTER(c.ErrorDetail)]
    function.restype = ctypes.c_int32
    return function


def _unsigned(**values: int) -> None:
    for arg, value in values.items():
        if not isinstance(value, int) or not 0 <= value < 2**32:
            message = f"{arg} must be an integer in 0..2**32"
            raise ValueError(message)


def _run(name: str, scalar: type, count: int, *args: float) -> list[float]:
    out = (scalar * count)()
    detail = c.ErrorDetail()
    code = _bind(name, scalar)(*args, out, ctypes.byref(detail))
    check(code, _NAMES[name.removesuffix("_f32")], detail)
    return list(out)


def _bond(scalar: type, name: str, count: int, before: tuple, bond: tuple, after: tuple) -> list:
    _unsigned(frequency=bond[2], periods=bond[3])
    return _run(name, scalar, count, *before, *bond, *after)


def _price(scalar: type, sfx: str, face, coupon_rate, frequency, periods, redemption, w, y):  # noqa: ANN001, PLR0913
    bond = (face, coupon_rate, frequency, periods, redemption, w)
    return BondPrice(*_bond(scalar, "bond_price" + sfx, 3, (), bond, (y,)))


def _duration(scalar: type, sfx: str, face, coupon_rate, frequency, periods, redemption, w, y):  # noqa: ANN001, PLR0913
    bond = (face, coupon_rate, frequency, periods, redemption, w)
    return BondDuration(*_bond(scalar, "bond_duration" + sfx, 4, (), bond, (y,)))


def _yield(scalar: type, sfx: str, dirty_price, face, coupon_rate, frequency, periods, redemption, w):  # noqa: ANN001, PLR0913
    bond = (face, coupon_rate, frequency, periods, redemption, w)
    return _bond(scalar, "bond_yield" + sfx, 1, (dirty_price,), bond, ())[0]


def _zero(scalar: type, name: str, first: float, second: float, frequency: int, years: float):
    _unsigned(frequency=frequency)
    return _run(name, scalar, 1, first, second, frequency, years)[0]


def _factor(scalar: type, sfx: str, start: Date, end: Date, convention: int, next_coupon, frequency):  # noqa: ANN001
    _unsigned(frequency=frequency)
    nxt = next_coupon if next_coupon is not None else (0, 0, 0)
    out, fraction, detail = scalar(), (ctypes.c_int64 * 2)(), c.ErrorDetail()
    function = _bind("day_count_factor" + sfx, scalar)
    code = function(
        *start, *end, int(convention), *nxt, frequency, ctypes.byref(out), fraction, ctypes.byref(detail)
    )
    check(code, _NAMES["day_count_factor"], detail)
    return DayCountFactor(fraction[0], fraction[1], out.value)


def bond_price(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate):  # noqa: ANN001, ANN201, PLR0913
    """Return the dirty price, accrued interest and clean price of a bond."""
    args = (face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)
    return _price(ctypes.c_double, "", *args)


def bond_price_f32(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate):  # noqa: ANN001, ANN201, PLR0913
    """Return the bond price in binary32."""
    args = (face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)
    return _price(ctypes.c_float, "_f32", *args)


def bond_yield(dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction):  # noqa: ANN001, ANN201, PLR0913
    """Return the yield a year (compounded `frequency` times a year) for a dirty price."""
    args = (dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)
    return _yield(ctypes.c_double, "", *args)


def bond_yield_f32(dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction):  # noqa: ANN001, ANN201, PLR0913
    """Return the bond yield in binary32."""
    args = (dirty_price, face, coupon_rate, frequency, periods, redemption, next_coupon_fraction)
    return _yield(ctypes.c_float, "_f32", *args)


def bond_duration(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate):  # noqa: ANN001, ANN201, PLR0913
    """Return Macaulay and modified duration, convexity and the price change for 1 basis point."""
    args = (face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)
    return _duration(ctypes.c_double, "", *args)


def bond_duration_f32(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate):  # noqa: ANN001, ANN201, PLR0913
    """Return the bond duration measures in binary32."""
    args = (face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, yield_rate)
    return _duration(ctypes.c_float, "_f32", *args)


def zero_coupon_price(face: float, yield_rate: float, frequency: int, years: float) -> float:
    """Return the price of a zero-coupon bond."""
    return _zero(ctypes.c_double, "zero_coupon_price", face, yield_rate, frequency, years)


def zero_coupon_price_f32(face: float, yield_rate: float, frequency: int, years: float) -> float:
    """Return the price of a zero-coupon bond in binary32."""
    return _zero(ctypes.c_float, "zero_coupon_price_f32", face, yield_rate, frequency, years)


def zero_coupon_yield(price: float, face: float, frequency: int, years: float) -> float:
    """Return the yield of a zero-coupon bond."""
    return _zero(ctypes.c_double, "zero_coupon_yield", price, face, frequency, years)


def zero_coupon_yield_f32(price: float, face: float, frequency: int, years: float) -> float:
    """Return the yield of a zero-coupon bond in binary32."""
    return _zero(ctypes.c_float, "zero_coupon_yield_f32", price, face, frequency, years)


def day_count_factor(start: Date, end: Date, convention: int, next_coupon: Date | None = None, frequency: int = 0) -> DayCountFactor:  # noqa: E501
    """Return the fraction of a year between two dates; ICMA needs `next_coupon` and `frequency`."""
    return _factor(ctypes.c_double, "", start, end, convention, next_coupon, frequency)


def day_count_factor_f32(start: Date, end: Date, convention: int, next_coupon: Date | None = None, frequency: int = 0) -> DayCountFactor:  # noqa: E501
    """Return the day count factor in binary32."""
    return _factor(ctypes.c_float, "_f32", start, end, convention, next_coupon, frequency)


def days_between(start: Date, end: Date) -> int:
    """Return the number of days from `start` to `end` (negative when `end` is earlier)."""
    return _run("days_between", ctypes.c_int64, 1, *start, *end)[0]


def is_leap_year(year: int) -> bool:
    """Return True for a leap year of the Gregorian calendar."""
    return bool(_run("is_leap_year", ctypes.c_int32, 1, year)[0])
