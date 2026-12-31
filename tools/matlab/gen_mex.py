"""Generate the MATLAB binding from the public C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"
BASE = {
    "absorption_probabilities",
    "add",
    "annuity_fv",
    "annuity_pv",
    "balance_after",
    "compound_amount",
    "continuous_amount",
    "declining_balance",
    "determinant",
    "distribution_after",
    "double_declining_balance",
    "effective_rate",
    "expected_steps",
    "fundamental_matrix",
    "fv",
    "growing_annuity_pv",
    "growing_perpetuity",
    "inverse",
    "ipmt",
    "irr",
    "is_row_stochastic",
    "mirr",
    "multiply",
    "nominal_rate",
    "nper",
    "npv",
    "perpetuity",
    "pmt",
    "power",
    "ppmt",
    "pv",
    "rate",
    "schedule",
    "simple_interest",
    "sinking_fund_payment",
    "solve",
    "stationary_distribution",
    "straight_line",
    "sum_of_years_digits",
    "time_to_multiple",
    "total_interest",
    "total_paid",
    "bond_price",
    "bond_yield",
    "bond_duration",
    "zero_coupon_price",
    "zero_coupon_yield",
    "day_count_factor",
    "days_between",
    "is_leap_year",
}
# Functions that have no _f32 export in the C header (the double export serves both classes).
NO_F32 = {"days_between", "is_leap_year"}


# Lengths are in elements and follow docs/c-api.md (row-order matrix storage).
SHAPES = {
    "npv": ({"values": "count"}, "1", "0"),
    "irr": ({"values": "count"}, "1", "0"),
    "mirr": ({"values": "count"}, "1", "0"),
    "add": ({"a": "product(rows, cols)", "b": "product(rows, cols)"}, "product(rows, cols)", "0"),
    "multiply": ({"a": "product(m, k)", "b": "product(k, p)"}, "product(m, p)", "0"),
    "power": ({"a": "product(n, n)"}, "product(n, n)", "product(2, product(n, n))"),
    "determinant": ({"a": "product(n, n)"}, "1", "product(n, n)"),
    "solve": ({"a": "product(n, n)", "b": "n"}, "n", "product(n, n)"),
    "inverse": ({"a": "product(n, n)"}, "product(n, n)", "product(n, n)"),
    "is_row_stochastic": ({"p": "product(n, n)"}, "1", "0"),
    "distribution_after": ({"p": "product(n, n)", "start": "n"}, "n", "n"),
    "stationary_distribution": ({"p": "product(n, n)"}, "n", "sum(product(2, product(n, n)), n)"),
    "fundamental_matrix": ({"q": "product(t, t)"}, "product(t, t)", "product(2, product(t, t))"),
    "expected_steps": ({"q": "product(t, t)"}, "t", "sum(product(2, product(t, t)), t)"),
    "absorption_probabilities": (
        {"q": "product(t, t)", "r": "product(t, a)"},
        "product(t, a)",
        "product(3, product(t, t))",
    ),
    "schedule": ({}, "product(5, nper)", "0"),
    "bond_price": ({}, "3", "0"),
    "bond_yield": ({}, "1", "0"),
    "bond_duration": ({}, "4", "0"),
    "zero_coupon_price": ({}, "1", "0"),
    "zero_coupon_yield": ({}, "1", "0"),
    "day_count_factor": ({}, "3", "0"),
    "days_between": ({}, "1", "0"),
    "is_leap_year": ({}, "1", "0"),
}


# Local variable declared before the C call, by function.
LOCALS = {
    "is_row_stochastic": "int32_t truth = 0;",
    "day_count_factor": "int64_t fraction[2] = {0, 0};",
    "days_between": "int64_t days = 0;",
    "is_leap_year": "int32_t leap = 0;",
}
# C "out" argument expression, by function (default: the result data).
OUT_ARG = {
    "is_row_stochastic": "&truth",
    "days_between": "&days",
    "is_leap_year": "&leap",
    "schedule": "periods",
}
# Result slots copied from a local after the call: (slot, local, cast).
COPY_BACK = {
    "day_count_factor": [(1, "fraction[0]"), (2, "fraction[1]")],
    "days_between": [(0, "days")],
    "is_leap_year": [(0, "leap")],
    "is_row_stochastic": [(0, "truth")],
}


def call_value(name: str, param: str, typ: str) -> str:
    """Return the C argument expression for one parameter."""
    ctyp, arg = param.rsplit(" ", 1)
    arg = arg.lstrip("*")
    if arg == "fraction":
        return "fraction"
    if arg == "out" and name in OUT_ARG:
        return OUT_ARG[name]
    if arg in {"out", "x"}:
        return f"({typ} *)mxGetData(result)"
    if arg == "work":
        return f"({typ} *)scratch"
    return f"({typ}){arg}" if ctyp == "double" and typ == "float" else arg


def vector_call(name: str, params: list[str], args: list, typ: str, suffix: str) -> list[str]:
    """Emit one precision's C call and release its converted input vectors."""
    lengths = SHAPES[name][0]
    data = f"(({typ} *)mxGetData(result))"
    lines = ["        if (single) {" if suffix else "        else {"]
    lines += [
        f"            {typ} *{arg} = vector_data(inputs[{i}], single);"
        for i, (_, arg) in enumerate(args)
        if arg in lengths
    ]
    if name in LOCALS:
        lines.append("            " + LOCALS[name])
    if name == "schedule":
        lines.append(
            f"            rm_finite_period{suffix} *periods = "
            "mxCalloc(nper ? nper : 1, sizeof(*periods));"
        )
    values = [call_value(name, param, typ) for param in params[:-1]]
    suffix = "" if name in NO_F32 else suffix
    lines.append(f"            code = rm_finite_{name}{suffix}({', '.join(values)}, &detail);")
    lines += [
        f"            {data}[{slot}] = ({typ}){local};" for slot, local in COPY_BACK.get(name, [])
    ]
    if name == "schedule":
        for j, field in enumerate(["number", "payment", "interest", "principal", "balance"]):
            cast = f"({typ})" if field == "number" else ""
            lines.append(
                f"            for (size_t i = 0; i < nper; ++i) {{ "
                f"{data}[5*i+{j}] = {cast}periods[i].{field}; }}"
            )
        lines.append("            mxFree(periods);")
    lines.extend(f"            mxFree({arg});" for arg in lengths)
    lines.append("        }")
    return lines


