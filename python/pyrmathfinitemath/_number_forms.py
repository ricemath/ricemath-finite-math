# Copyright (c) 2026 Kevin J. Rice
"""Dispatch generated number forms while retaining the installed plain implementation."""

import ctypes
import inspect
import math
import sys
from collections.abc import Callable, Iterable, Sequence
from fractions import Fraction
from functools import wraps
from typing import Any, Protocol, cast

from . import _native as c
from ._errors import FiniteMathError, check
from ._number_forms_data import SPECS


class _FlatArray(Protocol):
    """The array surface inspected without importing NumPy."""

    flat: Iterable[object]


class _Ratio(ctypes.Structure):
    """The C ABI's signed 64-bit exact input pair."""

    _fields_ = [("num", ctypes.c_int64), ("den", ctypes.c_int64)]


def _checked(value: object) -> object:
    """Reject bool and loss of integer precision before entering a float binding."""
    if isinstance(value, bool):
        message = "bool is not a real number argument"
        raise TypeError(message)
    if isinstance(value, (int, Fraction)):
        try:
            result = float(value)
        except OverflowError as exc:
            message = "integer or ratio must be representable in f64"
            raise ValueError(message) from exc
        if not math.isfinite(result) or (
            (isinstance(value, int) or value.denominator == 1) and result != value
        ):
            message = "integer must be exactly representable in f64"
            raise ValueError(message)
        return result
    if isinstance(value, Sequence) and not isinstance(value, (str, bytes)):
        return [_checked(v) for v in value]
    return value


def _leaves(value: object) -> list[object]:
    """Inspect sequence elements without importing an optional array package."""
    if isinstance(value, Sequence) and not isinstance(value, (str, bytes)):
        return [leaf for item in value for leaf in _leaves(item)]
    # numpy arrays need not register as Sequence.
    if type(value).__module__.startswith("numpy") and getattr(value, "ndim", 0):
        return list(cast("_FlatArray", value).flat)
    return [value]


def _ratio_call(spec: dict, values: dict[str, Any]) -> float:
    """Call the generated C ratio entry with caller-owned output and error detail."""
    function = getattr(c.LIB, spec["c_ratio"])
    types = {"double": _Ratio, "uint32_t": ctypes.c_uint32, "int32_t": ctypes.c_int32}
    function.argtypes = [types[t] for t, _ in spec["params"]] + [
        ctypes.POINTER(ctypes.c_double),
        ctypes.POINTER(c.ErrorDetail),
    ]
    function.restype = ctypes.c_int32
    args = []
    for kind, key in spec["params"]:
        value = values[key]
        if kind == "double":
            pair = Fraction(value)
            if not (-(2**63) <= pair.numerator < 2**63 and 0 < pair.denominator < 2**63):
                message = f"{key}: ratio must fit signed 64-bit numerator and denominator"
                raise ValueError(message)
            value = _Ratio(pair.numerator, pair.denominator)
        args.append(value)
    out, detail = ctypes.c_double(), c.ErrorDetail()
    code = function(*args, ctypes.byref(out), ctypes.byref(detail))
    try:
        check(code, (*values, "out"), detail)
    except FiniteMathError as exc:
        assert __package__ is not None
        public = getattr(sys.modules[__package__], type(exc).__name__)
        if public is type(exc):
            raise
        error = public(str(exc))
        error.__dict__.update(exc.__dict__)
        raise error from exc
    return out.value


def _validate(values: dict, spec: dict) -> None:
    """Reject bool and invalid integer controls before any C conversion."""
    integers = {key for kind, key in spec.get("params", []) if kind == "uint32_t"}
    for key, value in values.items():
        if isinstance(value, bool):
            message = f"{key}: bool is not a number argument"
            raise TypeError(message)
        if key in integers and (not isinstance(value, int) or not 0 <= value < 2**32):
            message = f"{key} must be an integer in 0..2**32"
            raise ValueError(message)


def _wrap(plain: Callable, single: Callable | None, spec: dict) -> Callable:
    """Keep the existing call signature and select a form using only real arguments."""
    signature = inspect.signature(plain)

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        values = bound.arguments
        keys = [key for key in spec["real"] if key in values]
        leaves = [leaf for key in keys for leaf in _leaves(values[key])]
        _validate(values, spec)
        for leaf in leaves:
            _checked(leaf)
        numpy = sys.modules.get("numpy")
        float32 = getattr(numpy, "float32", None)
        if (
            single is not None
            and leaves
            and float32 is not None
            and all(isinstance(v, float32) for v in leaves)
        ):
            return single(*bound.args, **bound.kwargs)
        exact = leaves and all(isinstance(v, (int, Fraction)) for v in leaves)
        if exact and spec["ratio"]:
            if values.get("when", 0) not in (0, 1):
                message = "when must be 0 or 1"
                raise ValueError(message)
            return _ratio_call(spec, values)
        if any(isinstance(v, (int, Fraction)) for v in leaves):
            for key in keys:
                values[key] = _checked(values[key])
        return plain(*bound.args, **bound.kwargs)

    return call


def install(namespace: dict[str, Any]) -> None:
    """Apply the generated manifest to the selected ctypes or compiled public surface."""
    for name, spec in SPECS.items():
        plain = namespace.get(name)
        if callable(plain) and spec["real"]:
            single = namespace.get(name + "_f32") if spec["f32"] else None
            namespace[name] = _wrap(plain, single, spec)
            if single is not None:
                namespace[name + "_f32"] = _wrap(single, None, spec | {"ratio": False})
