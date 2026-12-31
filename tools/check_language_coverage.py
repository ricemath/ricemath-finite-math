"""Fail when a function of the C header is not in the Fortran, Excel XLL or COBOL folder.

Usage: check_language_coverage.py [--root DIR]. Each exception has a reason; the user page of the
language names the same reasons. Standard library only.
"""

import re
import sys
from pathlib import Path

WHOLE_TASK = ("loan_summary", "loan_compare", "extra_payment_effect", "savings_goal")
WHOLE_REASON = (
    "It gives a record of several results; "
    "the single functions that it joins are in this language."
)
ROOT = (
    Path(sys.argv[sys.argv.index("--root") + 1])
    if "--root" in sys.argv
    else Path(__file__).resolve().parents[1]
)
HEADER = ROOT / "capi/include/ricemath_finite_math.h"
UNCERTAIN_ENDINGS = ("_f32", "_propagate", "_propagate_f32", "_u")

# name: reason. Fortran offers the dated and linear programming functions by hand or generator.
FORTRAN_EXCEPTIONS = {
    "error_kind": "an error helper, not a computing function",
    **dict.fromkeys(WHOLE_TASK, WHOLE_REASON),
}
# The XLL cannot offer a function that takes a callback,.
XLL_EXCEPTIONS = {
    "error_kind": "an error helper, not a computing function",
    **dict.fromkeys(
        ("npv_dated", "irr_dated", "xnpv", "xnpv_with", "xirr", "xirr_all"),
        "Excel has XNPV and XIRR itself (named on docs/excel-xll.md)",
    ),
    "lp_solve_steps": "takes a callback; a worksheet function cannot give one",
    **dict.fromkeys(WHOLE_TASK, WHOLE_REASON),
}


# COBOL calls the C function by name. The bond, day count and dated functions return
# several values and take dates; the generator of the call table does not cover that shape
# (named on cobol/README.md).
COBOL_EXCEPTIONS = {
    "error_kind": "an error helper, not a computing function",
    **dict.fromkeys(
        (
            "bond_price",
            "bond_yield",
            "bond_duration",
            "zero_coupon_price",
            "zero_coupon_yield",
            "day_count_factor",
            "days_between",
            "is_leap_year",
            "npv_dated",
            "irr_dated",
            "xnpv",
            "xnpv_with",
            "xirr",
            "xirr_all",
        ),
        "several results and dates; the call table has no such shape (named on cobol/README.md)",
    ),
    **dict.fromkeys(WHOLE_TASK, WHOLE_REASON),
}


def header_names() -> list[str]:
    """Return the base C function names of the header."""
    names = re.findall(r"int32_t rm_finite_(\w+)\(", HEADER.read_text())
    # The forms of these languages come with their own tasks.
    forms = {n for n in names if n.endswith(("_ratio", "_i64")) and n.rsplit("_", 1)[0] in names}
    return [n for n in names if not n.endswith(UNCERTAIN_ENDINGS) and n not in forms]


def missing(language: str) -> list[str]:
    """Return the names that the folder of a language does not have."""
    if language == "fortran":
        text = (ROOT / "fortran/src/ricemath_finite_math.f90").read_text()
        have = set(re.findall(r"^\s*public :: ([\w, ]+)$", text, re.MULTILINE))
        have = {n.strip() for group in have for n in group.split(",")}
        skip = FORTRAN_EXCEPTIONS
    elif language == "cobol":
        readme = (ROOT / "cobol/README.md").read_text()
        have = set(re.findall(r"^### (\w+)", readme, re.MULTILINE))
        for test in (ROOT / "cobol/test").glob("*.cob"):
            have |= set(re.findall(r'CALL "rm_finite_(\w+)"', test.read_text()))
        skip = COBOL_EXCEPTIONS
    else:
        text = (ROOT / "excel-xll/src/udf_list.h").read_text()
        have = set(re.findall(r"^UDF\((\w+),", text, re.MULTILINE))
        skip = XLL_EXCEPTIONS
    return [n for n in header_names() if n not in have and n not in skip]


def main() -> None:
    """Print each missing function and exit 1 when one is missing."""
    bad = {lang: missing(lang) for lang in ("fortran", "xll", "cobol")}
    for lang, names in bad.items():
        for name in names:
            print(f"{lang}: the C function is not in the folder: {name}")
    sys.exit(1 if any(bad.values()) else 0)


if __name__ == "__main__":
    main()