def vector_binding(name: str, params: list[str], index: int) -> tuple[list, str, str]:
    """Generate checked storage and precision-specific C calls, never formulas."""
    lengths, output, work = SHAPES[name]
    inputs = [
        p
        for p in params[:-1]
        if not ("*" in p and not p.startswith("const")) and p != "size_t count"
    ]
    args = [p.rsplit(" ", 1) for p in inputs]
    args = [(t, n.lstrip("*")) for t, n in args]
    lines = [f"    case {index}: {{"]
    for i, (typ, arg) in enumerate(args):
        if arg not in lengths:
            kind = (
                "f"
                if typ == "double"
                else "z"
                if typ == "size_t"
                else "w"
                if typ == "int32_t"
                else "u"
            )
            cast = "" if typ == "double" else f"({typ})"
            lines.append(f"        const {typ} {arg} = {cast}scalar(inputs[{i}], '{kind}');")
    if "values" in lengths:
        i = next(i for i, (_, n) in enumerate(args) if n == "values")
        lines.append(f"        const size_t count = mxGetNumberOfElements(inputs[{i}]);")
    for typ, arg in args:
        if typ == "size_t":
            pos = next(j for j, p in enumerate(params) if p.endswith(" " + arg))
            lines.append(
                f'        if ({arg} == 0) {{ return dimension_error("{arg}", {pos}, error); }}'
            )
    for i, (_, arg) in enumerate(args):
        if arg in lengths:
            pos = next(j for j, p in enumerate(params) if p.endswith("*" + arg))
            lines.append(
                f"        if (!vector_length(inputs[{i}], {lengths[arg]}, "
                f'"{arg}", {pos}, error)) {{ '
                "return mxCreateDoubleMatrix(0, 0, mxREAL); }"
            )
    lines += [
        f"        const size_t output = {output};",
        f"        const size_t workspace = {work};",
        "        mxArray *result = numeric(output, single);",
        "        void *scratch = mxCalloc(workspace ? workspace : 1, sizeof(double));",
        "        rm_finite_error_detail detail = {0};",
        "        int32_t code = 0;",
    ]
    for typ, suffix in (("float", "_f32"), ("double", "")):
        lines.extend(vector_call(name, params, args, typ, suffix))
    lines += [
        "        mxFree(scratch);",
        "        *error = error_detail(code, &detail);",
        (
            "        if (code != 0) { mxDestroyArray(result); "
            "result = mxCreateDoubleMatrix(0, 0, mxREAL); }"
        ),
        "        return result;",
        "    }",
    ]
    names = ", ".join(n for _, n in args)
    wrapper = (
        f"function [result, err] = {name}({names})\n"
        f"% {name.upper()} Call the C library; vectors use row-order matrix storage.\n"
        f"% Usage: result = ricemath.finitemath.{name}({names})\n"
        "% Dimensions and counts are scalars; slices are full real vectors.\n"
        "% Output: column vector (single if any input is single).\n"
        + (
            "% Schedule records: number, payment, interest, principal, balance.\n"
            if name == "schedule"
            else ""
        )
        + "% Errors: ricemath:finitemath:<kind>, including length_mismatch.\n"
        + COPYRIGHT
        + f"    [result, err] = ricemath_finitemath_call(nargout, '{name}', {{{names}}});\n"
        "end\n"
    )
    return lines, f'    {{"{name}", {len(args)}, "v"}},', wrapper


