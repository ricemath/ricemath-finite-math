"""Write the R wrappers, C glue, help pages and README function list from the C header.

Usage: gen.py [--check]. Sources: capi/include/ricemath_finite_math.h and docs/pages/functions.md.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_finite_math.h"
UNCERTAIN_HEADER = ROOT / "capi/include/ricemath_finite_math_uncertain.h"
# C lengths of the array arguments of each function that has arrays.
LENGTHS = {
    "npv": {"values": "count"},
    "irr": {"values": "count"},
    "mirr": {"values": "count"},
    "add": {"a": "rows*cols", "b": "rows*cols", "out": "rows*cols"},
    "multiply": {"a": "m*k", "b": "k*p", "out": "m*p"},
    "power": {"a": "n*n", "out": "n*n", "work": "2*n*n"},
    "determinant": {"a": "n*n", "work": "n*n"},
    "solve": {"a": "n*n", "b": "n", "x": "n", "work": "n*n"},
    "inverse": {"a": "n*n", "out": "n*n", "work": "n*n"},
    "is_row_stochastic": {"p": "n*n"},
    "distribution_after": {"p": "n*n", "start": "n", "out": "n", "work": "n"},
    "stationary_distribution": {"p": "n*n", "out": "n", "work": "2*n*n+n"},
    "fundamental_matrix": {"q": "t*t", "out": "t*t", "work": "2*t*t"},
    "expected_steps": {"q": "t*t", "out": "t", "work": "2*t*t+t"},
    "absorption_probabilities": {"q": "t*t", "r": "t*a", "out": "t*a", "work": "3*t*t"},
    "schedule": {"out": "nper"},
    "npv_dated": {"amounts": "count", "times": "(size_t)XLENGTH(s_amounts)"},
    "irr_dated": {"amounts": "count", "times": "(size_t)XLENGTH(s_amounts)"},
    "xnpv": {"amounts": "count", "day_numbers": "(size_t)XLENGTH(s_amounts)"},
    "xnpv_with": {"amounts": "count", "day_numbers": "(size_t)XLENGTH(s_amounts)"},
    "xirr": {"amounts": "count", "day_numbers": "(size_t)XLENGTH(s_amounts)"},
    "xirr_all": {"amounts": "count", "day_numbers": "(size_t)XLENGTH(s_amounts)", "out": "out_len"},
    "xnpv_u": {"amounts": "count", "amount_std_devs": "(size_t)XLENGTH(s_amounts)",
               "day_numbers": "(size_t)XLENGTH(s_amounts)"},
    "xirr_u": {"amounts": "count", "amount_std_devs": "(size_t)XLENGTH(s_amounts)",
               "day_numbers": "(size_t)XLENGTH(s_amounts)"},
}
# Names of the outputs of a dated function that R returns as a pair.
PAIR_OUTPUTS = ("out_value", "out_std_dev")
# R arguments, R checks that make the C sizes, and the result, for the array functions.
SHAPES = {
    "npv": ("rate, values", "count <- NULL", "r"),
    "irr": ("values", "count <- NULL", "r"),
    "mirr": ("values, finance_rate, reinvest_rate", "count <- NULL", "r"),
    "add": (
        "a, b",
        "rows <- nr(a, 'a'); cols <- ncol(a); shape(b, rows, cols, 'b')",
        "by_row(r, rows, cols)",
    ),
    "multiply": (
        "a, b",
        "m <- nr(a, 'a'); k <- ncol(a); p <- ncol_of(b, 'b'); shape(b, k, p, 'b')",
        "by_row(r, m, p)",
    ),
    "power": ("a, e", "n <- square(a, 'a')", "by_row(r, n, n)"),
    "determinant": ("a", "n <- square(a, 'a')", "r"),
    "solve": ("a, b", "n <- square(a, 'a'); size(b, n, 'b')", "r"),
    "inverse": ("a", "n <- square(a, 'a')", "by_row(r, n, n)"),
    "is_row_stochastic": ("p, tol", "n <- square(p, 'p')", "r == 1L"),
    "distribution_after": ("p, start, steps", "n <- square(p, 'p'); size(start, n, 'start')", "r"),
    "stationary_distribution": ("p", "n <- square(p, 'p')", "r"),
    "fundamental_matrix": ("q", "t <- square(q, 'q')", "by_row(r, t, t)"),
    "expected_steps": ("q", "t <- square(q, 'q')", "r"),
    "absorption_probabilities": (
        "q, r",
        "t <- square(q, 'q'); a <- ncol_of(r, 'r'); shape(r, t, a, 'r')",
        "by_row(res, t, a)",
    ),
    "schedule": ("rate, nper, principal", "", "as.data.frame(r)"),
    "npv_dated": ("rate, amounts, times", "same_length(amounts, times = times)", "r"),
    "irr_dated": ("amounts, times", "same_length(amounts, times = times)", "r"),
    "xnpv": ("rate, amounts, day_numbers", "same_length(amounts, day_numbers = day_numbers)", "r"),
    "xnpv_with": ("rate, amounts, day_numbers, year_days",
                  "same_length(amounts, day_numbers = day_numbers)", "r"),
    "xirr": ("amounts, day_numbers, guess",
             "same_length(amounts, day_numbers = day_numbers)", "r"),
    "xirr_all": ("amounts, day_numbers, low, high, max_roots",
                 "same_length(amounts, day_numbers = day_numbers)", "r"),
    "xnpv_u": ("rate, rate_std_dev, amounts, amount_std_devs, day_numbers",
               "same_length(amounts, amount_std_devs = amount_std_devs, day_numbers = day_numbers)",
               "c(value = r[1], std_dev = r[2])"),
    "xirr_u": ("amounts, amount_std_devs, day_numbers, guess",
               "same_length(amounts, amount_std_devs = amount_std_devs, day_numbers = day_numbers)",
               "c(value = r[1], std_dev = r[2])"),
}
# Plain text for R where the words of functions.md do not fit an R matrix or data frame.
R_INPUTS = {
    "add": ["- `a`, `b`: matrices of the same size; finite numbers."],
    "multiply": [
        "- `a`, `b`: matrices of finite numbers; `b` has as many rows as `a` has columns."
    ],
}
R_RESULTS = {
    "is_row_stochastic": "**Result:** `TRUE` when the matrix is valid, `FALSE` when it is not.",
    "schedule": "**Result:** A data frame with one row for each payment and the columns `number`, "
    "`payment`, `interest`, `principal` and `balance`.",
}
EXTRA = ["error_kind", "error_kind_name", "status_name", "library_version", "lp_solve",
         "lp_solve_exact", "lp_solve_steps", "bond_price", "bond_yield", "bond_duration",
         "zero_coupon_price", "zero_coupon_yield",
         "day_count_factor", "days_between", "is_leap_year"]


# Header functions that the generator does not cover: they are written by hand in
# r/src/bonds.c and r/R/bonds.R.
NOT_OFFERED = {
    "bond_price", "bond_yield", "bond_duration", "zero_coupon_price", "zero_coupon_yield",
    "day_count_factor", "days_between", "is_leap_year",
    "loan_summary", "loan_compare", "extra_payment_effect", "savings_goal",
}  # fmt: skip
HAND_WRITTEN = [
    ("bond_price", 7), ("bond_yield", 7), ("bond_duration", 7), ("zero_coupon_price", 4),
    ("zero_coupon_yield", 4), ("day_count_factor", 5), ("days_between", 2), ("is_leap_year", 1),
    ("lp_solve_steps", 8),
]


def functions() -> list[tuple[str, list[tuple[str, str]]]]:
    """Return (name, [(ctype, argument)]) for each f64 computing function."""
    text = HEADER.read_text()
    out = []
    for m in re.finditer(r"^int32_t rm_finite_(\w+)\((.*)\);$", text, re.MULTILINE):
        fname = m.group(1)
        if (fname.endswith(("_f32", "_ratio", "_i64")) or fname == "error_kind" or fname.startswith("lp_")
                or fname in NOT_OFFERED):
            continue
        args = [a.strip().rsplit(" ", 1) for a in m.group(2).split(",")]
        out.append((m.group(1), [(t + " *" if a[0] == "*" else t, a.lstrip("*")) for t, a in args]))
    return out


def propagates() -> dict[str, list[tuple[str, str]]]:
    """Return {name: [(ctype, argument)]} of the exact selectors of each f64 propagate function."""
    text = UNCERTAIN_HEADER.read_text()
    out = {}
    for m in re.finditer(r"^int32_t rm_finite_(\w+)_propagate\((.*)\);$", text, re.MULTILINE):
        args = [a.strip().rsplit(" ", 1) for a in m.group(2).split(",")]
        names = [a[1].lstrip("*") for a in args]
        selectors = names[names.index("corr") + 1 : names.index("out_value")]
        out[m.group(1)] = [(args[names.index(n)][0], n) for n in selectors]
    return out


def propagate_wrapper(
    name: str, selectors: list[tuple[str, str]], *, single: bool
) -> tuple[str, int]:
    """Return the C wrapper of one propagate function and its number of SEXP arguments."""
    flt = "float" if single else "double"
    suffix = "_f32" if single else ""
    sexps = ["value", "std_dev", "corr"] + [a for _, a in selectors]
    lines = [
        "size_t n = (size_t)XLENGTH(s_value);",
        "need(s_std_dev, n);",
        f"const {flt} *value = input{suffix}(s_value);",
        f"const {flt} *std_dev = input{suffix}(s_std_dev);",
        f"const {flt} *corr = NULL;",
        f"if (XLENGTH(s_corr) > 0) {{ need(s_corr, n * n); corr = input{suffix}(s_corr); }}",
    ]
    call = ["value", "std_dev", "corr"]
    for ctype, arg in selectors:
        cast = "Rf_asInteger" if ctype == "int32_t" else f"({ctype})Rf_asReal"
        lines.append(f"{ctype} {arg} = {cast}(s_{arg});")
        call.append(arg)
    lines += [
        f"{flt} out_value = 0, out_std_dev = 0;",
        "int32_t out_note = 0;",
        f"{flt} *grad = zeros(n, sizeof *grad);",
        "rm_finite_error_detail detail;",
    ]
    call += ["&out_value", "&out_std_dev", "&out_note", "grad", "&detail"]
    params = ", ".join(f"SEXP s_{a}" for a in sexps)
    body = "".join(f"    {line}\n" for line in lines)
    return (
        f"static SEXP w_{name}_propagate{suffix}({params}) {{\n{body}"
        f"    int32_t code = rm_finite_{name}_propagate{suffix}({', '.join(call)});\n"
        "    return code != 0 ? failure(code, &detail)\n"
        f"        : propagated_{'f32' if single else 'f64'}"
        "(out_value, out_std_dev, out_note, grad, (R_xlen_t)n);\n}\n"
    ), len(sexps)


def out_argument(arg: str, ctype: str, n: str, flt: str, suffix: str) -> tuple[str, str]:
    """Return the C declaration of an output argument and the C expression of the result."""
    if "period" in ctype:
        return (
            f"rm_finite_period{suffix} *out = zeros({n}, sizeof *out);",
            f"periods{suffix}(out, (R_xlen_t)({n}))",
        )
    if "int32_t" in ctype:
        return (
            f"int32_t *{arg} = zeros(1, sizeof *{arg});",
            f"Rf_ScalarInteger(*{arg})",
        )
    return (
        f"{flt} *{arg} = zeros({n}, sizeof *{arg});",
        f"numbers{suffix}({arg}, (R_xlen_t)({n}))",
    )


def input_arg(ctype: str, arg: str, n: str, flt: str, suffix: str) -> list[str]:
    """Return the C lines that read one SEXP input argument."""
    kind = ctype.replace("double", flt)
    if "*" not in ctype:
        if ctype == "int32_t":
            return [f"int32_t {arg} = Rf_asInteger(s_{arg});"]
        return [f"{kind} {arg} = ({kind})Rf_asReal(s_{arg});"]
    lines = [] if n == "count" else [f"need(s_{arg}, {n});"]
    if "int64" in ctype:
        return [*lines, f"const int64_t *{arg} = day_input(s_{arg});"]
    return [*lines, f"const {flt} *{arg} = input{suffix}(s_{arg});"]


def wrapper_arg(name: str, ctype: str, arg: str, ctx: dict) -> None:
    """Add the sexp, body, call and result parts of one C argument to ctx."""
    flt, suffix = ctx["flt"], ctx["suffix"]
    body, call = ctx["body"], ctx["call"]
    n = LENGTHS.get(name, {}).get(arg, "1")
    if arg == "detail":
        call.append("&detail")
    elif arg == "count":
        body.append(f"size_t count = (size_t)XLENGTH(s_{ctx['first']});")
        call.append("count")
    elif arg in PAIR_OUTPUTS:
        body.append(f"{flt} {arg} = 0;")
        call.append(f"&{arg}")
        ctx["result"] = f"pair{suffix}(out_value, out_std_dev)"
    elif arg == "out_len":
        ctx["sexps"].append(arg)
        body.insert(0, "size_t out_len = (size_t)Rf_asReal(s_out_len);")
        call.append("out_len")
    elif arg == "found":
        body.append("size_t found = 0;")
        call.append("&found")
    elif arg in ("out", "x") and "*" in ctype:
        declaration, result = out_argument(arg, ctype, n, flt, suffix)
        ctx["result"] = f"numbers{suffix}(out, (R_xlen_t)found)" if name == "xirr_all" else result
        body.append(declaration)
        call.append(arg)
    elif arg == "work":
        body.append(f"{flt} *work = zeros({LENGTHS[name][arg]}, sizeof *work);")
        call.append("work")
    else:
        ctx["sexps"].append(arg)
        call.append(arg)
        n = LENGTHS[name][arg] if "*" in ctype else "1"
        body.extend(input_arg(ctype, arg, n, flt, suffix))


def c_wrapper(name: str, args: list[tuple[str, str]], *, single: bool) -> tuple[str, list[str]]:
    """Return the C wrapper of one function and its number of SEXP arguments."""
    ctx = {"flt": "float" if single else "double", "suffix": "_f32" if single else "",
           "sexps": [], "body": [], "call": [], "result": None,
           "first": next((a for t, a in args if t.startswith("const ")), "values")}
    for ctype, arg in args:
        wrapper_arg(name, ctype, arg, ctx)
    suffix, sexps = ctx["suffix"], ctx["sexps"]
    params = ", ".join(f"SEXP s_{a}" for a in sexps)
    lines = "".join(f"    {line}\n" for line in ctx["body"])
    return (
        f"static SEXP w_{name}{suffix}({params}) {{\n{lines}"
        "    rm_finite_error_detail detail;\n"
        f"    int32_t code = rm_finite_{name}{suffix}({', '.join(ctx['call'])});\n"
        f"    return code != 0 ? failure(code, &detail) : {ctx['result']};\n}}\n"
    ), sexps


def c_file() -> str:
    """Return src/wrappers.c."""
    parts = ['/* Made by r/tools/gen.py. Do not edit. */\n#include "glue.h"\n']
    table = []
    for name, args in functions():
        for single in (False, True):
            code, sexps = c_wrapper(name, args, single=single)
            parts.append(code)
            full = name + ("_f32" if single else "")
            table.append(f'    {{"w_{full}", (DL_FUNC)&w_{full}, {len(sexps)}}},')
    for name, selectors in propagates().items():
        for single in (False, True):
            code, count = propagate_wrapper(name, selectors, single=single)
            parts.append(code)
            full = name + "_propagate" + ("_f32" if single else "")
            table.append(f'    {{"w_{full}", (DL_FUNC)&w_{full}, {count}}},')
    parts.append(
        "SEXP w_lp_solve(SEXP, SEXP, SEXP, SEXP, SEXP);\n"
        "SEXP w_lp_solve_exact(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);\n"
        + "".join(f"SEXP w_{n}({', '.join(['SEXP'] * k)});\n" for n, k in HAND_WRITTEN) +
        "static const R_CallMethodDef calls[] = {\n" + "\n".join(table) + "\n"
        '    {"w_lp_solve", (DL_FUNC)&w_lp_solve, 5},\n'
        '    {"w_lp_solve_exact", (DL_FUNC)&w_lp_solve_exact, 8},\n'
        + "".join(f'    {{"w_{n}", (DL_FUNC)&w_{n}, {k}}},\n' for n, k in HAND_WRITTEN) +
        '    {"w_error_kind", (DL_FUNC)&w_error_kind, 1},\n'
        '    {"w_error_kind_name", (DL_FUNC)&w_error_kind_name, 1},\n'
        '    {"w_status_name", (DL_FUNC)&w_status_name, 1},\n'
        '    {"w_library_version", (DL_FUNC)&w_library_version, 0},\n'
        "    {NULL, NULL, 0}\n};\n\n"
        "void R_init_ricemathfinitemath(DllInfo *dll) {\n"
        "    R_registerRoutines(dll, NULL, calls, NULL, NULL);\n"
        "    R_useDynamicSymbols(dll, FALSE);\n}\n"
    )
    return "\n".join(parts)


DEFAULTS = {"guess": "0.1", "max_roots": "20"}


def formal(a: str) -> str:
    """Return one R formal argument with its default."""
    if a == "when":
        return a + ' = "end"'
    return f"{a} = {DEFAULTS[a]}" if a in DEFAULTS else a


def signature(name: str, args: list[tuple[str, str]]) -> list[str]:
    """Return the R argument names of one function."""
    if name in SHAPES:
        return SHAPES[name][0].split(", ")
    return [a for _, a in args if a not in ("out", "detail", "found", *PAIR_OUTPUTS)]


def r_argument(name: str, ctype: str, arg: str) -> str:
    """Return the R expression that passes one argument to the C call."""
    if arg == "out_len":
        return "whole(max_roots, 'max_roots')"
    if "int64" in ctype:
        return f"days({arg}, '{arg}')"
    if "*" in ctype:
        rows = arg in ("a", "b", "p", "q", "r") and not (arg == "b" and name == "solve")
        return f"rows_of({arg}, '{arg}')" if rows else f"vec({arg}, '{arg}')"
    if arg in ("rows", "cols", "m", "k", "n", "t") or (
        name in ("multiply", "absorption_probabilities") and arg in ("p", "a")
    ):
        return arg
    if ctype in ("uint32_t", "size_t"):
        return f"whole({arg}, '{arg}')"
    return "timing(when)" if arg == "when" else f"num({arg}, '{arg}')"


def r_function(name: str, args: list[tuple[str, str]]) -> str:
    """Return the R code of one function."""
    names = signature(name, args)
    formals = ", ".join(formal(a) for a in names)
    lines = []
    if name in SHAPES and SHAPES[name][1] not in ("", "count <- NULL"):
        lines.append(SHAPES[name][1])
    passed = [r_argument(name, ctype, arg) for ctype, arg in args
              if arg not in ("out", "x", "work", "detail", "count", "found", *PAIR_OUTPUTS)]
    values = ", ".join(passed)
    if name in propagates() or name == "schedule":
        selectors = ", ".join(f'"{a}"' for _, a in propagates().get(name, []))
        bound = ", ".join(f"{a} = {a}" for a in names)
        lines.insert(
            0,
            f"if (measured({', '.join(names)})) "
            f"return(uncertain('{name}', list({bound}), c({selectors}), single))",
        )
    call = f"run(single, C_w_{name}, C_w_{name}_f32{', ' if values else ''}{values})"
    result = SHAPES[name][2] if name in SHAPES else "r"
    target = "res" if name == "absorption_probabilities" else "r"
    lines.extend((f"{target} <- {call}", result))
    body = "".join(f"  {line}\n" for line in lines)
    return f"{name} <- function({formals}, single = FALSE) {{\n{body}}}\n"


def sections() -> dict[str, str]:
    """Map each function name to its section of functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    pat = r"^### (\w+)\n(.*?)(?=^#{2,3} |\Z)"
    return {m.group(1): m.group(2) for m in re.finditer(pat, text, re.MULTILINE | re.DOTALL)}


