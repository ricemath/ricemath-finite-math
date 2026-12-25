# Copyright (c) 2026 Kevin J. Rice
"""Measure binding call overhead; run with both packages on PYTHONPATH."""

import argparse
import platform
import sys
import timeit
from array import array
from collections.abc import Callable
from statistics import median

import pyrmathfinitemath as ctypes_fm
from pyrmathfinitemath import _native_pyo3 as fm


def nanoseconds(call: Callable[[], object], number: int, lanes: int = 1) -> float:
    """Return the median of five repeats, normalized per call or lane."""
    return median(timeit.repeat(call, number=number, repeat=5)) * 1e9 / number / lanes


def main() -> None:
    """Print scalar comparisons and the loop versus batch cost per lane."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--quick", action="store_true", help="use fewer timing calls")
    options = parser.parse_args()
    number = 100 if options.quick else 20000
    flows = [-40000, 5000, 8000, 12000, 30000]
    a = [float(i + 1) for i in range(16)]
    b = [float(16 - i) for i in range(16)]
    cases = (
        ("fv", lambda m: m.fv(0.05 / 12, 120, -100, -100)),
        ("npv", lambda m: m.npv(0.08, flows)),
        ("multiply (4 x 4)", lambda m: m.multiply(4, 4, 4, a, b)),
    )
    print("| function | ctypes ns/call | pyo3 ns/call | ratio |")
    print("| --- | ---: | ---: | ---: |")
    for name, call in cases:
        old = nanoseconds(lambda c=call: c(ctypes_fm), number)
        new = nanoseconds(lambda c=call: c(fm), number)
        print(f"| {name} | {old:.3f} | {new:.3f} | {old / new:.3f} |")
    lanes = 10000
    principal, rate, time = (array("d", [value]) * lanes for value in (1000, 0.05, 2))
    values, statuses = array("d", [0]) * lanes, array("i", [0]) * lanes

    def loop() -> None:
        for p, r, t in zip(principal, rate, time, strict=True):
            fm.simple_interest(p, r, t)

    def batch() -> None:
        fm.simple_interest_batch(principal, rate, time, values, statuses)

    repeats = 1 if options.quick else 100
    old = nanoseconds(loop, repeats, lanes)
    new = nanoseconds(batch, repeats, lanes)
    print(
        f"| simple_interest_batch (per lane) | {old:.3f} | {new:.3f} | {old / new:.3f} |"
    )
    print(
        f"Machine: {platform.machine()}, Python {sys.version.split()[0]}, {fm.batch_kernel()}"
    )


if __name__ == "__main__":
    main()