def scalar_unit(typ: str, arg: str) -> str:
    """Describe a scalar input in the generated MATLAB help."""
    if arg == "when":
        return "0=end, 1=begin"
    if typ == "uint32_t":
        return "integer count"
    if "rate" in arg or arg == "growth":
        return "fraction per period"
    return {
        "nper": "periods",
        "time": "periods",
        "years": "years",
        "multiple": "dimensionless ratio",
    }.get(arg, "currency units")


def scalar_binding(name: str, params: list[str], index: int) -> tuple[list, str, str]:
    """Generate a scalar dispatch case, table entry and MATLAB wrapper."""
    args = [p.rsplit(" ", 1) for p in params[:-2]]
    kinds = "".join({"double": "f", "uint32_t": "u", "int32_t": "w"}[t] for t, _ in args)
    entry = f'    {{"{name}", {len(args)}, "{kinds}"}},'
    cases = [f"    case {index}: {{"]
    for ctype, suffix in (("float", "_f32"), ("double", "")):
        values = ", ".join(
            f"({ctype if t == 'double' else t})a[{i}]" for i, (t, _) in enumerate(args)
        )
        condition = "if (single)" if suffix else "else"
        cases.extend(
            [
                f"        {condition} {{",
                f"            {ctype} value = 0;",
                f"            code = rm_finite_{name}{suffix}({values}, &value, detail);",
                "            *out = (double)value;",
                "        }",
            ]
        )
    cases.extend(["        break;", "    }"])
    names = ", ".join(n for _, n in args)
    help_lines = [
        f"function [result, err] = {name}({names})",
        f"% {name.upper()} Compute {name.replace('_', ' ')}.",
        f"% Usage: result = ricemath.finitemath.{name}({names})",
        "% Inputs (real arrays, with singleton expansion):",
    ]
    for typ, arg in args:
        unit = scalar_unit(typ, arg)
        help_lines.append(f"%   {arg}: {unit}.")
    wrapper = "\n".join(help_lines) + (
        "%\n% Output: numeric array; any single input selects the C f32 export.\n"
        "% Errors: ricemath:finitemath:<kind>, with C error detail text.\n"
        + COPYRIGHT
        + f"    [result, err] = ricemath_finitemath_call(nargout, '{name}', {names});\nend\n"
    )
    return cases, entry, wrapper


