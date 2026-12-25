# Copyright (c) 2026 Kevin J. Rice
"""Load and describe the stateless C ABI using only ctypes."""

import ctypes
import importlib.util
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

SCALAR_ARGUMENTS = {
    "simple_interest": ("principal", "rate", "time", "out"),
    "compound_amount": ("principal", "annual_rate", "periods_per_year", "years", "out"),
    "continuous_amount": ("principal", "annual_rate", "years", "out"),
    "effective_rate": ("nominal_rate", "periods_per_year", "out"),
    "nominal_rate": ("effective_rate", "periods_per_year", "out"),
    "time_to_multiple": ("rate", "multiple", "out"),
    "annuity_pv": ("rate", "nper", "payment", "when", "out"),
    "annuity_fv": ("rate", "nper", "payment", "when", "out"),
    "growing_annuity_pv": ("rate", "growth", "nper", "payment", "out"),
    "perpetuity": ("rate", "payment", "when", "out"),
    "growing_perpetuity": ("rate", "growth", "payment", "out"),
    "sinking_fund_payment": ("rate", "nper", "future_value", "when", "out"),
    "straight_line": ("cost", "salvage", "life", "out"),
    "declining_balance": ("cost", "salvage", "life", "period", "out"),
    "double_declining_balance": ("cost", "salvage", "life", "period", "out"),
    "sum_of_years_digits": ("cost", "salvage", "life", "period", "out"),
    "balance_after": ("rate", "nper", "principal", "k", "out"),
    "total_interest": ("rate", "nper", "principal", "out"),
    "total_paid": ("rate", "nper", "principal", "out"),
    "schedule": ("rate", "nper", "principal", "out"),
}
CASH_ARGUMENTS = {
    "npv": ("rate", "values", "count", "out"),
    "irr": ("values", "count", "out"),
    "mirr": ("values", "count", "finance_rate", "reinvest_rate", "out"),
}

MATRIX_ARGUMENTS = {
    "add": ("rows", "cols", "a", "b", "out"),
    "multiply": ("m", "k", "p", "a", "b", "out"),
    "power": ("n", "a", "e", "out", "work"),
    "determinant": ("n", "a", "work", "out"),
    "solve": ("n", "a", "b", "x", "work"),
    "inverse": ("n", "a", "out", "work"),
    "is_row_stochastic": ("n", "p", "tol", "out"),
    "distribution_after": ("n", "p", "start", "steps", "out", "work"),
    "stationary_distribution": ("n", "p", "out", "work"),
    "fundamental_matrix": ("t", "q", "out", "work"),
    "expected_steps": ("t", "q", "out", "work"),
    "absorption_probabilities": ("t", "a", "q", "r", "out", "work"),
}


class LibraryNotFoundError(OSError):
    """The configured library or repository default could not be loaded."""


class ErrorDetail(ctypes.Structure):
    """Caller-owned rm_finite_error_detail, in header order."""

    _fields_ = (
        [("code", ctypes.c_int32), ("set", ctypes.c_uint32)]
        + [(name, ctypes.c_uint64) for name in ("expected", "found", "index")]
        + [(name, ctypes.c_double) for name in ("expected_value", "found_value")]
        + [("field", ctypes.c_char * 32), ("reason", ctypes.c_char * 128)]
    )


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


def candidates() -> tuple[str | None, Path, Path]:
    """Return the explicit path, the installed wheel path and the repository path."""
    extension = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    prefix = "" if sys.platform == "win32" else "lib"
    filename = f"{prefix}ricemath_finite_math_capi.{extension}"
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    return os.environ.get("RICEMATH_FINITE_MATH_LIB"), bundled, default


def module_file() -> Path | None:
    """Return the file of the compiled pyo3 module, found without importing it."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    origin = None if spec is None else spec.origin
    return Path(origin) if origin and Path(origin).is_file() else None


def load() -> ctypes.CDLL:
    """Load the explicit path, the wheel library, the repository library, or the pyo3 module file."""
    explicit, bundled, default = candidates()
    module = module_file()
    fallback = bundled if bundled.is_file() else default
    if explicit is None and not fallback.is_file() and module is not None:
        fallback = module
    selected = explicit if explicit is not None else str(fallback)
    try:
        lib = ctypes.CDLL(selected)
    except OSError as exc:
        message = (
            f"RICEMATH_FINITE_MATH_LIB={explicit}; installed wheel library={bundled}; "
            f"repository default={default}; pyo3 module file={module}: {exc}"
        )
        raise LibraryNotFoundError(message) from exc
    for name in ("error_kind", "error_kind_name", "status_name", "version"):
        function = getattr(lib, "rm_finite_" + name)
        function.argtypes = [] if name == "version" else [ctypes.c_int32]
        function.restype = ctypes.c_int32 if name == "error_kind" else ctypes.c_char_p
    for name, arguments in (
        ARGUMENTS | SCALAR_ARGUMENTS | CASH_ARGUMENTS | MATRIX_ARGUMENTS
    ).items():
        for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            function = getattr(lib, "rm_finite_" + name + suffix)
            types = dict.fromkeys(("values", "out"), ctypes.POINTER(scalar))
            types.update(when=ctypes.c_int32, count=ctypes.c_size_t)
            integers = ("per", "periods_per_year", "life", "period", "k")
            types.update(dict.fromkeys(integers, ctypes.c_uint32))
            if name in ("balance_after", "total_interest", "total_paid", "schedule"):
                types["nper"] = ctypes.c_uint32
            if name == "schedule":
                types["out"] = ctypes.POINTER(PeriodF32 if suffix else Period)
            if name in MATRIX_ARGUMENTS:
                types.update(
                    dict.fromkeys(
                        ("a", "b", "p", "q", "r", "start", "x", "work"),
                        ctypes.POINTER(scalar),
                    ),
                )
                dimensions = {
                    "add": ("rows", "cols"),
                    "multiply": ("m", "k", "p"),
                    "absorption_probabilities": ("t", "a"),
                }.get(name, ("n", "t"))
                types.update(dict.fromkeys(dimensions, ctypes.c_size_t))
                types.update(e=ctypes.c_uint32, steps=ctypes.c_uint32)
                if name == "is_row_stochastic":
                    types["out"] = ctypes.POINTER(ctypes.c_int32)
            function.argtypes = [types.get(arg, scalar) for arg in arguments] + [
                ctypes.POINTER(ErrorDetail),
            ]
            function.restype = ctypes.c_int32
    return lib


LIB = load()
