# Copyright (c) 2026 Kevin J. Rice
"""The public names of the ctypes layer over the C library."""

from . import (
    _cash_flows,
    _errors,
    _matrix,
    _native,
    _scalar,
    _simplex,
    _tvm,
    _uncertain,
)

__version__: str = _native.LIB.rm_finite_version().decode()
_error_types = (_errors.FiniteMathError, *_errors.FiniteMathError.__subclasses__())
NAMES = [cls.__name__ for cls in _error_types] + [
    "LibraryNotFoundError",
    "When",
    "NearLimitWarning",
    "__version__",
]
_functions = (
    _native.ARGUMENTS | _native.SCALAR_ARGUMENTS | _native.CASH_ARGUMENTS | _native.MATRIX_ARGUMENTS
)
NAMES += ["Period"] + [name + suffix for name in _functions for suffix in ("", "_f32")]
NAMES += ["LpResult", "MAXIMIZE", "MINIMIZE", "LE", "EQ", "GE", "lp_solve", "lp_solve_exact", "lp_solve_steps"]
for _module in (_errors, _native, _tvm, _scalar, _cash_flows, _matrix, _uncertain, _simplex):
    globals().update({name: getattr(_module, name) for name in NAMES if hasattr(_module, name)})
