"""Write the COBOL call dispatch and the README function list from the C header.

Usage: gen.py [--check]. Sources: capi/include/ricemath_finite_math.h, docs/pages/functions.md and the
layout table of fortran/tools/gen.py (the order of the numbers in a row of tests/fixtures).
"""

import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_SPEC = importlib.util.spec_from_file_location("fortran_gen", ROOT / "fortran/tools/gen.py")
FG = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(FG)
FLOATS = ("double", "float")


def layout(name, args):
    """Return the tokens of a fixture row layout."""
    if name in FG.ARRAYS:
        return FG.ARRAYS[name][5].split()
    if name == "schedule":
        return ["rate", "nper", "principal", "number"]
    return [a for _, a in args if a not in ("out", "detail", "when")]


def case(name, args, single):
    """Return the COBOL lines that call one function for one precision."""
    suf = "_f32" if single else ""
    tag = "F" if single else "D"
    ctypes = {a: t.replace("const ", "").replace(" *", "") for t, a in args}
    isptr = {a: "*" in t for t, a in args}
    names = FG.inputs(name, args)
    lines, at, boxes, idx = [], 1, {}, {}
    tokens = layout(name, args)
    scalars = [t for t in tokens if "(" not in t and not t.endswith("*")]
    arrays = [t for t in tokens if "(" in t or t.endswith("*")]
    for tok in scalars:
        idx[tok] = at
        at += 1
    dims = {}
    for tok in scalars:
        if tok in ctypes and ctypes[tok] in FLOATS:
            continue
        wide = ctypes.get(tok) == "size_t" or tok not in ctypes
        lines.append(f"COMPUTE Z-{tok.upper().replace("_", "-")} = V-D({idx[tok]})")
        lines.append(f"MOVE Z-{tok.upper().replace("_", "-")} TO U-{tok.upper().replace("_", "-")}")
        dims[tok] = f"Z-{tok.upper().replace("_", "-")}"
        del wide
    lines.append(f"COMPUTE W-AT = {at}")
    start = {}
    for tok in arrays:
        base = tok.split("(")[0].rstrip("*")
        start[base] = f"W-AT-{base.upper().replace("_", "-")}"
        lines.append(f"MOVE W-AT TO W-AT-{base.upper().replace("_", "-")}")
        if tok.endswith("*"):
            lines.append("COMPUTE Z-COUNT = W-NV - W-AT + 1")
            lines.append("MOVE Z-COUNT TO U-COUNT")
            lines.append("ADD Z-COUNT TO W-AT")
        else:
            ds = tok[tok.index("(") + 1:-1].split(",")
            lines.append(f"COMPUTE W-AT = W-AT + {' * '.join(dims[d] for d in ds)}")
    lines.insert(len(lines) - 0, "IF W-AT - 1 > W-NV SET W-SHORT TO TRUE END-IF")
    lines.append("IF NOT W-SHORT")
    call = [f'CALL "rm_finite_{name}{suf}" USING']
    box = 0
    for ctype, arg in args:
        base = ctype.replace("const ", "").replace(" *", "")
        if arg == "detail":
            call.append("BY REFERENCE RM-DETAIL")
        elif arg == "when":
            call.append("BY VALUE W-WHEN")
        elif arg in start:
            call.append(f"BY REFERENCE V-{tag}(W-AT-{arg.upper().replace("_", "-")})")
        elif name == "schedule" and arg == "out":
            call.append("BY REFERENCE RM-PERIODS-F32" if single else "BY REFERENCE RM-PERIODS")
        elif name == "is_row_stochastic" and arg == "out":
            call.append("BY REFERENCE O-I")
        elif arg == "work":
            call.append(f"BY REFERENCE WORK-{tag}-TAB")
        elif isptr[arg]:
            call.append(f"BY REFERENCE OUT-{tag}-TAB")
        elif base in FLOATS:
            if single:
                box += 1
                lines.append(f"MOVE V-F({idx[arg]}) TO BOX-F({box})")
                call.append(f"BY VALUE BOX-D({box})")
            else:
                call.append(f"BY VALUE V-D({idx[arg]})")
        else:
            key = arg if arg in dims else arg
            prefix = "Z" if base == "size_t" else "U"
            call.append(f"BY VALUE {prefix}-{key.upper().replace("_", "-")}")
    # The boxes are set before the call: move their lines ahead of it.
    moves = [x for x in lines if x.startswith("MOVE V-F(")]
    lines = [x for x in lines if x not in moves]
    out = lines[:-1] + moves + [lines[-1]]
    out.append("   " + " ".join(call) + " RETURNING W-CODE")
    if name == "schedule":
        n = "RM-PERIOD-F32-" if single else "RM-PERIOD-"
        out.append("   MOVE V-D(4) TO W-NUMBER")
        out.append("   IF W-CODE = 0")
        for i, part in enumerate(("PAYMENT", "INTEREST", "PRINCIPAL", "BALANCE"), 1):
            out.append(f"      MOVE {n}{part}(W-NUMBER) TO Y({i})")
        out.append("   END-IF")
        out.append("   MOVE 4 TO W-NY")
    elif name == "is_row_stochastic":
        out += ["   MOVE O-I TO Y(1)", "   MOVE 1 TO W-NY"]
    else:
        out.append("   MOVE W-NWANT TO W-NY")
        out.append(f"   PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > W-NY")
        out.append(f"      MOVE OUT-{tag}(W-I) TO Y(W-I)")
        out.append("   END-PERFORM")
    out.append("END-IF")
    return out


