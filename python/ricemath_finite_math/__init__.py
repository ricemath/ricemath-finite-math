# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath finite math."""

from . import _errors, _native, _tvm

__version__: str = _native.LIB.rm_finite_version().decode()
_error_types = (_errors.FiniteMathError, *_errors.FiniteMathError.__subclasses__())
__all__ = [cls.__name__ for cls in _error_types] + ["LibraryNotFoundError", "When", "__version__"]
__all__ += [name + suffix for name in _native.ARGUMENTS for suffix in ("", "_f32")]
for _module in (_errors, _native, _tvm):
    globals().update({name: getattr(_module, name) for name in __all__ if hasattr(_module, name)})
