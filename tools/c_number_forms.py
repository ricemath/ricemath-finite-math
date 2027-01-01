"""Identify C number forms only when the corresponding plain function exists."""

import re
from pathlib import Path

REASON = "the forms of this language come with its own task"


def names(root: Path) -> set[str]:
    """Return full names of ratio and integer forms in the public C headers."""
    found = set()
    for header in (root / "capi/include").glob("*.h"):
        found.update(re.findall(r"\b(rm_finite_\w+)\(", header.read_text(encoding="utf-8")))
    return {
        name
        for name in found
        if name.endswith(("_ratio", "_i64")) and name.rsplit("_", 1)[0] in found
    }
