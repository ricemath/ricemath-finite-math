# Copyright (c) 2026 Kevin J. Rice
"""Given fresh independent O/S points, replay them through the pyo3 binding."""

import importlib.util
from pathlib import Path
from types import ModuleType

import pytest

HERE = Path(__file__).parent


def load(name: str, path: Path) -> ModuleType:
    """Load a sibling test module by file path."""
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


HELPERS = load("pyo3_replay_helpers", HERE / "test_replay.py")
SHARED = load("ctypes_fresh_parity", HERE.parents[1] / "tests/test_fresh_parity.py")


@pytest.mark.parametrize("kind", ["f64", "f32"])
def test_fresh_points_meet_oracle_tolerance(kind: str) -> None:
    """Given fresh O/S points, when replayed by pyo3, then each is within tolerance."""
    SHARED.check_tolerance(HELPERS, kind)


@pytest.mark.parametrize("kind", ["f64", "f32"])
def test_fresh_points_are_bit_repeatable(kind: str) -> None:
    """Given the same fresh inputs, when replayed twice by pyo3, then bits match."""
    SHARED.check_repeatable(HELPERS, kind)


@pytest.mark.parametrize("kind", ["f64", "f32"])
def test_twenty_fresh_points_are_bit_equal_to_rust(kind: str) -> None:
    """Given 20 fresh points per function, when replayed by pyo3, then bits match Rust."""
    SHARED.check_parity(HELPERS, kind)


@pytest.mark.parametrize("kind", ["f64", "f32"])
def test_tvm_fresh_points_meet_tolerance_and_one_ulp(kind: str) -> None:
    """Given the ten TVM functions, when replayed by pyo3, then oracle and one-ulp checks hold."""
    SHARED.check_tvm(HELPERS, kind)
