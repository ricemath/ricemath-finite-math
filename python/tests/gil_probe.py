# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON."""

import importlib
import json
import sys


def state() -> bool | None:
    """Return True when the GIL is on, or None for a Python that cannot tell."""
    check = getattr(sys, "_is_gil_enabled", None)
    return check() if check else None


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = state()
    importlib.import_module("pyrmathfinitemath")

    print(json.dumps({"before": before, "after": state()}))


if __name__ == "__main__":
    main()