def readme_section(name: str, args: list[tuple[str, str]], text: str) -> str:
    """Return the README section of one function."""
    names = signature(name, args)
    plain = re.search(r"^\*\*In plain words:\*\*.*$", text, re.MULTILINE).group(0)
    bullets = re.search(r"\*\*Inputs:\*\*\n\n(.*?)\n\n", text, re.DOTALL).group(1).split("\n")
    hidden = {"rows", "cols", "out", "work", "m", "k", "n", "t", "x"}
    if name in ("multiply", "absorption_probabilities"):
        hidden |= {"p", "a"} - set(names)
    keep = []
    for bullet in bullets:
        found = re.findall(r"`(\w+)`", bullet.split(":")[0])
        if found and set(found) <= hidden - set(names):
            continue
        line = bullet.replace("`When::End` or `When::Begin`", '`"end"` (the default) or `"begin"`')
        line = re.sub(r"`(rows|m|k|n|t|a|p) \* (cols|k|p|n|t|a)`", r"`\1` by `\2`", line)
        keep.append(line)
    result = re.search(r"^\*\*Result:\*\*.*$", text, re.MULTILINE).group(0)
    result = re.sub(r" (is|are) written to `(out|x)`", r" \1 returned", result)
    keep = R_INPUTS.get(name, keep)
    result = R_RESULTS.get(name, result)
    call = ", ".join(formal(a) for a in names)
    return (
        f"### {name}\n\n`{name}({call}, single = FALSE)`\n\n{plain}\n\n**Inputs:**\n\n"
        + "\n".join(keep)
        + f"\n\n{result}\n"
    )


