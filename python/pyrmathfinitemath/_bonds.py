# Copyright (c) 2026 Kevin J. Rice
"""Bond price, yield and duration, zero-coupon bonds and day count factors over the C ABI."""

import ctypes
import inspect
from collections.abc import Callable
from enum import IntEnum
from typing import Any, NamedTuple, cast

from . import _native as c
from ._errors import check

Date = tuple[int, int, int]


Convention = IntEnum(
    "Convention",
    "THIRTY_360_BOND_BASIS THIRTY_360_EUROPEAN ACTUAL_360 ACTUAL_365_FIXED ACTUAL_364"
    " ACTUAL_ACTUAL_ISDA ACTUAL_ACTUAL_ICMA",
    start=0,
)  # the values are the C day count codes


class BondPrice(NamedTuple):
    """Dirty price, accrued interest and clean price."""

    dirty: float
    accrued: float
    clean: float


class BondDuration(NamedTuple):
    """Macaulay and modified duration, convexity and the price change for 1 bp."""

    macaulay: float
    modified: float
    convexity: float
    price_change_1bp: float


class DayCountFactor(NamedTuple):
    """Exact fraction and its value."""

    numerator: int
    denominator: int
    factor: float


_Scalar = type[ctypes.c_double] | type[ctypes.c_float] | type[ctypes.c_int64] | type[ctypes.c_int32]
_Extra = Date | int | None
_Native = Callable[..., int]


_DATES = ("start_year", "start_month", "start_day", "end_year", "end_month", "end_day")
_BOND = ("face", "coupon_rate", "frequency", "periods", "redemption", "next_coupon_fraction")
_NAMES = {
    "bond_price": (*_BOND, "yield_rate", "out"),
    "bond_yield": ("dirty_price", *_BOND, "out"),
    "bond_duration": (*_BOND, "yield_rate", "out"),
    "zero_coupon_price": ("face", "yield_rate", "frequency", "years", "out"),
    "zero_coupon_yield": ("price", "face", "frequency", "years", "out"),
    "day_count_factor": (
        *_DATES,
        "convention",
        "next_year",
        "next_month",
        "next_day",
        "frequency",
        "out",
        "fraction",
    ),
    "days_between": (*_DATES, "out"),
    "is_leap_year": ("year", "out"),
}
_U32 = ("frequency", "periods", "start_month", "start_day", "end_month", "end_day")
_U32 += ("next_month", "next_day")
_I32 = ("year", "start_year", "end_year", "next_year", "convention")


def _bind(name: str, scalar: _Scalar) -> _Native:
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


def _run(name: str, scalar: _Scalar, count: int, *args: float) -> list[Any]:
    out = (scalar * count)()
    detail = c.ErrorDetail()
    code = _bind(name, scalar)(*args, out, ctypes.byref(detail))
    check(code, _NAMES[name.removesuffix("_f32")], detail)
    return list(out)


def _bond(scalar: _Scalar, name: str, count: int, args: tuple, start: int) -> list:
    before, bond, after = args[:start], args[start : start + 6], args[start + 6 :]
    _unsigned(frequency=bond[2], periods=bond[3])
    return _run(name, scalar, count, *before, *bond, *after)


def _sfx(scalar: _Scalar) -> str:
    return "_f32" if scalar is ctypes.c_float else ""


def _price(scalar: _Scalar, *args: float) -> BondPrice:
    d, a, k = _bond(scalar, "bond_price" + _sfx(scalar), 3, args, 0)
    return BondPrice(dirty=d, accrued=a, clean=k)


def _duration(scalar: _Scalar, *args: float) -> BondDuration:
    ma, mo, cx, bp = _bond(scalar, "bond_duration" + _sfx(scalar), 4, args, 0)
    return BondDuration(macaulay=ma, modified=mo, convexity=cx, price_change_1bp=bp)


def _yield(scalar: _Scalar, *args: float) -> float:
    return _bond(scalar, "bond_yield" + _sfx(scalar), 1, args, 1)[0]


def _zero(name: str, scalar: _Scalar, values: tuple[float, float, int, float]) -> float:
    _unsigned(frequency=values[2])
    return _run(name + _sfx(scalar), scalar, 1, *values)[0]


def _zero_price(
    scalar: _Scalar, face: float, yield_rate: float, frequency: int, years: float
) -> float:
    return _zero("zero_coupon_price", scalar, (face, yield_rate, frequency, years))


