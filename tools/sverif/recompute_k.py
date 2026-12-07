"""D7.4: recompute the calibration k of every historical fixture row. Read only.

Run as `python3 -I -B tools/sverif/recompute_k.py`. For each numeric row of the two fixture
files the script rebuilds the row from its recorded inputs with the oracle (mpmath at 80 digits
and the numpy float reference of the oracle), then checks M9:

* the recorded k is a power of two and at least the `k_min` of the function;
* the recorded k is at least the recomputed k (4 times the numpy error, rounded up to a power
  of two);
* the recorded k is at most 4 times the recomputed measured error, rounded up to a power of two,
  or a documented exception is counted: k above the recomputed k is a recorded tolerance exception.

Nothing is written. The exit status is 1 if a recorded k is below the recomputed k, or not a
power of two.
"""

from __future__ import annotations

import collections
import csv
import dataclasses
import importlib.util
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
WHEN_CODE = {"end": 0, "begin": 1, "-": -1}


class OracleLoadError(ImportError):
    """The oracle generator module could not be loaded from its path."""

    def __init__(self, path: Path) -> None:
        """Name the oracle path that has no loadable module spec."""
        super().__init__(f"cannot load the oracle from {path}")


@dataclasses.dataclass
class Tally:
    """Row counts, M9 violations and rows whose recorded k is above the recomputed k."""

    total: collections.Counter[str] = dataclasses.field(default_factory=collections.Counter)
    bad: list[tuple[str, ...]] = dataclasses.field(default_factory=list)
    exceptions: dict[tuple[str, str], list[tuple[str, int, int]]] = dataclasses.field(
        default_factory=lambda: collections.defaultdict(list),
    )


def load_oracle() -> ModuleType:
    """Load tools/oracle/gen_fixtures.py as the module `gen_fixtures`."""
    path = ROOT / "tools/oracle/gen_fixtures.py"
    spec = importlib.util.spec_from_file_location("gen_fixtures", path)
    if spec is None or spec.loader is None:
        raise OracleLoadError(path)
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_fixtures"] = module
    spec.loader.exec_module(module)
    return module


def rows(path: Path) -> Iterator[dict[str, str]]:
    """Yield the records of a tab-separated fixture file, skipping comment lines."""
    with path.open() as source:
        yield from csv.DictReader((s for s in source if not s.startswith("#")), delimiter="\t")


def check_row(oracle: ModuleType, kind: str, rec: dict[str, str], tally: Tally) -> None:
    """Rebuild one numeric fixture row and record its M9 result in the tally."""
    where = (kind, rec["function"], rec["case"])
    args = [oracle.M(v) for v in rec["args"].split(",")]
    stats = collections.defaultdict(int)
    with oracle.mpmath.workdps(oracle.DPS):
        fresh = oracle.row(rec["function"], WHEN_CODE[rec["when"]], args, kind, stats)
    if fresh is None or fresh[3].startswith("err:"):
        tally.bad.append((*where, "row no longer rebuilds"))
        return
    k_old, k_new = int(rec["k"]), int(fresh[5])
    kmin = oracle.FUNCS[rec["function"]][4]
    tally.total[kind + " numeric rows"] += 1
    if k_old & (k_old - 1) or k_old < kmin:
        tally.bad.append((*where, f"k {k_old} not a power of two >= {kmin}"))
    elif k_old < k_new:
        tally.bad.append((*where, f"k {k_old} below recomputed {k_new}"))
    elif k_old > k_new:
        tally.exceptions[kind, rec["function"]].append((rec["case"], k_old, k_new))


def report(tally: Tally) -> None:
    """Print the row counts, each recorded exception and each violation."""
    for key, value in sorted(tally.total.items()):
        print(f"{key}: {value}")
    for (kind, fn), items in sorted(tally.exceptions.items()):
        case, k_old, k_new = items[0]
        print(
            f"recorded exception {kind} {fn}: {len(items)} rows, first case {case} "
            f"k {k_old} > recomputed {k_new}",
        )
    for item in tally.bad:
        print("VIOLATION", *item)
    above = sum(len(v) for v in tally.exceptions.values())
    print(f"violations: {len(tally.bad)}; rows with k above recomputed: {above}")


def main() -> int:
    """Check every fixture row and return 1 when any M9 violation is found."""
    oracle = load_oracle()
    tally = Tally()
    for kind, name in (("f64", "finite.tsv"), ("f32", "finite_f32.tsv")):
        for rec in rows(ROOT / "tests/fixtures" / name):
            if rec["o"].startswith("err:"):
                tally.total[kind + " error rows"] += 1
            else:
                check_row(oracle, kind, rec, tally)
    report(tally)
    return 1 if tally.bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
