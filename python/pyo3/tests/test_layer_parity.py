# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, compare their public names."""

import inspect

from pyrmfinitemath import _cash_flows, _errors, _matrix, _native, _scalar, _tvm
from pyrmfinitemath import _native_pyo3 as compiled

# Names of the ctypes loader only; the compiled module loads no C library.
LOADER_ONLY = {"LibraryNotFoundError", "__version__"}


def ctypes_names() -> dict[str, object]:
    """Return the public names of the ctypes layer, built as its __init__ builds them."""
    error_types = (_errors.FiniteMathError, *_errors.FiniteMathError.__subclasses__())
    functions = (
        _native.ARGUMENTS | _native.SCALAR_ARGUMENTS | _native.CASH_ARGUMENTS | _native.MATRIX_ARGUMENTS
    )
    names = [cls.__name__ for cls in error_types] + ["When", "Period"]
    names += [name + suffix for name in functions for suffix in ("", "_f32")]
    modules = (_errors, _native, _tvm, _scalar, _cash_flows, _matrix)
    return {name: next(getattr(m, name) for m in modules if hasattr(m, name)) for name in names}


def shape(function: object) -> list[tuple[str, object, bool]]:
    """Return name, kind and whether a default exists, for each parameter."""
    parameters = inspect.signature(function).parameters.values()  # type: ignore[arg-type]
    return [(p.name, p.kind, p.default is not p.empty) for p in parameters]


def test_every_ctypes_name_in_pyo3() -> None:
    """Given both layers, when names are compared, then each ctypes name is in pyo3."""
    names = ctypes_names()
    assert len(names) > 80
    missing = sorted(set(names) - set(compiled.__all__) - LOADER_ONLY)
    assert missing == []


def test_same_signatures() -> None:
    """Given both layers, when functions are inspected, then the parameters agree."""
    differences = []
    for name, value in ctypes_names().items():
        if inspect.isclass(value):
            continue
        if shape(value) != shape(getattr(compiled, name)):
            differences.append(f"{name}: {shape(value)} != {shape(getattr(compiled, name))}")
    assert differences == []


def test_same_error_classes() -> None:
    """Given both layers, when error classes are compared, then names and bases agree."""
    ctypes_errors = {_errors.FiniteMathError, *_errors.FiniteMathError.__subclasses__()}
    for cls in ctypes_errors:
        other = getattr(compiled, cls.__name__)
        assert issubclass(other, compiled.FiniteMathError)
        assert issubclass(other, Exception)
        base = cls.__base__.__name__
        assert other.__base__.__name__ == ("Exception" if base == "Exception" else base)
    compiled_errors = {n for n in compiled.__all__ if n.endswith("Error")}
    assert compiled_errors == {cls.__name__ for cls in ctypes_errors}


def test_package_uses_compiled_module() -> None:
    """Given the compiled module is importable, when the package loads, then it is in use."""
    import pyrmfinitemath

    assert pyrmfinitemath._native_pyo3 is compiled
    assert pyrmfinitemath.FiniteMathError is compiled.FiniteMathError
    assert pyrmfinitemath.payment is compiled.payment
