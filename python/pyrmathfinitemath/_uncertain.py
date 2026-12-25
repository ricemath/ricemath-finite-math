# Copyright (c) 2026 Kevin J. Rice
"""Uncertain inputs for the plain functions, used only after the plain path rejects an argument."""

import ctypes
import warnings
from collections.abc import Callable, Sequence
from itertools import chain
from typing import Any

from . import _native as c
from ._errors import InvalidInputError, NoValueError, check

NOTE_NEAR_LIMIT = 1
NOTE_UNAVAILABLE = 2
STD_DEV_STATUS = 16
NO_VALUE_KIND = 4
EXACT_ARGUMENTS = ("per", "periods_per_year", "life", "period", "k", "when")
AMORTIZATION = ("balance_after", "total_interest", "total_paid", "schedule")


class NearLimitWarning(UserWarning):
    """An input is near a limit or a nearby corner of the model."""


def is_measured(value: object) -> bool:
    """Return true when the value has nominal and std_dev attributes."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def reject_measured_array(name: str, values: Sequence[object]) -> None:
    """Raise a clear TypeError when a batch array holds a measured number."""
    if any(is_measured(value) for value in values):
        message = f"{name}: batch arrays take plain numbers, not measured numbers"
        raise TypeError(message)


class UncertainRecord:
    """Named outputs; an unavailable output is None and its reason is in `unavailable`."""

    def __init__(self, fields: dict[str, object], unavailable: dict[str, str]) -> None:
        """Keep the available fields as attributes and the reasons in a map."""
        self.__dict__.update(dict.fromkeys(unavailable))
        self.__dict__.update(fields)
        self.unavailable = unavailable.copy()

    def __repr__(self) -> str:
        """Show the fields and the reasons."""
        shown = {k: v for k, v in self.__dict__.items() if k != "unavailable"}
        return f"UncertainRecord({shown!r}, unavailable={self.unavailable!r})"


def record(fields: dict[str, object], unavailable: dict[str, str]) -> UncertainRecord:
    """Build a record; a single output or only unavailable outputs raise the binding error."""
    if len(fields) + len(unavailable) <= 1 or not fields:
        name, reason = next(iter(unavailable.items()), ("", ""))
        raise NoValueError(name, reason)
    return UncertainRecord(fields, unavailable)


def _correlation(inputs: list[Any]) -> list[float] | None:
    """Return a row-major correlation matrix from `covariance`, or None for the identity."""
    n = len(inputs)
    sds = [float(x.std_dev) if is_measured(x) else 0.0 for x in inputs]
    matrix = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    found = False
    for i in range(n):
        for j in range(i + 1, n):
            if (
                not (is_measured(inputs[i]) and is_measured(inputs[j]))
                or sds[i] * sds[j] == 0
            ):
                continue
            if inputs[i] is inputs[j]:
                value = 1.0
            elif hasattr(inputs[i], "covariance"):
                value = float(inputs[i].covariance(inputs[j])) / (sds[i] * sds[j])
            else:
                continue
            matrix[i][j] = matrix[j][i] = value
            found = found or value != 0.0
    return list(chain.from_iterable(matrix)) if found else None


def _exact_and_names(
    base: str, arguments: tuple[str, ...], values: dict
) -> tuple[list[str], tuple[str, ...]]:
    """Split the exact selector arguments from the measurable ones."""
    if base == "schedule":
        message = "schedule does not take measured numbers"
        raise TypeError(message)
    exact = [
        arg
        for arg in arguments[:-1]
        if arg in EXACT_ARGUMENTS or (arg == "nper" and base in AMORTIZATION)
    ]
    for arg in exact:
        if is_measured(values[arg]):
            message = f"{arg} is an exact selector and cannot be a measured number"
            raise TypeError(message)
    return exact, tuple(arg for arg in arguments[:-1] if arg not in exact)


def _native(base: str, exact: list[str], *, f32: bool) -> Callable[..., int]:
    """Return the C propagate function with its argument types set."""
    scalar = ctypes.c_float if f32 else ctypes.c_double
    function = getattr(
        c.LIB, "rm_finite_" + base + ("_propagate_f32" if f32 else "_propagate")
    )
    pointer = ctypes.POINTER(scalar)
    function.restype = ctypes.c_int32
    function.argtypes = (
        [pointer, pointer, pointer]
        + [ctypes.c_int32 if arg == "when" else ctypes.c_uint32 for arg in exact]
        + [pointer, pointer, ctypes.POINTER(ctypes.c_int32), pointer]
        + [ctypes.POINTER(c.ErrorDetail)]
    )
    return function


def _raise_for_code(
    code: int, names: tuple[str, ...], output: str, detail: c.ErrorDetail
) -> None:
    """Raise the binding error that names the input or output for a C error code."""
    kind = c.LIB.rm_finite_error_kind(code)
    if kind == NO_VALUE_KIND:
        raise NoValueError(output, detail.reason.decode())
    if code & 255 == STD_DEV_STATUS:
        position = (code >> 8) - 1
        label = "std_dev of " + (
            names[position] if 0 <= position < len(names) else "input"
        )
        raise InvalidInputError(label, detail.reason.decode())
    check(code, names, detail)


def propagate(
    name: str, arguments: tuple[str, ...], values: dict, *, f32: bool
) -> object:
    """Evaluate one scalar function with measured inputs; return a value of the caller's type."""
    base = name.removesuffix("_f32")
    exact, names = _exact_and_names(base, arguments, values)
    inputs = [values[arg] for arg in names]
    n = len(inputs)
    nominal = [float(x.nominal) if is_measured(x) else float(x) for x in inputs]
    sds = [float(x.std_dev) if is_measured(x) else 0.0 for x in inputs]
    corr = _correlation(inputs)
    scalar = ctypes.c_float if f32 else ctypes.c_double
    function = _native(base, exact, f32=f32)
    out_value, out_sd, note, detail = (
        scalar(),
        scalar(),
        ctypes.c_int32(),
        c.ErrorDetail(),
    )
    grad = (scalar * n)()
    code = function(
        (scalar * n)(*nominal),
        (scalar * n)(*sds),
        None if corr is None else (scalar * (n * n))(*corr),
        *[int(values[arg]) for arg in exact],
        ctypes.byref(out_value),
        ctypes.byref(out_sd),
        ctypes.byref(note),
        grad,
        ctypes.byref(detail),
    )
    if code:
        _raise_for_code(code, names, arguments[-1], detail)
    kind, position = note.value & 255, (note.value >> 8) - 1
    if kind == NOTE_UNAVAILABLE:
        record({}, {arguments[-1]: "the output has no finite standard deviation here"})
    if kind == NOTE_NEAR_LIMIT:
        where = (
            f"input {names[position]}" if 0 <= position < n else "a seam of the model"
        )
        warnings.warn(
            NearLimitWarning(f"{base}: {where} is near a limit"), stacklevel=4
        )
    result = out_value.value
    for x, g, nom in zip(inputs, grad, nominal, strict=True):
        if is_measured(x):
            result = result + g * (x - nom)
    return result