def uncertain_case(name: str, params: list[str], index: int) -> list[str]:
    """Emit the propagate call of one scalar function, in both precisions."""
    args = [p.rsplit(" ", 1) for p in params[:-2]]
    n = len([a for t, a in args if t == "double"])
    ints = [t for t, _ in args if t != "double"]
    lines = [f"    case {index}: {{"]
    for typ, suffix in (("float", "_f32"), ("double", "")):
        conv = [f"({t})ints[{j}]" for j, t in enumerate(ints)]
        lines.append("        if (single) {" if suffix else "        else {")
        if suffix:
            call = ", ".join(["fv", "fs", "NULL", *conv, "&fo", "&fe", "note", "fg", "detail"])
            loop = f"            for (size_t i = 0; i < {n}; ++i) "
            lines += [
                f"            {typ} fv[{n}], fs[{n}], fg[{n}], fo = 0, fe = 0;",
                loop + f"{{ fv[i] = ({typ})v[i]; fs[i] = ({typ})s[i]; fg[i] = 0; }}",
                f"            code = rm_finite_{name}_propagate{suffix}({call});",
                "            *ov = (double)fo; *os = (double)fe;",
                loop + "{ grad[i] = (double)fg[i]; }",
            ]
        else:
            call = ", ".join(["v", "s", "NULL", *conv, "ov", "os", "note", "grad", "detail"])
            lines.append(f"            code = rm_finite_{name}_propagate({call});")
        lines.append("        }")
    lines += ["        break;", "    }"]
    return lines


# Dated cash flows: (inputs, C call after the inputs are read, output length, doc line).
# Inputs: f scalar, a amounts, t times, d day numbers (integers), s amount deviations.
DATED = {
    "npv_dated": (
        "f a t",
        "rm_finite_npv_dated(rate, amounts, times, count, out, &detail)",
        "1",
        "Net present value; times are years.",
    ),
    "irr_dated": (
        "a t",
        "rm_finite_irr_dated(amounts, times, count, out, &detail)",
        "1",
        "Internal rate of return; times are years.",
    ),
    "xnpv": (
        "f a d",
        "rm_finite_xnpv(rate, amounts, days, count, out, &detail)",
        "1",
        "Net present value of dated cash flows; days are day numbers.",
    ),
    "xnpv_with": (
        "f a d f",
        "rm_finite_xnpv_with(rate, amounts, days, count, year_days, out, &detail)",
        "1",
        "Like xnpv with the number of days in a year.",
    ),
    "xirr": (
        "a d f",
        "rm_finite_xirr(amounts, days, count, guess, out, &detail)",
        "1",
        "Internal rate of return of dated cash flows.",
    ),
    "xirr_all": (
        "a d f f",
        "rm_finite_xirr_all(amounts, days, count, low, high, out, 32, &found, &detail)",
        "found",
        "Every root between low and high (at most 32), as a column vector.",
    ),
    "xnpv_u": (
        "f f a s d",
        (
            "rm_finite_xnpv_u(rate, rate_std_dev, amounts, amount_std_devs, days, count, "
            "&out[0], &out[1], &detail)"
        ),
        "2",
        "Value and standard deviation of xnpv, from a standard deviation for each input.",
    ),
    "xirr_u": (
        "a s d f",
        (
            "rm_finite_xirr_u(amounts, amount_std_devs, days, count, guess, "
            "&out[0], &out[1], &detail)"
        ),
        "2",
        "Value and standard deviation of xirr, from a standard deviation for each input.",
    ),
}
DATED_NAMES = {
    "npv_dated": ["rate", "amounts", "times"],
    "irr_dated": ["amounts", "times"],
    "xnpv": ["rate", "amounts", "day_numbers"],
    "xnpv_with": ["rate", "amounts", "day_numbers", "year_days"],
    "xirr": ["amounts", "day_numbers", "guess"],
    "xirr_all": ["amounts", "day_numbers", "low", "high"],
    "xnpv_u": ["rate", "rate_std_dev", "amounts", "amount_std_devs", "day_numbers"],
    "xirr_u": ["amounts", "amount_std_devs", "day_numbers", "guess"],
}


