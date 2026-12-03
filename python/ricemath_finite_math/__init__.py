# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath finite math."""

from . import _cash_flows, _errors, _native, _scalar, _tvm

__version__: str = _native.LIB.rm_finite_version().decode()
_error_types = (_errors.FiniteMathError, *_errors.FiniteMathError.__subclasses__())
__all__ = [cls.__name__ for cls in _error_types] + ["LibraryNotFoundError", "When", "__version__"]
__all__ += [name + suffix for name in _native.ARGUMENTS for suffix in ("", "_f32")]
__all__ += ["Period"] + [
    name + suffix
    for name in (_native.SCALAR_ARGUMENTS | _native.CASH_ARGUMENTS)
    for suffix in ("", "_f32")
]
for _module in (_errors, _native, _tvm, _scalar, _cash_flows):
    globals().update({name: getattr(_module, name) for name in __all__ if hasattr(_module, name)})
