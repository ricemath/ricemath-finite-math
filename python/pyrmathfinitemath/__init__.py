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
    __all__ = ["LibraryNotFoundError", "__version__"]
    __all__ += list(_native_pyo3.__all__)
    globals().update(
        {name: getattr(_native_pyo3, name) for name in _native_pyo3.__all__}
    )
else:
    from . import _ctypes_layer

    __all__ = list(_ctypes_layer.NAMES)
    globals().update({name: getattr(_ctypes_layer, name) for name in __all__})