def dated_binding(name: str, index: int) -> tuple[list, str, str]:
    """Generate the gateway case of one dated cash flow function (double precision)."""
    kinds, call, size, doc = DATED[name]
    names = DATED_NAMES[name]
    lines = [f"    case {index}: {{"]
    vectors = []
    cvar = {"a": "amounts", "t": "times", "d": "days", "s": "amount_std_devs"}
    for i, (kind, arg) in enumerate(zip(kinds.split(), names, strict=True)):
        if kind == "f":
            lines.append(f"        const double {arg} = scalar(inputs[{i}], 'f');")
        else:
            vectors.append((i, kind, arg))
    first = vectors[0][0]
    lines.append(f"        const size_t count = mxGetNumberOfElements(inputs[{first}]);")
    for i, _, arg in vectors:
        lines.append(
            f'        if (!vector_length(inputs[{i}], count, "{arg}", {i}, error)) {{ '
            "return mxCreateDoubleMatrix(0, 0, mxREAL); }"
        )
    for i, kind, _arg in vectors:
        if kind == "d":
            lines.append(f"        int64_t *days = day_data(inputs[{i}], count);")
        else:
            lines.append(f"        double *{cvar[kind]} = vector_data(inputs[{i}], 0);")
    lines += [
        "        size_t found = 0;",
        "        double out[32] = {0};",
        "        rm_finite_error_detail detail = {0};",
        f"        const int32_t code = {call};",
        "        (void)found;",
    ]
    lines += [f"        mxFree({cvar[k]});" for _, k, _ in vectors]
    lines += [
        "        *error = error_detail(code, &detail);",
        "        mxArray *result = code == 0 ? numeric(" + size + ", 0) : "
        "mxCreateDoubleMatrix(0, 0, mxREAL);",
        f"        if (code == 0) {{ memcpy(mxGetData(result), out, ({size}) * sizeof(double)); }}",
        "        return result;",
        "    }",
    ]
    joined = ", ".join(names)
    wrapper = (
        f"function [result, err] = {name}({', '.join(names)})\n"
        f"% {name.upper()} {doc}\n"
        f"% Usage: result = ricemath.finitemath.{name}({', '.join(names)})\n"
        "% Amounts and day numbers are real vectors of the same length; day numbers are integers.\n"
        "% Output: column vector of double.\n"
        "% Errors: ricemath:finitemath:<kind>, including length_mismatch.\n"
        + COPYRIGHT
        + f"    [result, err] = ricemath_finitemath_call(nargout, '{name}', {{{joined}}});\n"
        "end\n"
    )
    return lines, f'    {{"{name}", {len(names)}, "v"}},', wrapper


