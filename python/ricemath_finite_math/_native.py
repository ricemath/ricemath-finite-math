# Copyright (c) 2026 Kevin J. Rice
"""Load and describe the stateless C ABI using only ctypes."""

import ctypes
import os
import sys
from pathlib import Path

RM_FINITE_DETAIL_EXPECTED = 1
RM_FINITE_DETAIL_FOUND = 2
RM_FINITE_DETAIL_INDEX = 4
RM_FINITE_DETAIL_EXPECTED_VALUE = 8
RM_FINITE_DETAIL_FOUND_VALUE = 16
ARGUMENTS = {
    "fv": ("rate", "nper", "pmt", "pv", "when", "out"),
    "pv": ("rate", "nper", "pmt", "fv", "when", "out"),
    "pmt": ("rate", "nper", "pv", "fv", "when", "out"),
    "nper": ("rate", "pmt", "pv", "fv", "when", "out"),
    "rate": ("nper", "pmt", "pv", "fv", "when", "out"),
    "ipmt": ("rate", "per", "nper", "pv", "fv", "when", "out"),
    "ppmt": ("rate", "per", "nper", "pv", "fv", "when", "out"),
}


class LibraryNotFoundError(OSError):
    """The configured library or repository default could not be loaded."""


class ErrorDetail(ctypes.Structure):
    """Caller-owned rm_finite_error_detail, in header order."""

    _fields_ = [
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    ]


class Period(ctypes.Structure):
    """Mirror of rm_finite_period."""

    _fields_ = [("number", ctypes.c_uint32)] + [
        (name, ctypes.c_double) for name in ("payment", "interest", "principal", "balance")
    ]


class PeriodF32(ctypes.Structure):
    """Mirror of rm_finite_period_f32."""

    _fields_ = [("number", ctypes.c_uint32)] + [
        (name, ctypes.c_float) for name in ("payment", "interest", "principal", "balance")
    ]


def load() -> ctypes.CDLL:
    """Load an explicit library path, or the repository release library."""
    filename = {
        "darwin": "libricemath_finite_math_capi.dylib",
        "win32": "ricemath_finite_math_capi.dll",
    }.get(sys.platform, "libricemath_finite_math_capi.so")
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    selected = os.environ.get("RICEMATH_FINITE_MATH_LIB", str(default))
    try:
        lib = ctypes.CDLL(selected)
    except OSError as exc:
        message = f"RICEMATH_FINITE_MATH_LIB={selected}; repository default={default}: {exc}"
        raise LibraryNotFoundError(message) from exc
    for name in (
        "rm_finite_error_kind",
        "rm_finite_error_kind_name",
        "rm_finite_status_name",
        "rm_finite_version",
    ):
        function = getattr(lib, name)
        function.argtypes = [] if name == "rm_finite_version" else [ctypes.c_int32]
        function.restype = ctypes.c_int32 if name == "rm_finite_error_kind" else ctypes.c_char_p
    for name, arguments in ARGUMENTS.items():
        for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            function = getattr(lib, "rm_finite_" + name + suffix)
            function.argtypes = [
                ctypes.c_uint32 if arg == "per" else scalar for arg in arguments[:-2]
            ] + [ctypes.c_int32, ctypes.POINTER(scalar), ctypes.POINTER(ErrorDetail)]
            function.restype = ctypes.c_int32
    return lib


LIB = load()
