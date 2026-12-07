# Copyright (c) 2026 Kevin J. Rice
"""Given fresh independent O/S points, replay them through the binding and check tolerances."""

import csv
import importlib.util
import math
import struct
from pathlib import Path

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


def check_repeatable(helpers, kind: str) -> None:
    """Replay each fresh row twice through `helpers` and require bit-equal results."""
    for row in fresh(kind):
        first = [struct.pack(">d", v) for v in helpers.invoke(record(row))]
        second = [struct.pack(">d", v) for v in helpers.invoke(record(row))]
        assert first == second, f"{kind} {row['function']} {row['case']}"


def check_tolerance(helpers, kind: str) -> None:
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
