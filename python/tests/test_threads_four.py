# Copyright (c) 2026 Kevin J. Rice
"""Given the replay rows, four threads must give the same bits as one thread."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from unittest import TestCase

from test_replay import rows
from test_threads import outcome

eq, ok = TestCase().assertEqual, TestCase().assertTrue
THREADS = 4


def test_four_threads_match_one_thread() -> None:
    """Given the replay rows, when four threads run them, then each equals the one-thread result."""
    records = rows()
    single = [outcome(record) for record in records]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        runs = [
            pool.submit(lambda: [outcome(record) for record in records]) for _ in range(THREADS)
        ]
        results = [run.result() for run in runs]
    for result in results:
        eq(result, single)


def test_import_keeps_the_gil_state() -> None:
    """Given sys._is_gil_enabled() is False, when the package is imported, then it stays False."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "if check is None or check():\n"
                "    raise SystemExit(0)\n"
                "import pyrmathfinitemath\n"
                "raise SystemExit(0 if not sys._is_gil_enabled() else 1)\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    eq(result.returncode, 0, result.stderr)