LP_NAMES = {
    "lp_solve": ["sense", "n", "m", "c", "a", "relations", "b"],
    "lp_solve_exact": [
        "sense",
        "n",
        "m",
        "c_num",
        "c_den",
        "a_num",
        "a_den",
        "relations",
        "b_num",
        "b_den",
    ],
}
LP_DOC = {
    "lp_solve": "Solve a linear program. Result: status, objective, x(n), slack(m), dual(m), "
    "reduced_cost(n).",
    "lp_solve_exact": "Solve a linear program with fractions (int64 numerator and denominator). "
    "Result: status, then each number of lp_solve as numerator and denominator.",
}
LP_PRELUDE = [
    "        const int32_t sense = (int32_t)scalar(inputs[0], 'w');",
    "        const size_t n = (size_t)scalar(inputs[1], 'z');",
    "        const size_t m = (size_t)scalar(inputs[2], 'z');",
    '        if (n == 0 || n > 64) { return dimension_error("n", 1, error); }',
    '        if (m == 0 || m > 64) { return dimension_error("m", 2, error); }',
]
LP_BODY = {
    "lp_solve": [
        '        if (!vector_length(inputs[3], n, "c", 3, error) ||',
        '            !vector_length(inputs[4], product(m, n), "a", 4, error) ||',
        '            !vector_length(inputs[5], m, "relations", 5, error) ||',
        '            !vector_length(inputs[6], m, "b", 6, error)) {',
        "            return mxCreateDoubleMatrix(0, 0, mxREAL);",
        "        }",
        "        double *c = vector_data(inputs[3], 0);",
        "        double *a = vector_data(inputs[4], 0);",
        "        int32_t *rel = int32_data(inputs[5], m);",
        "        double *b = vector_data(inputs[6], 0);",
        "        double *w = mxCalloc(sum(product(2, n), sum(product(2, m), 2)), sizeof(double));",
        "        int32_t status = 0;",
        "        rm_finite_error_detail detail = {0};",
        (
            "        const int32_t code = rm_finite_lp_solve(sense, n, m, c, a, rel, b,"
            " &status, w + 2,"
            " &w[1], w + 2 + n, w + 2 + n + m, w + 2 + n + 2 * m, &detail);"
        ),
        "        mxFree(c); mxFree(a); mxFree(rel); mxFree(b);",
        "        *error = error_detail(code, &detail);",
        "        mxArray *result = mxCreateDoubleMatrix(0, 0, mxREAL);",
        "        if (code == 0) {",
        "            const size_t total = (status == 0) ? 2 + 2 * n + 2 * m : 1;",
        "            w[0] = (double)status;",
        "            mxDestroyArray(result);",
        "            result = numeric(total, 0);",
        "            memcpy(mxGetData(result), w, total * sizeof(double));",
        "        }",
        "        mxFree(w);",
        "        return result;",
    ],
    "lp_solve_exact": [
        '        if (!vector_length(inputs[3], n, "c_num", 3, error) ||',
        '            !vector_length(inputs[4], n, "c_den", 4, error) ||',
        '            !vector_length(inputs[5], product(m, n), "a_num", 5, error) ||',
        '            !vector_length(inputs[6], product(m, n), "a_den", 6, error) ||',
        '            !vector_length(inputs[7], m, "relations", 7, error) ||',
        '            !vector_length(inputs[8], m, "b_num", 8, error) ||',
        '            !vector_length(inputs[9], m, "b_den", 9, error)) {',
        "            return mxCreateDoubleMatrix(0, 0, mxREAL);",
        "        }",
        "        int64_t *cn = day_data(inputs[3], n);",
        "        int64_t *cd = day_data(inputs[4], n);",
        "        int64_t *an = day_data(inputs[5], product(m, n));",
        "        int64_t *ad = day_data(inputs[6], product(m, n));",
        "        int32_t *rel = int32_data(inputs[7], m);",
        "        int64_t *bn = day_data(inputs[8], m);",
        "        int64_t *bd = day_data(inputs[9], m);",
        "        const size_t cells = sum(product(2, n), sum(product(2, m), 1));",
        "        int64_t *nu = mxCalloc(cells, sizeof(int64_t));",
        "        int64_t *de = mxCalloc(cells, sizeof(int64_t));",
        "        rm_finite_lp_exact_out out = {nu + 1, de + 1, nu, de, nu + 1 + n, de + 1 + n,",
        "            nu + 1 + n + m, de + 1 + n + m, nu + 1 + n + 2 * m, de + 1 + n + 2 * m};",
        "        int32_t status = 0;",
        "        rm_finite_error_detail detail = {0};",
        (
            "        const int32_t code = rm_finite_lp_solve_exact(sense, n, m, cn, cd, an, ad,"
            " rel,"
            " bn, bd, &status, &out, &detail);"
        ),
        (
            "        mxFree(cn); mxFree(cd); mxFree(an); mxFree(ad);"
            " mxFree(rel); mxFree(bn); mxFree(bd);"
        ),
        "        *error = error_detail(code, &detail);",
        "        mxArray *result = mxCreateDoubleMatrix(0, 0, mxREAL);",
        "        if (code == 0) {",
        "            const size_t total = (status == 0) ? 1 + 2 * cells : 1;",
        "            mxDestroyArray(result);",
        "            result = numeric(total, 0);",
        "            double *r = (double *)mxGetData(result);",
        "            r[0] = (double)status;",
        "            for (size_t i = 0; status == 0 && i < cells; ++i) {",
        "                r[1 + i] = (double)nu[i];",
        "                r[1 + cells + i] = (double)de[i];",
        "            }",
        "        }",
        "        mxFree(nu); mxFree(de);",
        "        return result;",
    ],
}