def _zero_yield(scalar: _Scalar, price: float, face: float, frequency: int, years: float) -> float:
    return _zero("zero_coupon_yield", scalar, (price, face, frequency, years))


def _factor(
    scalar: _Scalar, start: Date, end: Date, convention: int, *tail: _Extra, **named: _Extra
) -> DayCountFactor:
    names = ("next_coupon", "frequency")
    given = dict(zip(names, tail, strict=False)) | named
    next_coupon = cast("Date | None", given.get("next_coupon"))
    frequency = cast("int", given.get("frequency", 0))
    _unsigned(frequency=frequency)
    nxt = next_coupon if next_coupon is not None else (0, 0, 0)
    out, fraction, detail = scalar(), (ctypes.c_int64 * 2)(), c.ErrorDetail()
    function = _bind("day_count_factor" + _sfx(scalar), scalar)
    code = function(
        *start, *end, convention, *nxt, frequency, ctypes.byref(out), fraction, ctypes.byref(detail)
    )
    check(code, _NAMES["day_count_factor"], detail)
    return DayCountFactor(numerator=fraction[0], denominator=fraction[1], factor=out.value)


_FACTOR_PARAMETERS = [
    inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD, default=d)
    for n, d in (
        ("scalar", inspect.Parameter.empty),
        ("start", inspect.Parameter.empty),
        ("end", inspect.Parameter.empty),
        ("convention", inspect.Parameter.empty),
        ("next_coupon", None),
        ("frequency", 0),
    )
]
_factor.__dict__["__signature__"] = inspect.Signature(_FACTOR_PARAMETERS)


def _variant(impl: Callable[..., Any], scalar: _Scalar, name: str, doc: str) -> Callable[..., Any]:
    """Return `impl` fixed to one scalar type, under a public name."""

    def function(*args: float, **kwargs: int) -> object:
        return impl(scalar, *args, **kwargs)

    function.__name__ = function.__qualname__ = name
    function.__doc__ = doc
    parameters = list(inspect.signature(impl).parameters.values())[1:]
    if any(p.kind is p.VAR_POSITIONAL for p in parameters):
        names = [n for n in _NAMES[name.removesuffix("_f32")] if n != "out"]
        parameters = [
            inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for n in names
        ]
    function.__signature__ = inspect.Signature(parameters)  # type: ignore[attr-defined]
    return function


_DOUBLE, _SINGLE = ctypes.c_double, ctypes.c_float
bond_price = _variant(
    _price,
    _DOUBLE,
    "bond_price",
    "Return the dirty price, accrued interest and clean price of a bond.",
)
bond_price_f32 = _variant(_price, _SINGLE, "bond_price_f32", "Return the bond price in binary32.")
bond_yield = _variant(_yield, _DOUBLE, "bond_yield", "Return the yield a year for a dirty price.")
bond_duration = _variant(
    _duration,
    _DOUBLE,
    "bond_duration",
    "Return Macaulay and modified duration, convexity and the price change for 1 basis point.",
)
zero_coupon_price = _variant(
    _zero_price, _DOUBLE, "zero_coupon_price", "Return the price of a zero-coupon bond."
)
zero_coupon_yield = _variant(
    _zero_yield, _DOUBLE, "zero_coupon_yield", "Return the yield of a zero-coupon bond."
)
day_count_factor = _variant(
    _factor,
    _DOUBLE,
    "day_count_factor",
    "Return the fraction of a year between two dates; ICMA needs `next_coupon` and `frequency`.",
)

for _name, _impl in (
    ("bond_yield", _yield),
    ("bond_duration", _duration),
    ("zero_coupon_price", _zero_price),
    ("zero_coupon_yield", _zero_yield),
    ("day_count_factor", _factor),
):
    globals()[_name + "_f32"] = _variant(
        _impl, _SINGLE, _name + "_f32", f"Return `{_name}` in binary32."
    )


def days_between(start: Date, end: Date) -> int:
    """Return the number of days from `start` to `end` (negative when `end` is earlier)."""
    return int(_run("days_between", ctypes.c_int64, 1, *start, *end)[0])


def is_leap_year(year: int) -> bool:
    """Return True for a leap year of the Gregorian calendar."""
    return bool(_run("is_leap_year", ctypes.c_int32, 1, year)[0])
