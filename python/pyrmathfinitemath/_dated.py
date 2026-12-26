# Copyright (c) 2026 Kevin J. Rice
"""Present value and rate of return for cash flows on dates (ctypes over the C library)."""

import ctypes
import datetime as dt
import inspect
from collections.abc import Callable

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


def day_number(value: "int | dt.date") -> int:
    """Return the day number of a date (a time of day is cut) or a whole day number."""
    if isinstance(value, dt.date):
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


def _call(name: str, *, f32: bool, **given: object) -> tuple[float, ...]:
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
        code = function(*args, roots, MAX_ROOTS, ctypes.byref(found), ctypes.byref(detail))
        check(code, names, detail)
        return tuple(roots[: found.value])
    out = [scalar() for _ in range(2 if name.endswith("_u") else 1)]
    code = function(*args, *(ctypes.byref(o) for o in out), ctypes.byref(detail))
    check(code, names, detail)
    return tuple(o.value for o in out)


def _same_length(name: str, expected: int, found: int) -> None:
    if expected != found:
        raise LengthMismatchError(name, expected, found, "wrong array length")


def _make(
    name: str, order: tuple[str, ...], doc: str, *, f32: bool
) -> Callable[..., object]:
    """Build the public function of one dated C export, in binary64 or binary32."""

    def function(*args: object, **kwargs: object) -> object:
        given = dict(zip(order, args, strict=False))
        given.update(kwargs)
        for key, value in DEFAULTS.get(name, {}).items():
            given.setdefault(key, value)
        out = _call(name, f32=f32, **given)
        if name == "xirr_all":
            return list(out)
        return out if name.endswith("_u") else out[0]

    names = [{"day_numbers": "dates"}.get(o, o) for o in order]
    signature = inspect.Signature(
        [
            inspect.Parameter(
                n,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                default=DEFAULTS.get(name, {}).get(n, inspect.Parameter.empty),
            )
            for n in names
        ]
    )
    vars(function)["__signature__"] = signature
    function.__name__ = name + ("_f32" if f32 else "")
    for key, value in (("__doc__", doc + (" In binary32." if f32 else "")),):
        setattr(function, key, value)
    return function


DEFAULTS = {"xirr": {"guess": 0.1}, "xirr_u": {"guess": 0.1}}
_PUBLIC = {
    "npv_dated": (("rate", "amounts", "times"), "Return the present value at times in years."),
    "irr_dated": (("amounts", "times"), "Return the rate per year where the value is 0."),
    "xnpv": (
        ("rate", "amounts", "dates"),
        "Return the present value on dates (365-day year), at the first date.",
    ),
    "xnpv_with": (
        ("rate", "amounts", "dates", "year_days"),
        "Return the present value with a year of year_days days.",
    ),
    "xirr": (("amounts", "dates", "guess"), "Return the rate per year where the value is 0."),
    "xirr_all": (
        ("amounts", "dates", "low", "high"),
        "Return all rates between low and high (at most 64) where the value is 0.",
    ),
    "xnpv_u": (
        ("rate", "rate_std_dev", "amounts", "amount_std_devs", "dates"),
        "Return the present value and its standard deviation (independent inputs).",
    ),
    "xirr_u": (
        ("amounts", "amount_std_devs", "dates", "guess"),
        "Return the rate and its standard deviation (independent inputs).",
    ),
}
for _n, (_order, _doc) in _PUBLIC.items():
    for _f32 in (False, True):
        _f = _make(_n, tuple("day_numbers" if o == "dates" else o for o in _order), _doc, f32=_f32)
        globals()[_f.__name__] = _f