def lp_binding(name: str, index: int) -> tuple[list, str, str]:
    """Generate the gateway case of an LP function (double results)."""
    names = LP_NAMES[name]
    joined = ", ".join(names)
    lines = [f"    case {index}: {{", *LP_PRELUDE, *LP_BODY[name], "    }"]
    layout = (
        "% Output: column vector [status; objective; x; slack; dual; reduced_cost]; only the\n"
        "% status when it is not 0 (1 infeasible, 2 unbounded).\n"
        if name == "lp_solve"
        else "% Output: column vector [status; numerators; denominators]. Each half holds"
        " objective,\n"
        "% x, slack, dual, reduced_cost in this order; only the status when it is not 0.\n"
        "% Numerators and denominators are integers below 2^53.\n"
    )
    wrapper = (
        f"function [result, err] = {name}({', '.join(names)})\n"
        f"% {name.upper()} {LP_DOC[name]}\n"
        f"% Usage: result = ricemath.finitemath.{name}({', '.join(names)})\n"
        "% sense: 0 maximize, 1 minimize. relations: -1 <=, 0 =, 1 >=. a is m*n, row-major.\n"
        + layout
        + "% Errors: ricemath:finitemath:<kind>, including length_mismatch.\n"
        + COPYRIGHT
        + f"    [result, err] = ricemath_finitemath_call(nargout, '{name}', {{{joined}}});\n"
        "end\n"
    )
    return lines, f'    {{"{name}", {len(names)}, "v"}},', wrapper


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return all generated paths and their deterministic contents."""
    header = (ROOT / "capi/include/ricemath_finite_math.h").read_text()
    signatures = dict(re.findall(r"int32_t rm_finite_(\w+)\(([^;]+)\);", header))
    files = {"miss_hit.cfg": "enable: false\n"}
    bound, skipped, table, cases, vectors = [], [], [], [], []
    uheader = (ROOT / "capi/include/ricemath_finite_math_uncertain.h").read_text()
    propagated = set(re.findall(r"int32_t rm_finite_(\w+)_propagate\(", uheader))
    ucases, unames = [], []
    for name in sorted(BASE):
        signature = signatures[name]
        params = [p.strip() for p in signature.split(",")]
        if name not in NO_F32 and signatures[name + "_f32"] != signature.replace(
            "double", "float"
        ).replace("rm_finite_period ", "rm_finite_period_f32 "):
            message = f"incompatible f32 signature: {name}"
            raise ValueError(message)
        if name in SHAPES or any("*" in p for p in params[:-2]) or params[-2] != "double *out":
            lines, entry, wrapper = vector_binding(name, params, len(bound))
            vectors.extend(lines)
            unames.append("    {NULL},")
            table.append(entry)
            files[f"+ricemath/+finitemath/{name}.m"] = wrapper
            bound.append(name)
            continue
        if signatures[name + "_f32"] != signature.replace("double", "float"):
            message = f"incompatible f32 signature: {name}"
            raise ValueError(message)
        lines, entry, wrapper = scalar_binding(name, params, len(bound))
        if name in propagated:
            ucases.extend(uncertain_case(name, params, len(bound)))
            real = [a for t, a in (p.rsplit(" ", 1) for p in params[:-2]) if t == "double"]
            unames.append("    {" + ", ".join(f'"{a}"' for a in real) + ", NULL},")
        else:
            unames.append("    {NULL},")
        cases.extend(lines)
        table.append(entry)
        files[f"+ricemath/+finitemath/{name}.m"] = wrapper
        bound.append(name)
    for name in (*DATED, *LP_NAMES):
        lines, entry, wrapper = (dated_binding if name in DATED else lp_binding)(name, len(bound))
        vectors.extend(lines)
        unames.append("    {NULL},")
        table.append(entry)
        files[f"+ricemath/+finitemath/{name}.m"] = wrapper
        bound.append(name)
    files["+ricemath/+finitemath/version.m"] = (
        "function result = version()\n% VERSION Return the C library version string.\n"
        "% Usage: result = ricemath.finitemath.version()\n% Inputs: none. Output: version text.\n"
        "% Errors: gateway load errors.\n"
        + COPYRIGHT
        + "    result = ricemath_finitemath_mex('version');\nend\n"
    )
    for name in ("error_kind", "status_name"):
        result = "error kind number" if name == "error_kind" else "status name text"
        files[f"+ricemath/+finitemath/{name}.m"] = (
            f"function [result, err] = {name}(code)\n"
            f"% {name.upper()} Return the C {result}.\n"
            f"% Usage: result = ricemath.finitemath.{name}(code)\n"
            "% Input: one signed 32-bit status code; no singleton expansion.\n"
            "% Errors: invalid_input for a noninteger or out-of-range scalar.\n"
            + COPYRIGHT
            + f"    [result, err] = ricemath_finitemath_call(nargout, '{name}', {{code}});\nend\n"
        )
    files["ricemath_finitemath_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        "static const struct binding bindings[] = {\n" + "\n".join(table) + "\n};\n"
        "static int32_t evaluate(size_t function, int single, const double *a,\n"
        "                        double *out, rm_finite_error_detail *detail)\n{\n"
        "    int32_t code = RM_FINITE_UNKNOWN_ERROR;\n    switch (function) {\n"
        + "\n".join(cases)
        + "\n    default: break;\n    }\n    return code;\n}\n"
    )
    files["ricemath_finitemath_mex_table.h"] += (
        "static mxArray *evaluate_vector(size_t function, int single,\n"
        "                                const mxArray **inputs, mxArray **error)\n{\n"
        "    switch (function) {\n" + "\n".join(vectors) + "\n    default: return NULL;\n    }\n}\n"
    )
    files["ricemath_finitemath_mex_table.h"] += (
        "static const char *const uncertain_names[][8] = {\n" + "\n".join(unames) + "\n};\n"
        "static int32_t evaluate_uncertain(size_t function, int single, const double *v,\n"
        "                                  const double *s, const double *ints, double *ov,\n"
        "                                  double *os, int32_t *note, double *grad,\n"
        "                                  rm_finite_error_detail *detail)\n{\n"
        "    int32_t code = RM_FINITE_UNKNOWN_ERROR;\n    switch (function) {\n"
        + "\n".join(ucases)
        + "\n    default: break;\n    }\n    return code;\n}\n"
    )
    return files, bound, skipped


def main() -> None:
    """Write generated files, check drift, or list bound/skipped names."""
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    for flag in ("check", "list", "list-skipped"):
        mode.add_argument("--" + flag, action="store_true")
    options = parser.parse_args()
    files, bound, skipped = generate()
    if options.list or options.list_skipped:
        names = (
            skipped if options.list_skipped else [*bound, "version", "error_kind", "status_name"]
        )
        if names:
            print("\n".join(names))
        return
    stale = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()} - files.keys()
    failed = False
    for name in sorted(files.keys() | stale):
        path = DEST / name
        old = path.read_text() if path.exists() else ""
        new = files.get(name, "")
        if options.check:
            if old != new or name in stale or not path.exists():
                print(
                    "".join(
                        difflib.unified_diff(
                            old.splitlines(keepends=True),
                            new.splitlines(keepends=True),
                            fromfile=str(path),
                            tofile="generated/" + name,
                        )
                    )
                )
                print(f"generated file differs: {name}")
                failed = True
        elif name in stale:
            path.unlink()
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(new)
    raise SystemExit(int(failed))


if __name__ == "__main__":
    main()
