# Copyright (c) 2026 Kevin J. Rice
"""Given native fixture results, replay every row through public Python functions."""

import ast
import math
import os
import struct
from array import array
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_finite_math_pyo3 as fm

eq, ok = TestCase().assertEqual, TestCase().assertTrue
STUB = ast.parse(
    (Path(__file__).resolve().parents[1] / "ricemath_finite_math_pyo3.pyi").read_text()
)
PARAMETERS = {node.name: node.args.args for node in STUB.body if isinstance(node, ast.FunctionDef)}
MATRICES = [
    "add",
    "multiply",
    "power",
    "determinant",
    "solve",
    "inverse",
    "is_row_stochastic",
    "distribution_after",
    "stationary_distribution",
    "fundamental_matrix",
    "expected_steps",
    "absorption_probabilities",
]


def rows() -> list[list[str]]:
    """Read the required reference and validate its complete envelope."""
    filename = os.environ.get("RICEMATH_FINITE_MATH_RESULTS")
    ok(filename, "RICEMATH_FINITE_MATH_RESULTS must name the native reference")
    path = Path(filename)
    ok(path.is_file(), f"RICEMATH_FINITE_MATH_RESULTS file missing: {path}")
    lines = path.read_text().splitlines()
    marker, count = lines[-1].split()
    eq(marker, "END")
    records = [line.split("\t") for line in lines[:-1]]
    eq(len(records), int(count))
    for record in records:
        eq(len(record), 9)
        eq(record[0], "R")
        ok(record[1] in ("f64", "f32"))
    return records


def invoke(record: list[str]) -> list[float]:
    """Adapt the flat native call layout to the public function signature."""
    _, precision, name, _, when, bits, *_ = record
    args = [struct.unpack(">d", bytes.fromhex(value))[0] for value in bits.split(",")]
    function = getattr(fm, name + ("_f32" if precision == "f32" else ""))
    if name in MATRICES:
        n = int(args[0])
        two_prefix = {
            "add",
            "power",
            "is_row_stochastic",
            "distribution_after",
            "absorption_probabilities",
        }
        prefix = 3 if name == "multiply" else 2 if name in two_prefix else 1
        count = n * (int(args[1]) if name in ("add", "multiply") else n)
        data = args[prefix:]
        inputs = {
            "add": lambda: [n, int(args[1]), data[:count], data[count:]],
            "multiply": lambda: [n, int(args[1]), int(args[2]), data[:count], data[count:]],
            "power": lambda: [n, data, int(args[1])],
            "solve": lambda: [n, data[:count], data[count:]],
            "is_row_stochastic": lambda: [n, data, args[1]],
            "distribution_after": lambda: [n, data[:count], data[count:], int(args[1])],
            "absorption_probabilities": lambda: [n, int(args[1]), data[:count], data[count:]],
        }
        args = inputs.get(name, lambda: [n, data])()
    elif name in ("npv", "irr", "mirr"):
        args = {
            "npv": lambda: [args[0], args[1:]],
            "irr": lambda: [args],
            "mirr": lambda: [args[2:], *args[:2]],
        }[name]()
    elif name == "schedule":
        periods = function(args[0], int(args[1]), args[2])
        k = int(args[3])
        return [
            value
            for period in (periods if k == 0 else periods[k - 1 : k])
            for value in (period.payment, period.interest, period.principal, period.balance)
        ]
    else:
        parameters = PARAMETERS[function.__name__]
        args = [
            int(value)
            if isinstance(param.annotation, ast.Name) and param.annotation.id == "int"
            else value
            for param, value in zip(parameters, args, strict=False)
        ]
        if any(param.arg == "when" for param in parameters):
            args.append(fm.When.BEGIN if int(when) else fm.When.END)
    result = function(*args)
    return result if isinstance(result, list) else [float(result)]


def replay(precision: str) -> None:
    """Compare status, error name and all widened result bits, skipping no row."""
    differences, count = [], 0
    for record in rows():
        if record[1] != precision:
            continue
        count += 1
        status, name, bits = 0, "", "-"
        try:
            bits = ",".join(struct.pack(">d", value).hex() for value in invoke(record))
        except fm.FiniteMathError as error:
            status, name = error.status, error.name
        expected = (int(record[6]), "" if record[8] == "-" else record[8], record[7])
        actual = (status, name, bits)
        if actual != expected:
            differences.append(f"{precision} {record[2]} case {record[3]}: {actual} != {expected}")
    ok(count > 0, f"no {precision} rows")
    eq(differences[:10], [], f"{len(differences)} differences")


def test_fixture_replay_f64() -> None:
    """Given f64 R lines, when replayed, then status, names and bits agree."""
    replay("f64")


def test_fixture_replay_f32() -> None:
    """Given f32 R lines, when replayed, then status, names and bits agree."""
    replay("f32")


def test_reference_required(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    """Given no reference or a missing file, when loaded, then fail explicitly."""
    monkeypatch.delenv("RICEMATH_FINITE_MATH_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_FINITE_MATH_RESULTS"):
        rows()
    monkeypatch.setenv("RICEMATH_FINITE_MATH_RESULTS", str(tmp_path / "missing"))
    with pytest.raises(AssertionError, match="RICEMATH_FINITE_MATH_RESULTS"):
        rows()


@pytest.mark.parametrize("precision", ["f64", "f32"])
@pytest.mark.parametrize("name", ["simple_interest", "straight_line"])
def test_batch_replay(precision: str, name: str) -> None:
    """Given fixture lanes, when batched, then values and statuses match every row."""
    records = [record for record in rows() if record[1:3] == [precision, name]]
    ok(records, f"no {precision} {name} rows")
    arguments = [
        [struct.unpack(">d", bytes.fromhex(value))[0] for value in record[5].split(",")]
        for record in records
    ]
    code = "d" if precision == "f64" else "f"
    inputs = [
        array("I", (int(arg[i]) for arg in arguments))
        if name == "straight_line" and i == 2
        else array(code, (arg[i] for arg in arguments))
        for i in range(3)
    ]
    values, statuses = array(code, [0]) * len(records), array("i", [0]) * len(records)
    suffix = "_f32" if precision == "f32" else ""
    getattr(fm, name + "_batch" + suffix)(*inputs, values, statuses)
    differences = []
    for record, value, status in zip(records, values, statuses, strict=True):
        # Error rows have no result bits; the buffer API writes NaN for those lanes.
        if status:
            ok(math.isnan(value), f"{precision} {name} case {record[3]} error value")
        actual = (status, "-" if status else struct.pack(">d", value).hex())
        expected = (int(record[6]), record[7])
        if actual != expected:
            differences.append(f"{precision} {name} case {record[3]}: {actual} != {expected}")
    eq(differences[:10], [], f"{len(differences)} differences")
