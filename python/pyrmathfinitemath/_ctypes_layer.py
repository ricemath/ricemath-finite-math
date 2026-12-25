# Copyright (c) 2026 Kevin J. Rice
"""The public names of the ctypes layer over the C library."""

<<<<<<< HEAD
from . import _cash_flows, _dated, _errors, _matrix, _native, _scalar, _tvm, _uncertain
=======
from . import _bonds, _cash_flows, _errors, _matrix, _native, _scalar, _tvm, _uncertain
>>>>>>> c2960017da506b37c54f15782a45240292e0be52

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
NAMES += ["Convention", "BondPrice", "BondDuration", "DayCountFactor", "days_between", "is_leap_year"]
NAMES += [
    name + suffix
    for name in (
        "bond_price", "bond_yield", "bond_duration", "zero_coupon_price", "zero_coupon_yield",
        "day_count_factor",
    )
    for suffix in ("", "_f32")
]  # fmt: skip
NAMES += ["Period"] + [name + suffix for name in _functions for suffix in ("", "_f32")]
<<<<<<< HEAD
NAMES += [name + suffix for name in _dated.ARGUMENTS for suffix in ("", "_f32")]
for _module in (_errors, _native, _tvm, _scalar, _cash_flows, _dated, _matrix, _uncertain):
=======
for _module in (_errors, _native, _tvm, _scalar, _cash_flows, _bonds, _matrix, _uncertain):
>>>>>>> c2960017da506b37c54f15782a45240292e0be52
    globals().update({name: getattr(_module, name) for name in NAMES if hasattr(_module, name)})
