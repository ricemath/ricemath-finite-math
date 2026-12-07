"""D7.4: recompute the calibration k of every historical fixture row. Read only.

Run as `python3 -I -B tools/sverif/recompute_k.py`. For each numeric row of the two fixture files the
script rebuilds the row from its recorded inputs with the oracle (mpmath at 80 digits and the numpy
float reference of the oracle), then checks M9:

* the recorded k is a power of two and at least the `k_min` of the function;
* the recorded k is at least the recomputed k (4 times the numpy error, rounded up to a power of two);
* the recorded k is at most 4 times the recomputed measured error, rounded up to a power of two,
  or a documented exception is counted: k above the recomputed k is a recorded tolerance exception.

Nothing is written. The exit status is 1 if a recorded k is below the recomputed k, or not a power of two.
"""
from __future__ import annotations

import collections
import csv
import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def load_oracle():
    path = ROOT / "tools/oracle/gen_fixtures.py"
    spec = importlib.util.spec_from_file_location("gen_fixtures", path)
    if spec is None or spec.loader is None:
        raise ImportError(f"cannot load the oracle from {path}")
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_fixtures"] = module
    spec.loader.exec_module(module)
    return module


def rows(path: Path):
    with path.open() as source:
        yield from csv.DictReader((s for s in source if not s.startswith("#")), delimiter="\t")


WHEN_CODE = {"end": 0, "begin": 1, "-": -1}


def check_row(oracle, kind, rec, total, bad, exceptions) -> None:
    """Rebuild one numeric fixture row and record its M9 result in total, bad or exceptions."""
    where = (kind, rec["function"], rec["case"])
    args = [oracle.M(v) for v in rec["args"].split(",")]
    stats = collections.defaultdict(int)
    with oracle.mpmath.workdps(oracle.DPS):
        fresh = oracle.row(rec["function"], WHEN_CODE[rec["when"]], args, kind, stats)
    if fresh is None or fresh[3].startswith("err:"):
        bad.append((*where, "row no longer rebuilds"))
        return
    k_old, k_new = int(rec["k"]), int(fresh[5])
    kmin = oracle.FUNCS[rec["function"]][4]
    total[kind + " numeric rows"] += 1
    if k_old & (k_old - 1) or k_old < kmin:
        bad.append((*where, f"k {k_old} not a power of two >= {kmin}"))
    elif k_old < k_new:
        bad.append((*where, f"k {k_old} below recomputed {k_new}"))
    elif k_old > k_new:
        exceptions[kind, rec["function"]].append((rec["case"], k_old, k_new))


def report(total, bad, exceptions) -> None:
    for key, value in sorted(total.items()):
        print(f"{key}: {value}")
    for (kind, fn), items in sorted(exceptions.items()):
        print(f"recorded exception {kind} {fn}: {len(items)} rows, first case {items[0][0]} "
              f"k {items[0][1]} > recomputed {items[0][2]}")
    for item in bad:
        print("VIOLATION", *item)
    print(f"violations: {len(bad)}; rows with k above recomputed: "
          f"{sum(len(v) for v in exceptions.values())}")


def main() -> int:
    oracle = load_oracle()
    total = collections.Counter()
    bad = []
    exceptions = collections.defaultdict(list)
    for kind, name in (("f64", "finite.tsv"), ("f32", "finite_f32.tsv")):
        for rec in rows(ROOT / "tests/fixtures" / name):
            if rec["o"].startswith("err:"):
                total[kind + " error rows"] += 1
            else:
                check_row(oracle, kind, rec, total, bad, exceptions)
    report(total, bad, exceptions)
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
