"""Write the COBOL call dispatch and the README function list from the C header.

Usage: gen.py [--check]. Sources: capi/include/ricemath_finite_math.h, docs/pages/functions.md
and the layout table of fortran/tools/gen.py (the order of the numbers in a row of tests/fixtures).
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


def layout(name: str, args: list[tuple[str, str]]) -> list[str]:
    """Return the tokens of a fixture row layout."""
    if name in FG.ARRAYS:
        return FG.ARRAYS[name][5].split()
    if name == "schedule":
        return ["rate", "nper", "principal", "number"]
    return [a for _, a in args if a not in ("out", "detail", "when")]


def cobol_name(text: str) -> str:
    """Return a name in upper case with hyphens in place of underscores."""
    return text.upper().replace("_", "-")


def scalar_lines(
    scalars: list[str], idx: dict[str, int], ctypes: dict[str, str]
) -> tuple[list[str], dict[str, str]]:
    """Return the lines that read the integer arguments and the COBOL name of each."""
    lines, dims = [], {}
    for tok in scalars:
        if tok in ctypes and ctypes[tok] in FLOATS:
            continue
        z = f"Z-{cobol_name(tok)}"
        lines.extend((f"COMPUTE {z} = V-D({idx[tok]})", f"MOVE {z} TO U-{cobol_name(tok)}"))
        dims[tok] = z
    return lines, dims


def array_lines(
    arrays: list[str], at: int, dims: dict[str, str]
) -> tuple[list[str], dict[str, str]]:
    """Return the lines that place each array in the number row and the start name of each."""
    lines = [f"COMPUTE W-AT = {at}"]
    start = {}
    for tok in arrays:
        base = tok.split("(")[0].rstrip("*")
        start[base] = f"W-AT-{cobol_name(base)}"
        lines.append(f"MOVE W-AT TO W-AT-{cobol_name(base)}")
        if tok.endswith("*"):
            lines.extend(
                (
                    "COMPUTE Z-COUNT = W-NV - W-AT + 1",
                    "MOVE Z-COUNT TO U-COUNT",
                    "ADD Z-COUNT TO W-AT",
                )
            )
        else:
            ds = tok[tok.index("(") + 1 : -1].split(",")
            lines.append(f"COMPUTE W-AT = W-AT + {' * '.join(dims[d] for d in ds)}")
    return lines, start


def float_word(arg: str, idx: dict[str, int], boxes: list[str], *, single: bool) -> str:
    """Return the CALL word of a float argument; add a box line for single precision."""
    if not single:
        return f"BY VALUE V-D({idx[arg]})"
    boxes.append(f"MOVE V-F({idx[arg]}) TO BOX-F({len(boxes) + 1})")
    return f"BY VALUE BOX-D({len(boxes)})"


def special_word(name: str, arg: str, tag: str, *, single: bool) -> str | None:
    """Return the CALL word of an argument with a fixed meaning, or None."""
    if arg == "detail":
        return "BY REFERENCE RM-DETAIL"
    if arg == "when":
        return "BY VALUE W-WHEN"
    if name == "schedule" and arg == "out":
        return "BY REFERENCE RM-PERIODS-F32" if single else "BY REFERENCE RM-PERIODS"
    if name == "is_row_stochastic" and arg == "out":
        return "BY REFERENCE O-I"
    if arg == "work":
        return f"BY REFERENCE WORK-{tag}-TAB"
    return None


def call_parts(
    name: str,
    args: list[tuple[str, str]],
    start: dict[str, str],
    idx: dict[str, int],
    *,
    single: bool,
) -> tuple[list[str], list[str]]:
    """Return the CALL words and the lines that set the single precision boxes."""
    tag = "F" if single else "D"
    call = [f'CALL "rm_finite_{name}{"_f32" if single else ""}" USING']
    boxes: list[str] = []
    for ctype, arg in args:
        base = ctype.replace("const ", "").replace(" *", "")
        word = special_word(name, arg, tag, single=single)
        if word is not None and (arg in ("detail", "when") or arg not in start):
            call.append(word)
        elif arg in start:
            call.append(f"BY REFERENCE V-{tag}(W-AT-{cobol_name(arg)})")
        elif "*" in ctype:
            call.append(f"BY REFERENCE OUT-{tag}-TAB")
        elif base in FLOATS:
            call.append(float_word(arg, idx, boxes, single=single))
        else:
            prefix = "Z" if base == "size_t" else "U"
            call.append(f"BY VALUE {prefix}-{cobol_name(arg)}")
    return call, boxes


def result_lines(name: str, *, single: bool) -> list[str]:
    """Return the lines that copy the result of the call to Y."""
    tag = "F" if single else "D"
    if name == "schedule":
        n = "RM-PERIOD-F32-" if single else "RM-PERIOD-"
        out = ["   MOVE V-D(4) TO W-NUMBER", "   IF W-CODE = 0"]
        for i, part in enumerate(("PAYMENT", "INTEREST", "PRINCIPAL", "BALANCE"), 1):
            out.append(f"      MOVE {n}{part}(W-NUMBER) TO Y({i})")
        return [*out, "   END-IF", "   MOVE 4 TO W-NY"]
    if name == "is_row_stochastic":
        return ["   MOVE O-I TO Y(1)", "   MOVE 1 TO W-NY"]
    return [
        "   MOVE W-NWANT TO W-NY",
        "   PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > W-NY",
        f"      MOVE OUT-{tag}(W-I) TO Y(W-I)",
        "   END-PERFORM",
    ]


def case(name: str, args: list[tuple[str, str]], *, single: bool) -> list[str]:
    """Return the COBOL lines that call one function for one precision."""
    ctypes = {a: t.replace("const ", "").replace(" *", "") for t, a in args}
    tokens = layout(name, args)
    scalars = [t for t in tokens if "(" not in t and not t.endswith("*")]
    arrays = [t for t in tokens if "(" in t or t.endswith("*")]
    idx = {tok: at for at, tok in enumerate(scalars, 1)}
    lines, dims = scalar_lines(scalars, idx, ctypes)
    more, start = array_lines(arrays, len(scalars) + 1, dims)
    lines += more
    lines.extend(("IF W-AT - 1 > W-NV SET W-SHORT TO TRUE END-IF", "IF NOT W-SHORT"))
    call, boxes = call_parts(name, args, start, idx, single=single)
    # The boxes are set before the call: move their lines ahead of it.
    out = lines[:-1] + boxes + [lines[-1]]
    out.append("   " + " ".join(call) + " RETURNING W-CODE")
    out += result_lines(name, single=single)
    out.append("END-IF")
    return out


def dispatch() -> str:
    """Return cobol/test/cases.cpy."""
    out = ["      *> Made by cobol/tools/gen.py. Do not edit.", "EVALUATE TRUE"]
    for name, args in FG.functions():
        for single in (False, True):
            test = "W-SINGLE" if single else "NOT W-SINGLE"
            out.append(f'WHEN F-NAME(1:{len(name) + 1}) = "{name}" AND {test}')
            out += ["   " + x for x in case(name, args, single=single)]
    out += ["WHEN OTHER", "   SET W-UNKNOWN TO TRUE", "END-EVALUATE."]
    return "\n".join(out) + "\n"


def names_used() -> list[tuple[str, str]]:
    """Return the integer names that the dispatch needs as variables."""
    found = set()
    for line in dispatch().splitlines():
        found |= set(re.findall(r"\b([UZ])-([A-Z0-9](?:[A-Z0-9-]*[A-Z0-9])?)\b", line))
    return sorted(found)


def declarations() -> str:
    """Return cobol/test/ints.cpy: one variable for each integer argument name."""
    out = ["      *> Made by cobol/tools/gen.py. Do not edit."]
    for kind, nm in names_used():
        pic = "PIC 9(9) COMP-5" if kind == "U" else "PIC 9(18) COMP-5"
        out.append(f"       01 {kind}-{nm} {pic}.")
    ats = sorted(set(re.findall(r"W-AT-[A-Z0-9-]*[A-Z0-9]", dispatch())))
    out += [f"       01 {a} PIC 9(9) COMP-5." for a in ats]
    return "\n".join(out) + "\n"


def readme_functions() -> str:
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
        text = re.sub(r"^`call .*`$", lambda _m, call=call: call, text, count=1, flags=re.MULTILINE)
        text = text.replace("`RM_END` (the default) or `RM_BEGIN`",
                            "`RM-FINITE-WHEN-END` (0) or `RM-FINITE-WHEN-BEGIN` (1)")
        text = re.sub(r"given in `res`", "written to `out`", text)
        text = text.replace("`res` is `.true.` when the matrix is valid, `.false.` when it is not.",
                            "`out` is 1 when the matrix is valid, 0 when it is not.")
        text = text.replace("`res` has one `rm_period`", "`out` has one period record")
        parts.append(text)
    return "\n".join(parts)


MAX_REALS = 8
U_INTS = {"periods_per_year": "PERIODS-PER-YEAR", "per": "PER", "life": "LIFE", "period": "PERIOD",
          "nper": "NPER", "k": "K"}


def measured_functions() -> list[tuple[str, list[str], list[str], bool]]:
    """Return (name, real inputs, integer inputs, has when) of each function with a _propagate."""
    have = FG.measured_names()
    out = []
    for name, args in FG.functions():
        if name not in have:
            continue
        reals = [a for t, a in args if t in FLOATS]
        ints = [a for t, a in args if t in ("uint32_t", "size_t")]
        out.append((name, reals, ints, any(a == "when" for _, a in args)))
    return out


def uncertain_data() -> str:
    """Return cobol/copy/rmfinite-u-data.cpy: the working storage of the -U entries."""
    out = [
        "      *> Made by cobol/tools/gen.py. Do not edit. COPY it in WORKING-STORAGE SECTION,",
        "      *> after rmfinite.cpy. The entries are in rmfinite-u-proc.cpy.",
        "       78 RM-FINITE-INVALID-STD-DEV   VALUE 16.",
        "       78 RM-FINITE-NOTE-NEAR-LIMIT   VALUE 1.",
        "       78 RM-FINITE-NOTE-UNAVAILABLE  VALUE 2.",
        (
            "      *> Inputs: one value and one standard deviation for each real input, "
            "in plain order."
        ),
        "       01 RMU-VALUES.",
        f"          05 RMU-VALUE COMP-2 OCCURS {MAX_REALS}.",
        "       01 RMU-STD-DEVS.",
        f"          05 RMU-STD-DEV COMP-2 OCCURS {MAX_REALS}.",
        "      *> Correlations, row by row. They are used only when RMU-USE-CORR is 1.",
        "       01 RMU-CORRS.",
        f"          05 RMU-CORR COMP-2 OCCURS {MAX_REALS * MAX_REALS}.",
        "       01 RMU-USE-CORR PIC 9 VALUE 0.",
        "       01 RMU-NULL USAGE POINTER VALUE NULL.",
    ]
    out += [f"       01 RMU-INT-{c} PIC 9(9) COMP-5 VALUE 1." for c in U_INTS.values()]
    out += [
        "       01 RMU-WHEN PIC S9(9) COMP-5 VALUE RM-FINITE-WHEN-END.",
        "      *> Outputs of an entry.",
        "       01 RMU-OUT-VALUE COMP-2.",
        "       01 RMU-OUT-STD-DEV COMP-2.",
        "       01 RMU-OUT-NOTE PIC S9(9) COMP-5.",
        "       01 RMU-GRADS.",
        f"          05 RMU-GRAD COMP-2 OCCURS {MAX_REALS}.",
        "       01 RMU-CODE PIC S9(9) COMP-5.",
        "      *> The note of the last call: kind (0 none, 1 near limit, 2 unavailable), the",
        "      *> position of the input (1 is the first; 0 is none) and the note text.",
        "       01 RMU-NOTE-KIND PIC 9(9) COMP-5.",
        "       01 RMU-NOTE-POSITION PIC 9(9) COMP-5.",
        "       01 RMU-NOTE-WORK PIC S9(9) COMP-5.",
        "       01 RMU-NOTE-PTR USAGE POINTER.",
        "       01 RMU-NOTE-BASED PIC X(160) BASED.",
        "       01 RMU-NOTE-TEXT PIC X(160).",
    ]
    return "\n".join(out) + "\n"


def uncertain_entry(name: str, reals: list[str], ints: list[str], *, has_when: bool) -> list[str]:
    """Return the lines of the paragraph RM-<NAME>-U."""
    para = f"RM-{cobol_name(name)}-U"
    tail = [f"BY VALUE RMU-INT-{U_INTS[a]}" for a in ints]
    tail += ["BY VALUE RMU-WHEN"] if has_when else []
    tail += ["BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL"]
    note = f"      *> {name}: {len(reals)} measured inputs ({', '.join(reals)})."
    out = [note, f"       {para}."]
    for corr in ("RMU-USE-CORR = 1", "RMU-USE-CORR NOT = 1"):
        word = "BY REFERENCE RMU-CORRS" if corr.endswith("= 1") and "NOT" not in corr \
            else "BY VALUE RMU-NULL"
        out.extend((f"           {'IF' if 'NOT' not in corr else 'ELSE'}"
                    + (f" {corr}" if "NOT" not in corr else ""),
                    f'               CALL "rm_finite_{name}_propagate" USING'))
        out.extend(("                   BY REFERENCE RMU-VALUES RMU-STD-DEVS",
                    f"                   {word}"))
        out += [f"                   {w}" for w in tail]
        out.append("                   RETURNING RMU-CODE")
    out += ["           END-IF", "           PERFORM RM-DECODE-U."]
    return out


def uncertain_proc() -> str:
    """Return cobol/copy/rmfinite-u-proc.cpy: one paragraph for each function."""
    out = [
        "      *> Made by cobol/tools/gen.py. Do not edit. COPY it in PROCEDURE DIVISION, after",
        "      *> the last statement of your program. PERFORM RM-<NAME>-U to run an entry.",
        "      *> Each entry calls rm_finite_<name>_propagate with the arrays by reference.",
        "       RM-DECODE-U.",
        "           MOVE 0 TO RMU-NOTE-KIND RMU-NOTE-POSITION",
        "           MOVE SPACES TO RMU-NOTE-TEXT",
        "           IF RMU-CODE = RM-FINITE-OK AND RMU-OUT-NOTE NOT = 0",
        "               COMPUTE RMU-NOTE-KIND = FUNCTION MOD(RMU-OUT-NOTE, 256)",
        "               IF RMU-OUT-NOTE >= 256",
        "                   COMPUTE RMU-NOTE-POSITION = RMU-OUT-NOTE / 256",
        "               END-IF",
        "               PERFORM RM-NOTE-TEXT-U",
        "           END-IF",
        '           INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE',
        '           INSPECT RM-DETAIL-REASON REPLACING ALL X"00" BY SPACE.',
        "      *> The text of the note in RMU-OUT-NOTE.",
        "       RM-NOTE-TEXT-U.",
        "           MOVE RMU-OUT-NOTE TO RMU-NOTE-WORK",
        '           CALL "rm_finite_math_note_text" USING BY VALUE RMU-NOTE-WORK',
        "               RETURNING RMU-NOTE-PTR",
        "           MOVE SPACES TO RMU-NOTE-TEXT",
        "           IF RMU-NOTE-PTR NOT = NULL",
        "               SET ADDRESS OF RMU-NOTE-BASED TO RMU-NOTE-PTR",
        '               UNSTRING RMU-NOTE-BASED DELIMITED BY X"00" INTO RMU-NOTE-TEXT',
        "           END-IF.",
    ]
    for name, reals, ints, has_when in measured_functions():
        out += uncertain_entry(name, reals, ints, has_when=has_when)
    return "\n".join(out) + "\n"


def uncertain_cases() -> str:
    """Return cobol/test/ucases.cpy: the dispatch of the reference test to the -U entries."""
    out = ["      *> Made by cobol/tools/gen.py. Do not edit.", "EVALUATE TRUE"]
    for name, reals, _, _ in measured_functions():
        out.extend((f'WHEN F-NAME = "{name}"', f"   COMPUTE W-NREAL = {len(reals)}"))
        out.append(f"   PERFORM RM-{cobol_name(name)}-U")
    out += ["WHEN OTHER", "   SET W-UNKNOWN TO TRUE", "END-EVALUATE."]
    return "\n".join(out) + "\n"


def outputs() -> dict[Path, str]:
    """Return every made file as {path: text}."""
    base = ROOT / "cobol"
    out = {base / "test/cases.cpy": dispatch(), base / "test/ints.cpy": declarations(),
           base / "test/ucases.cpy": uncertain_cases(),
           base / "copy/rmfinite-u-data.cpy": uncertain_data(),
           base / "copy/rmfinite-u-proc.cpy": uncertain_proc()}
    readme = base / "README.md"
    if readme.exists():
        out[readme] = re.sub(
            r"(<!-- functions -->\n).*?(<!-- end functions -->)",
            lambda m: m.group(1) + "\n" + readme_functions() + "\n" + m.group(2),
            readme.read_text(), flags=re.DOTALL)
    return out


def main() -> None:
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
