# Copyright (c) 2026 Kevin J. Rice
"""Finite math: the compiled pyo3 module when present, else ctypes over the C library."""

try:
    from . import _native_pyo3
except ImportError:
    _native_pyo3 = None

if _native_pyo3 is not None:
    __version__: str = _native_pyo3.__version__

    class LibraryNotFoundError(OSError):
        """The C library was not found; only the ctypes layer raises this error."""

    __all__ = [*_native_pyo3.__all__, "LibraryNotFoundError", "__version__"]
    globals().update({name: getattr(_native_pyo3, name) for name in _native_pyo3.__all__})
else:
    from . import _cash_flows, _errors, _matrix, _native, _scalar, _tvm

    __version__ = _native.LIB.rm_finite_version().decode()
    _error_types = (_errors.FiniteMathError, *_errors.FiniteMathError.__subclasses__())
    __all__ = [cls.__name__ for cls in _error_types] + [
        "LibraryNotFoundError",
        "When",
        "__version__",
    ]
    _functions = (
        _native.ARGUMENTS
        | _native.SCALAR_ARGUMENTS
        | _native.CASH_ARGUMENTS
        | _native.MATRIX_ARGUMENTS
    )
    __all__ += ["Period"] + [name + suffix for name in _functions for suffix in ("", "_f32")]
    for _module in (_errors, _native, _tvm, _scalar, _cash_flows, _matrix):
        globals().update({name: getattr(_module, name) for name in __all__ if hasattr(_module, name)})
