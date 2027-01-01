# Copyright (c) 2026 Kevin J. Rice
"""Given typed real arguments, verify dispatch without changing float results."""

import csv
import re
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathfinitemath as fm
import pytest
from pyrmathfinitemath._number_forms_data import EXAMPLES, SPECS


def test_checked_integer() -> None:
    """Given an inexact integer, when mixed with floats, then reject rounding."""
    with pytest.raises(ValueError, match="representable"):
        fm.simple_interest(2**53 + 1, 0.05, 2.0)


def test_ratio_and_bool() -> None:
    """Given exact inputs, when dispatched, then retain the ratio or reject bool."""
    assert fm.simple_interest(100, Fraction(1, 20), 2) == fm.simple_interest(100.0, 0.05, 2.0)
    with pytest.raises(TypeError, match="bool"):
        fm.simple_interest(principal=True, rate=0.05, time=2.0)


@pytest.mark.parametrize("name", list(EXAMPLES))
def test_manifest_scalar_examples(name: str) -> None:
    """Given each scalar index example, when dispatched, then match its plain result."""
    params = SPECS[name]["params"]
    exact = [Fraction(*v) if isinstance(v, list) else v for v in EXAMPLES[name]]
    plain = [
        float(v) if kind == "double" else v for (kind, _), v in zip(params, exact, strict=True)
    ]
    function = getattr(fm, name)
    assert function(*exact) == function(*plain)
    integral = [v.numerator if isinstance(v, Fraction) else v for v in exact]
    integral_plain = [
        float(v) if kind == "double" else v for (kind, _), v in zip(params, integral, strict=True)
    ]
    try:
        expected = function(*integral_plain)
    except fm.FiniteMathError as error:
        with pytest.raises(type(error)) as caught:
            function(*integral)
        expected_status, actual_status = error.status, caught.value.status
    else:
        expected_status = actual_status = 0
        assert function(*integral) == expected
    assert actual_status == expected_status
    single = getattr(fm, name + "_f32")
    assert single(*plain) == single(*exact)
    for index, (kind, _) in enumerate(params):
        if kind != "double":
            continue
        changed = plain.copy()
        changed[index] = 2**53 + 1
        with pytest.raises(ValueError, match="representable"):
            function(*changed)
        changed = exact.copy()
        changed[index] = 2**53 + 1
        with pytest.raises(ValueError, match="representable"):
            function(*changed)
        changed = plain.copy()
        changed[index] = 1e40
        with pytest.raises(fm.FiniteMathError):
            single(*changed)


def test_manifest_coverage() -> None:
    """Given the index, when coverage runs, then every form exists or has a page reason."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    with (root / "docs/number-forms.tsv").open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    assert set(SPECS) == {r["function"] for r in rows}
    for row in rows:
        name = row["function"]
        for form in ("f32", "ratio", "integer"):
            if row[form] == "-":
                assert not SPECS[name]["ratio" if form == "integer" else form]
            elif SPECS[name]["ratio" if form == "integer" else form]:
                assert callable(getattr(fm, name + ("_f32" if form == "f32" else "")))
                if form != "f32":
                    assert name in EXAMPLES
            else:
                assert f"| `{name}` | {form} |" in page


def test_numpy_dispatch() -> None:
    """Given float32 real inputs, when dispatched, then use the existing f32 result."""
    np = pytest.importorskip("numpy")

    for name, examples in EXAMPLES.items():
        params = SPECS[name]["params"]
        args = [
            np.float32(float(Fraction(*v))) if kind == "double" else v
            for (kind, _), v in zip(params, examples, strict=True)
        ]
        assert getattr(fm, name)(*args) == getattr(fm, name + "_f32")(*args)


def test_zero_denominator() -> None:
    """Given a zero denominator, when constructing an input ratio, then reject it."""
    with pytest.raises(ZeroDivisionError):
        fm.simple_interest(100, Fraction(1, 0), 2)


def test_numpy_array_dispatch() -> None:
    """Given float32 array inputs, when dispatched, then inspect all array elements."""
    np = pytest.importorskip("numpy")
    values = np.array([-100.0, 60.0, 60.0], dtype=np.float32)
    rate = np.float32(0.05)
    assert fm.npv(rate, values) == fm.npv_f32(rate, values)
    with pytest.raises(TypeError, match="bool"):
        fm.npv(0.05, np.array([-100, True], dtype=object))


def test_no_numpy_import() -> None:
    """Given no NumPy import, when loading and using the package, then NumPy stays unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; import pyrmathfinitemath as fm; "
                "fm.simple_interest(100.0, 0.05, 2.0); assert 'numpy' not in sys.modules"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr


@pytest.mark.parametrize("name", [name for name, spec in SPECS.items() if spec["f32"]])
def test_each_f32_binding_example(name: str) -> None:
    """Given each binding example, when its real inputs are float32, then use its f32 form."""
    pytest.importorskip("numpy")
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    section = page.split("### `" + name + "`\n", 1)[1]
    example = re.search(r"```python\n(.*?)```", section, re.DOTALL)
    assert example is not None
    setup = """
import dataclasses
import inspect
import numpy as np
import pyrmathfinitemath as fm
from pyrmathfinitemath._number_forms_data import SPECS

def convert(value):
    if isinstance(value, (tuple, list)):
        return [convert(item) for item in value]
    return np.float32(value)

def flatten(value):
    if dataclasses.is_dataclass(value):
        return flatten(dataclasses.astuple(value))
    if isinstance(value, (list, tuple)):
        return [flatten(item) for item in value]
    if hasattr(value, 'payment'):
        return [getattr(value, key) for key in
                ('number', 'payment', 'interest', 'principal', 'balance')]
    return value

plain = getattr(fm, NAME)
single = getattr(fm, NAME + '_f32')
calls = []
def checked(*args, **kwargs):
    calls.append(NAME)
    expected = single(*args, **kwargs)
    bound = inspect.signature(plain).bind(*args, **kwargs)
    bound.apply_defaults()
    for key in SPECS[NAME]['real']:
        if key in bound.arguments:
            bound.arguments[key] = convert(bound.arguments[key])
    actual = plain(*bound.args, **bound.kwargs) if SPECS[NAME]['real'] else expected
    assert flatten(actual) == flatten(expected), NAME
    return actual
setattr(fm, NAME, checked)
"""
    result = subprocess.run(
        [sys.executable, "-"],
        input="NAME = " + repr(name) + "\n" + setup + example[1] + "\nassert calls\n",
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr
