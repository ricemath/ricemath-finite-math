# Copyright (c) 2026 Kevin J. Rice
"""Given fresh independent O/S points, replay them through the binding and check tolerances."""

import csv
import importlib.util
import math
import struct
from pathlib import Path
from types import ModuleType

import pytest

ROOT = Path(__file__).resolve().parents[2]
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
SPEC = importlib.util.spec_from_file_location(
    "replay_helpers", Path(__file__).with_name("test_replay.py")
)
assert SPEC is not None
assert SPEC.loader is not None
HELPERS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(HELPERS)


def fresh(kind: str) -> list[dict[str, str]]:
    """Read the generated O/S evidence rows of one precision, excluding comment lines."""
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    with path.open() as source:
        lines = [line for line in source if not line.startswith("#")]
    rows = csv.DictReader(lines, delimiter="\t")
    return [r for r in rows if r["type"] == kind and r["case"].isdigit()]


def record(row: dict[str, str]) -> list[str]:
    """Build the flat replay record that the binding adapter accepts."""
    bits = ",".join(struct.pack(">d", float(v)).hex() for v in row["args"].split(","))
    when = "1" if row["when"] == "begin" else "0"
    return ["R", row["type"], row["function"], row["case"], when, bits]


@pytest.mark.parametrize("kind", ["f64", "f32"])
def test_fresh_points_meet_oracle_tolerance(kind: str) -> None:
    """Given fresh O/S points, when replayed, then each value is within k*eps*scale of O."""
    check_tolerance(HELPERS, kind)


@pytest.mark.parametrize("kind", ["f64", "f32"])
def test_fresh_points_are_bit_repeatable(kind: str) -> None:
    """Given the same fresh inputs, when replayed twice, then results are bit-equal."""
    check_repeatable(HELPERS, kind)


def check_repeatable(helpers: ModuleType, kind: str) -> None:
    """Replay each fresh row twice through `helpers` and require bit-equal results."""
    for row in fresh(kind):
        first = [struct.pack(">d", v) for v in helpers.invoke(record(row))]
        second = [struct.pack(">d", v) for v in helpers.invoke(record(row))]
        assert first == second, f"{kind} {row['function']} {row['case']}"


def check_tolerance(helpers: ModuleType, kind: str) -> None:
    """Replay every fresh row of one precision through `helpers` and check tolerance."""
    rows = fresh(kind)
    assert len({r["function"] for r in rows}) >= 40
    failures = []
    for row in rows:
        want = [float(v) for v in row["o"].split(",")]
        scales = [float(v) for v in row["scale"].split(",")]
        if len(scales) == 1:
            scales *= len(want)
        got = helpers.invoke(record(row))
        if len(got) != len(want):
            failures.append(f"{kind} {row['function']} {row['case']}: length")
            continue
        bound = int(row["k"]) * EPS[kind]
        failures += [
            f"{kind} {row['function']} {row['case']}: {g} vs {w}"
            for g, w, s in zip(got, want, scales, strict=True)
            if not (abs(g - w) <= bound * s or (math.isnan(g) and math.isnan(w)))
        ]
    assert not failures[:10], f"{len(failures)} out of tolerance"


TVM = ("fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt", "npv", "irr", "mirr")
PARITY = ROOT / "tests/sverif/generated/python_fresh_points.tsv"
RUST = ROOT / "target/sverif/fresh_rust_python.tsv"


def parity_rows(kind: str) -> list[dict[str, str]]:
    """Read the 20-point parity evidence of one precision."""
    with PARITY.open() as source:
        lines = [line for line in source if not line.startswith("#")]
    return [r for r in csv.DictReader(lines, delimiter="\t") if r["type"] == kind]


def rust_reference() -> dict[tuple[str, str, str], tuple[int, str]]:
    """Read the status and result bits that capi/tests/fresh_parity.rs wrote."""
    assert RUST.is_file(), f"run cargo test -p ricemath-finite-math-capi first: {RUST}"
    table = {}
    for line in RUST.read_text().splitlines():
        kind, name, case, status, bits = line.split("\t")
        table[kind, name, case] = (int(status), bits)
    return table


def run(helpers: ModuleType, row: dict[str, str]) -> tuple[int, list[float]]:
    """Call the binding; return (0, values) or (error kind, []); a bad call answers -1."""
    expected = (
        helpers.fm.FiniteMathError,
        ArithmeticError,
        LookupError,
        TypeError,
        ValueError,
    )
    try:
        return 0, helpers.invoke(record(row))
    except expected as error:
        return int(getattr(error, "status", -1)), []


def ulps(a: float, b: float, kind: str) -> int:
    """Distance in units in the last place of the precision `kind`."""
    if kind == "f64":
        x, y = (struct.unpack(">q", struct.pack(">d", v))[0] for v in (a, b))
        x, y = (v if v >= 0 else -(v & 0x7FFFFFFFFFFFFFFF) for v in (x, y))
    else:
        x, y = (struct.unpack(">i", struct.pack(">f", v))[0] for v in (a, b))
        x, y = (v if v >= 0 else -(v & 0x7FFFFFFF) for v in (x, y))
    return abs(x - y)


def check_parity(helpers: ModuleType, kind: str) -> None:
    """Require bit-equal results and the same error kind as the Rust reference."""
    rows, reference = parity_rows(kind), rust_reference()
    counts: dict[str, int] = {}
    for row in rows:
        counts[row["function"]] = counts.get(row["function"], 0) + 1
    assert len(counts) == 42, sorted(counts)
    assert set(counts.values()) == {20}, counts
    failures = []
    for row in rows:
        label = f"{kind} {row['function']} {row['case']}"
        status, want = reference[kind, row["function"], row["case"]]
        error, got = run(helpers, row)
        if status or error:
            if error != (status & 0xFF if status != 100 else -1):
                failures.append(f"{label}: error kind {error} vs Rust status {status}")
            continue
        bits = ",".join(
            f"{struct.unpack('>Q', struct.pack('>d', v))[0]:016x}" for v in got
        )
        if bits != want:
            failures.append(f"{label}: {bits} vs Rust {want}")
    assert not failures, f"{len(failures)} differ: {failures[:10]}"


def check_tvm(helpers: ModuleType, kind: str) -> None:
    """Require oracle tolerance and at most one ulp from Rust for the ten TVM functions."""
    reference = rust_reference()
    rows = [r for r in parity_rows(kind) if r["function"] in TVM]
    assert {r["function"] for r in rows} == set(TVM)
    failures = []
    for row in rows:
        label = f"{kind} {row['function']} {row['case']}"
        _, bits = reference[kind, row["function"], row["case"]]
        rust = struct.unpack(">d", bytes.fromhex(bits))[0]
        (got,) = helpers.invoke(record(row))
        want, scale = float(row["o"]), float(row["scale"])
        if abs(got - want) > int(row["k"]) * EPS[kind] * scale:
            failures.append(f"{label}: {got} vs oracle {want}")
        if ulps(got, rust, kind) > 1:
            failures.append(f"{label}: {got} vs Rust {rust}")
    assert not failures, f"{len(failures)} out of tolerance: {failures[:10]}"


@pytest.mark.parametrize("kind", ["f64", "f32"])
def test_twenty_fresh_points_are_bit_equal_to_rust(kind: str) -> None:
    """Given 20 fresh points per function, when replayed by ctypes, then bits match Rust."""
    check_parity(HELPERS, kind)


@pytest.mark.parametrize("kind", ["f64", "f32"])
def test_tvm_fresh_points_meet_tolerance_and_one_ulp(kind: str) -> None:
    """Given the ten TVM functions, when replayed by ctypes, then oracle and one-ulp checks hold."""
    check_tvm(HELPERS, kind)
