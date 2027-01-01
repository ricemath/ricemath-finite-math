# Copyright (c) 2026 Kevin J. Rice
"""Given a fresh process, the import of the package must not switch the GIL on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pyrmathfinitemath

PROBE = Path(__file__).with_name("gil_probe.py")


def compare(pair: dict[str, bool | None], *, free_threaded: bool) -> bool:
    """Return True when the pair of states is right for this kind of Python."""
    if free_threaded:
        return pair["before"] is pair["after"] is False
    return pair["before"] == pair["after"]


def probe() -> dict[str, bool | None]:
    """Run the probe in a fresh process that finds the package as this test does."""
    folder = str(Path(pyrmathfinitemath.__file__).resolve().parent.parent)
    env = os.environ | {"PYTHONPATH": folder} | {"PYTHONDONTWRITEBYTECODE": "1"}
    done = subprocess.run(
        [sys.executable, "-"],
        input=PROBE.read_text(),
        capture_output=True,
        text=True,
        env=env,
        check=False,
        timeout=10,
    )
    assert done.returncode == 0, f"probe failed ({done.returncode}): {done.stderr}"
    return json.loads(done.stdout)


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is right."""
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    pair = probe()
    assert compare(pair, free_threaded=free), pair


def test_compare_rejects_a_wrong_pair() -> None:
    """Given a pair that changes, or a free-threaded pair that is True, compare says no."""
    assert not compare({"before": False, "after": True}, free_threaded=False)
    assert not compare({"before": True, "after": False}, free_threaded=False)
    assert not compare({"before": False, "after": True}, free_threaded=True)
    assert not compare({"before": True, "after": True}, free_threaded=True)
    assert compare({"before": True, "after": True}, free_threaded=False)
    assert compare({"before": False, "after": False}, free_threaded=True)
