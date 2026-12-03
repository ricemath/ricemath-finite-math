# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath finite math."""

from . import _errors, _native, _tvm

__version__: str = _native.LIB.rm_finite_version().decode()
__all__ = [
    "FiniteMathError",
    "InvalidInputError",
    "LengthMismatchError",
    "SingularError",
    "NoValueError",
    "NoSolutionError",
    "LibraryNotFoundError",
    "When",
    "__version__",
] + [name + suffix for name in _native.ARGUMENTS for suffix in ("", "_f32")]
for _module in (_errors, _native, _tvm):
    globals().update({name: getattr(_module, name) for name in __all__ if hasattr(_module, name)})