def rd(name: str, usage: str, params: list[str], title: str) -> str:
    """Return one help page."""
    items = "".join(
        f"\\item{{{p}}}{{Input \\code{{{p}}}. See the package README.}}\n" for p in params
    )
    args = f"\\arguments{{\n{items}}}\n" if params else ""
    return (
        f"% Made by r/tools/gen.py. Do not edit.\n\\name{{{name}}}\n\\alias{{{name}}}\n"
        f"\\title{{{title}}}\n\\usage{{\n{usage}\n}}\n{args}"
        f"\\description{{\n{title}\n}}\n"
    )


def outputs() -> dict[Path, str]:
    """Return every made file as {path: text}."""
    docs = sections()
    funcs = functions()
    r_dir = ROOT / "r"
    out = {r_dir / "src/wrappers.c": c_file()}
    out[r_dir / "R/functions.R"] = "# Made by r/tools/gen.py. Do not edit.\n\n" + "\n".join(
        r_function(n, a) for n, a in funcs
    )
    exports = [n for n, _ in funcs] + EXTRA
    out[r_dir / "NAMESPACE"] = (
        "# Made by r/tools/gen.py. Do not edit.\n"
        'useDynLib(ricemathfinitemath, .registration = TRUE, .fixes = "C_")\n'
        + "".join(f"export({n})\n" for n in exports)
        + "S3method(print, uncertain_record)\n"
    )
    for name, args in funcs:
        names = signature(name, args)
        usage = ", ".join(formal(a) for a in names)
        plain = re.search(r"\*\*In plain words:\*\* (.*)", docs[name]).group(1).replace("%", "\\%")
        out[r_dir / f"man/{name}.Rd"] = rd(
            name, f"{name}({usage}, single = FALSE)", [*names, "single"], plain
        )
    for name, params, title in (
        ("error_kind", ["code"], "Give the error kind number of a code."),
        ("error_kind_name", ["code"], "Give the error kind name of a code."),
        ("status_name", ["status"], "Give the name of a status number."),
        ("library_version", [], "Give the version of the C library."),
    ):
        out[r_dir / f"man/{name}.Rd"] = rd(name, f"{name}({', '.join(params)})", params, title)
    readme = r_dir / "README.md"
    if readme.exists():
        block = "\n".join(readme_section(n, a, docs[n]) for n, a in funcs)
        out[readme] = re.sub(
            r"(<!-- functions -->\n).*?(<!-- end functions -->)",
            lambda m: m.group(1) + "\n" + block + "\n" + m.group(2),
            readme.read_text(),
            flags=re.DOTALL,
        )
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
            path.write_text(text)
    if bad:
        sys.exit("gen.py: out of date: " + ", ".join(bad))


if __name__ == "__main__":
    main()
