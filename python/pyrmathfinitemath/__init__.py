# Copyright (c) 2026 Kevin J. Rice
"""Finite math: the compiled pyo3 module when present, else ctypes over the C library."""

try:
    from . import _native_pyo3
except ImportError:
    _native_pyo3 = None

if _native_pyo3 is not None:

    class LibraryNotFoundError(OSError):
        """The C library was not found; only the ctypes layer raises this error."""

    __version__: str = _native_pyo3.__version__
    _names = ["LibraryNotFoundError", "__version__", *_native_pyo3.__all__]
    globals().update({name: getattr(_native_pyo3, name) for name in _native_pyo3.__all__})
else:
    from . import _ctypes_layer

    _names = _ctypes_layer.NAMES.copy()
    globals().update({name: getattr(_ctypes_layer, name) for name in _names})

from ._when import When  # one IntEnum in both layers

globals()["When"] = When
_names = [*_names, "When"] if "When" not in _names else _names

# The whole-task records: ctypes over the C library, in both builds. Not yet in the compiled module.
WHOLE_TASK_NAMES = [
    "LoanSummary", "LoanTerms", "LoanComparison", "ExtraPaymentEffect", "SavingsGoal",
    "loan_summary", "loan_compare", "extra_payment_effect", "savings_goal",
]  # fmt: skip

try:
    from . import _whole_task
except OSError:  # the C library is not installed beside the compiled module
    _whole_task = None
if _whole_task is not None:
    globals().update({name: getattr(_whole_task, name) for name in WHOLE_TASK_NAMES})
    _names = [*_names, *WHOLE_TASK_NAMES]

__all__: list[str] = []
__all__[:] = _names

from ._number_forms import install as _install_number_forms

_install_number_forms(globals())
