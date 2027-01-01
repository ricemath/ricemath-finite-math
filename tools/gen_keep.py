"""Write python/pyo3/src/keep.rs from the C headers, or check that it is current.

Usage: python3 -I tools/gen_keep.py [--check]

Every rm_ function in the headers gets one pointer in a #[used] static, so the linker keeps the
exports of the C API crate in the pyo3 module file. Standard library only.
"""

import importlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
check_c_exports = importlib.import_module("check_c_exports")

HEADERS = [
    "capi/include/ricemath_finite_math.h",
    "capi/include/ricemath_finite_math_uncertain.h",
]
SOURCES = [
    ("", "capi/src/lib.rs"),
    ("measured::", "capi/src/measured.rs"),
    ("propagate::", "capi/src/propagate.rs"),
    ("dated::", "capi/src/dated.rs"),
    ("simplex::", "capi/src/simplex.rs"),
    ("whole_task::", "capi/src/whole_task.rs"),
    ("number_forms::", "capi/src/number_forms.rs"),
]
OUTPUT = ROOT / "python/pyo3/src/keep.rs"


def render() -> str:
    """Return the text of keep.rs."""
    names = sorted(check_c_exports.header_names([str(ROOT / h) for h in HEADERS]))
    texts = [(prefix, (ROOT / path).read_text(encoding="utf-8")) for prefix, path in SOURCES]
    header = "//! Keeps the exported C functions in the module file (made by `tools/gen_keep.py`)."
    paths = []
    for name in names:
        found = [
            prefix for prefix, text in texts if re.search(r"\b" + re.escape(name) + r"\b", text)
        ]
        if not found:
            message = f"gen_keep: no Rust definition found for {name}"
            raise SystemExit(message)
        paths.append(f"ricemath_finite_math_capi::{found[0]}{name}")
    lines = [
        header,
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer to each exported C function, so the linker keeps the exports.",
        "#[used]",
        "#[rustfmt::skip]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(paths)}] = [",
    ]
    lines += [f"    AtomicPtr::new({p} as *mut ())," for p in paths]
    lines += ["];", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write or check keep.rs; return the exit code."""
    text = render()
    if argv == ["--check"]:
        if not OUTPUT.is_file() or OUTPUT.read_text(encoding="utf-8") != text:
            message = "gen_keep: python/pyo3/src/keep.rs is not current; run tools/gen_keep.py"
            print(message, file=sys.stderr)
            return 1
        return 0
    if argv:
        print(__doc__, file=sys.stderr)
        return 2
    OUTPUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