def dispatch():
    """Return cobol/test/cases.cpy."""
    out = ["      *> Made by cobol/tools/gen.py. Do not edit.", "EVALUATE TRUE"]
    for name, args in FG.functions():
        for single in (False, True):
            test = "W-SINGLE" if single else "NOT W-SINGLE"
            out.append(f'WHEN F-NAME(1:{len(name) + 1}) = "{name}" AND {test}')
            out += ["   " + x for x in case(name, args, single)]
    out += ["WHEN OTHER", "   SET W-UNKNOWN TO TRUE", "END-EVALUATE."]
    return "\n".join(out) + "\n"


def names_used():
    """Return the integer names that the dispatch needs as variables."""
    found = set()
    for line in dispatch().splitlines():
        found |= set(re.findall(r"\b([UZ])-([A-Z0-9](?:[A-Z0-9-]*[A-Z0-9])?)\b", line))
    return sorted(found)


def declarations():
    """Return cobol/test/ints.cpy: one variable for each integer argument name."""
    out = ["      *> Made by cobol/tools/gen.py. Do not edit."]
    for kind, nm in names_used():
        pic = "PIC 9(9) COMP-5" if kind == "U" else "PIC 9(18) COMP-5"
        out.append(f"       01 {kind}-{nm} {pic}.")
    ats = sorted({m for m in re.findall(r"W-AT-[A-Z0-9-]*[A-Z0-9]", dispatch())})
    out += [f"       01 {a} PIC 9(9) COMP-5." for a in ats]
    return "\n".join(out) + "\n"


def readme_functions():
    """Return the function sections of the README."""
    docs = FG.sections()
    parts = []
    for name, args in FG.functions():
        text = FG.readme_section(name, args, docs[name])
        sig = ["BY VALUE " + a for _, a in args if _ in ("double", "uint32_t", "size_t", "int32_t")]
        c_args = []
        for ctype, arg in args:
            word = ctype.replace("const ", "")
            by = "BY REFERENCE" if "*" in word else "BY VALUE"
            c_args.append(f"{by} {arg}")
        del sig
        call = f'`CALL "rm_finite_{name}" USING {" ".join(c_args)} RETURNING code`'
        text = re.sub(r"^`call .*`$", lambda m: call, text, count=1, flags=re.MULTILINE)
        text = text.replace("`RM_END` (the default) or `RM_BEGIN`",
                            "`RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1)")
        text = re.sub(r"given in `res`", "written to `out`", text)
        text = text.replace("`res` is `.true.` when the matrix is valid, `.false.` when it is not.",
                            "`out` is 1 when the matrix is valid, 0 when it is not.")
        text = text.replace("`res` has one `rm_period`", "`out` has one period record")
        parts.append(text)
    return "\n".join(parts)


def outputs():
    """Return every made file as {path: text}."""
    base = ROOT / "cobol"
    out = {base / "test/cases.cpy": dispatch(), base / "test/ints.cpy": declarations()}
    readme = base / "README.md"
    if readme.exists():
        out[readme] = re.sub(
            r"(<!-- functions -->\n).*?(<!-- end functions -->)",
            lambda m: m.group(1) + "\n" + readme_functions() + "\n" + m.group(2),
            readme.read_text(), flags=re.DOTALL)
    return out


def main():
    """Write the files, or with --check fail when one differs."""
    check = "--check" in sys.argv
    bad = []
    for path, text in outputs().items():
        if check:
            if not path.exists() or path.read_text() != text:
                bad.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    if bad:
        sys.exit("gen.py: out of date: " + ", ".join(bad))


if __name__ == "__main__":
    main()
