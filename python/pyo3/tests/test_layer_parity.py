# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, compare their public names."""

import inspect
from fractions import Fraction

import pyrmathfinitemath
import pytest
from pyrmathfinitemath import _ctypes_layer, _errors
from pyrmathfinitemath import _native_pyo3 as compiled
from pyrmathfinitemath._number_forms_data import EXAMPLES, SPECS

# Names of the ctypes loader only; the compiled module loads no C library.
LOADER_ONLY = {"LibraryNotFoundError", "__version__"}


def ctypes_names() -> dict[str, object]:
    """Return the public names of the ctypes layer and their values."""
    names = [name for name in _ctypes_layer.NAMES if name not in LOADER_ONLY]
    return {name: getattr(_ctypes_layer, name) for name in names}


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
        if inspect.isclass(value) or not callable(value):
            assert value == getattr(compiled, name) or inspect.isclass(value)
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
    """Given pyo3, when number forms wrap public functions, then their backend stays compiled."""
    assert pyrmathfinitemath.FiniteMathError is compiled.FiniteMathError
    wrapped = {name for name, spec in SPECS.items() if spec["real"]}
    wrapped.update(name + "_f32" for name, spec in SPECS.items() if spec["real"] and spec["f32"])
    for name in compiled.__all__:
        public, native = getattr(pyrmathfinitemath, name), getattr(compiled, name)
        if name in wrapped:
            assert public.__wrapped__ is native, name
            assert inspect.signature(public) == inspect.signature(native), name
        else:
            assert public is native, name


@pytest.mark.parametrize("name", list(EXAMPLES))
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_package_float_bits_match_compiled(name: str, suffix: str) -> None:
    """Given manifest examples as floats, when wrapped, then compiled result bits stay equal."""
    args = [
        float(Fraction(*value)) if kind == "double" else value
        for (kind, _), value in zip(SPECS[name]["params"], EXAMPLES[name], strict=True)
    ]
    public = getattr(pyrmathfinitemath, name + suffix)
    native = getattr(compiled, name + suffix)
    assert public(*args).hex() == native(*args).hex()
