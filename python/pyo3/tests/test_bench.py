# Copyright (c) 2026 Kevin J. Rice
"""Check that the quick benchmark produces a complete, positive Markdown table."""

import subprocess
import sys
from pathlib import Path
from time import perf_counter

ROOT = Path(__file__).resolve().parents[3]


def test_quick_benchmark() -> None:
    """Given quick mode, when run, then four positive rows finish within ten seconds."""
    start = perf_counter()
    result = subprocess.run(
        [sys.executable, "python/pyo3/bench/overhead.py", "--quick"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert perf_counter() - start < 10
    lines = result.stdout.splitlines()
    assert "| function | ctypes ns/call | pyo3 ns/call | ratio |" in lines
    rows = [line for line in lines if line.startswith("| ")][2:]
    assert len(rows) == 4
    assert [row.split("|")[1].strip() for row in rows] == [
        "fv",
        "npv",
        "multiply (4 x 4)",
        "simple_interest_batch (per lane)",
    ]
    for row in rows:
        assert all(float(value.strip()) > 0 for value in row.split("|")[2:5])
    assert any(line.startswith("Machine: ") for line in lines)
