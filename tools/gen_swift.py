"""Write the Swift wrapper files and the function table from the C headers.

Usage: gen_swift.py [--check]
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass, field
from itertools import starmap
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from c_number_forms import REASON, names

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    ROOT / "capi/include/ricemath_finite_math.h",
    ROOT / "capi/include/ricemath_finite_math_uncertain.h",
)
SWIFT_DIR = ROOT / "swift/Sources/RiceMathFiniteMath"
README = ROOT / "swift/README.md"
OMITTED = ROOT / "swift/not-in-this-package.tsv"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- BEGIN GENERATED FUNCTIONS -->"
END = "<!-- END GENERATED FUNCTIONS -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
SCALARS = {
    "double": "Double",
    "float": "Float",
    "uint32_t": "UInt32",
    "int32_t": "Int32",
    "int64_t": "Int64",
    "size_t": "Int",
    "rm_measured": "Measured",
    "rm_measured_f32": "MeasuredF32",
}
MEASURED_OUT = {"rm_measured_out": "MeasuredResult", "rm_measured_out_f32": "MeasuredResultF32"}
STRUCT_RESULTS = {
    "bond_price": ("BondPrice", ("dirty", "accrued", "clean")),
    "bond_duration": ("BondDuration", ("macaulay", "modified", "convexity", "priceChange")),
}
LOANS = (
    "It gives a record of several results; the single functions that it joins are in this package."
)
ROOTS = "It writes a list of roots of unknown length; call xirr for one root."
TWO = "It has two outputs; this release of the Swift package has not."
OMIT_REASONS = {
    "rm_finite_loan_summary": LOANS,
    "rm_finite_loan_compare": LOANS,
    "rm_finite_extra_payment_effect": LOANS,
    "rm_finite_savings_goal": LOANS,
    "rm_finite_lp_solve": "Linear programming is not in this release of the Swift package.",
    "rm_finite_lp_solve_exact": "Linear programming is not in this release of the Swift package.",
    "rm_finite_lp_solve_steps": "It takes a callback; this release of the Swift package has none.",
    "rm_finite_xirr_all": ROOTS,
    "rm_finite_xirr_all_f32": ROOTS,
    "rm_finite_day_count_factor": TWO,
    "rm_finite_day_count_factor_f32": TWO,
}
PROTO = re.compile(
    r"^((?:/\*[^\n]*\*/[ \t]*\n)*)(?:int32_t |const char \*)(rm_finite_\w+)\(([^)]*)\);",
    re.MULTILINE,
)
PARAM = re.compile(r"^(const )?([\w ]+?)\s*(\*?)\s*(\w+)$")


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    const: bool
    ptr: bool

    @property
    def label(self) -> str:
        """Return the Swift name of the parameter."""
        return camel(self.name)


@dataclass
class Proto:
    """One C function."""

    cname: str
    params: list[Param]
    comment: str
    base: str = ""
    swift: str = ""
    f32: bool = False
    kind: str = "plain"
    dims: dict[str, str] = field(default_factory=dict)


def camel(name: str) -> str:
    """Return a snake_case name in lowerCamelCase."""
    head, *rest = name.split("_")
    return head + "".join(x.capitalize() for x in rest)


def parse_param(text: str) -> Param:
    """Return the parameter that a C text declares."""
    match = PARAM.match(text.strip())
    if not match:
        message = f"gen_swift: cannot read the parameter {text!r}"
        raise SystemExit(message)
    return Param(match.group(2).strip(), match.group(4), bool(match.group(1)), bool(match.group(3)))


def classify(proto: Proto) -> None:
    """Set the base name, the Swift name and the kind of a function."""
    name = proto.cname.removeprefix("rm_finite_").removeprefix("math_")
    proto.f32 = "_f32" in name
    base = name.replace("_f32", "")
    proto.kind = "plain"
    if base.endswith("_propagate"):
        proto.kind = "propagate"
    elif proto.cname.startswith("rm_finite_math_") and base.endswith("_u"):
        proto.kind = "measured"
        base = base.removesuffix("_u")
    proto.base = base.removesuffix("_propagate") if proto.kind == "propagate" else base
    proto.swift = camel(base)


def parse_dims(comment: str) -> dict[str, str]:
    """Return the length text of each array name that a comment gives."""
    dims: dict[str, str] = {}
    text = comment.strip().removeprefix("/*").removesuffix("*/").strip()
    for part in text.split(";"):
        names, _, expr = part.partition(":")
        if not expr:
            continue
        expr = expr.strip().rstrip(".")
        if expr.startswith("one "):
            expr = "1"
        found = re.match(r"(\d+) values", expr)
        if found:
            expr = found.group(1)
        if not re.fullmatch(r"[\w*+]+", expr):
            continue
        for item in names.split(","):
            dims[item.strip()] = expr
    return dims


def parse_headers() -> list[Proto]:
    """Return the functions of the C headers in order."""
    protos = []
    for path in HEADERS:
        for match in PROTO.finditer(path.read_text()):
            lines = [x for x in match.group(1).split("\n") if x.strip()]
            params = [] if match.group(3).strip() == "void" else match.group(3).split(", ")
            parsed = [parse_param(p) for p in params]
            proto = Proto(match.group(2), parsed, lines[-1] if lines else "")
            classify(proto)
            proto.dims = parse_dims(proto.comment)
            protos.append(proto)
    return protos


def expr_swift(expr: str) -> str:
    """Return a length text with Swift names."""
    return re.sub(r"[a-z_]+", lambda m: camel(m.group(0)), expr)


def swift_type(ctype: str) -> str:
    """Return the Swift type of a C type name."""
    return SCALARS[ctype]


def shown_type(param: Param) -> str:
    """Return the Swift type of a parameter for the page."""
    if param.name == "when":
        return "When"
    base = swift_type(param.ctype)
    return f"[{base}]" if param.ptr else base


def element(proto: Proto) -> str:
    """Return the Swift number type of a function."""
    return "Float" if proto.f32 else "Double"


def omit_reason(proto: Proto) -> str | None:
    """Return the reason that a function is not wrapped, or None."""
    if proto.cname in names(ROOT):
        return REASON
    if proto.cname in OMIT_REASONS:
        return OMIT_REASONS[proto.cname]
    return None


@dataclass
class Plan:
    """The pieces of one Swift function."""

    sig: list[str] = field(default_factory=list)
    guards: list[str] = field(default_factory=list)
    buffers: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    ret: str = "Void"
    result: str = ""


def length_guard(proto: Proto, label: str, expr: str) -> str:
    """Return the Swift guard of one array length."""
    call = f'FiniteMathError.length("{label}", expected: {expr}, found: {label}.count'
    return f'guard {label}.count == {expr} else {{ throw {call}, function: "{proto.swift}") }}'


def plan_inputs(proto: Proto, plan: Plan) -> None:
    """Add the inputs of a function to its plan."""
    has_count = any(p.name == "count" for p in proto.params)
    first_array = next((p for p in proto.params if p.ptr and p.const), None)
    dims = [p for p in proto.params if p.ctype == "size_t" and p.name != "count" and not p.ptr]
    if dims:
        names = " && ".join(f"{p.label} >= 0" for p in dims)
        plan.guards.append(
            f'guard {names} else {{ throw FiniteMathError.invalid("dimension", '
            f'function: "{proto.swift}") }}'
        )
    for p in proto.params:
        if p.name == "detail" or (p.ptr and not p.const):
            continue
        if p.name == "count":
            continue
        if p.ptr:
            plan.sig.append(f"{p.label}: [{swift_type(p.ctype)}]")
            if has_count and first_array and p is not first_array:
                plan.guards.append(length_guard(proto, p.label, f"{first_array.label}.count"))
            elif not has_count:
                plan.guards.append(length_guard(proto, p.label, expr_swift(proto.dims[p.name])))
        elif p.name == "when":
            plan.sig.append("when: When = .end")
        else:
            plan.sig.append(f"{p.label}: {swift_type(p.ctype)}")


def plain_args(proto: Proto, plan: Plan, outs: dict[str, str]) -> None:
    """Add the call arguments of a plain function."""
    first_array = next((p for p in proto.params if p.ptr and p.const), None)
    for p in proto.params:
        if p.name == "detail":
            plan.args.append("&detail")
        elif p.name == "count" and first_array:
            plan.args.append(f"{first_array.label}.count")
        elif p.ptr and not p.const:
            plan.args.append(outs.get(p.name, f"&{p.label}"))
        elif p.name == "when":
            plan.args.append("when.rawValue")
        elif p.ctype.startswith("rm_measured"):
            plan.args.append(f"{p.label}.c")
        else:
            plan.args.append(p.label)


def plan_outputs(proto: Proto, plan: Plan) -> dict[str, str]:
    """Add the buffers and the result of a plain function. Return the output arguments."""
    outs = [p for p in proto.params if p.ptr and not p.const and p.name != "detail"]
    args: dict[str, str] = {}
    for p in outs:
        if p.name == "work":
            expr = expr_swift(proto.dims["work"])
            plan.buffers.append(f"var work = [{swift_type(p.ctype)}](repeating: 0, count: {expr})")
            args["work"] = "&work"
    main = [p for p in outs if p.name != "work"]
    if len(main) == 2 and main[0].name == "out_value":
        plan.buffers.extend(
            (f"var outValue: {element(proto)} = 0", f"var outStdDev: {element(proto)} = 0")
        )
        args.update({"out_value": "&outValue", "out_std_dev": "&outStdDev"})
        plan.ret = "Measured" if not proto.f32 else "MeasuredF32"
        plan.result = f"{plan.ret}(value: outValue, stdDev: outStdDev)"
        return args
    out = main[0]
    args[out.name] = "&out"
    if out.ctype in MEASURED_OUT:
        plan.buffers.append(f"var out = {out.ctype}()")
        plan.ret = MEASURED_OUT[out.ctype]
        plan.result = f"{plan.ret}(value: out.value, stdDev: out.std_dev, note: out.note)"
        return args
    plan_out_value(proto, plan, out)
    return args


def plan_out_value(proto: Proto, plan: Plan, out: Param) -> None:
    """Add the buffer and the result for a scalar, array or record output."""
    swift = SCALARS.get(out.ctype, "Double")
    expr = expr_swift(proto.dims.get(out.name, "1"))
    if proto.base == "schedule":
        rec = "PeriodF32" if proto.f32 else "Period"
        crec = "rm_finite_period_f32" if proto.f32 else "rm_finite_period"
        plan.buffers.append(f"var out = [{crec}](repeating: {crec}(), count: Int(nper))")
        plan.ret = f"[{rec}]"
        plan.result = f"out.map {{ {rec}($0) }}"
    elif proto.base in STRUCT_RESULTS:
        struct, fields = STRUCT_RESULTS[proto.base]
        plan.buffers.append(f"var out = [{swift}](repeating: 0, count: {expr})")
        plan.ret = f"{struct}<{swift}>"
        items = ", ".join(f"{f}: out[{i}]" for i, f in enumerate(fields))
        plan.result = f"{plan.ret}({items})"
    elif expr == "1":
        plan.buffers.append(f"var out: {swift} = 0")
        if "true" in proto.comment or "leap" in proto.comment:
            plan.ret, plan.result = "Bool", "out != 0"
        else:
            plan.ret, plan.result = swift, "out"
    else:
        plan.buffers.append(f"var out = [{swift}](repeating: 0, count: {expr})")
        plan.ret, plan.result = f"[{swift}]", "out"


def plan_propagate(proto: Proto, plan: Plan) -> None:
    """Fill the plan of a function with a correlated propagation."""
    num = element(proto)
    plan.sig += [f"values: [{num}]", f"stdDevs: [{num}]", f"corr: [{num}]? = nil"]
    plan.guards.extend(
        (
            length_guard(proto, "stdDevs", "values.count"),
            (
                "if let corr, corr.count != values.count * values.count { throw "
                'FiniteMathError.length("corr", expected: values.count * values.count, '
                f'found: corr.count, function: "{proto.swift}") }}'
            ),
        )
    )
    plan.args += ["values", "stdDevs", "corr"]
    for p in proto.params[3:]:
        if p.name == "detail":
            plan.args.append("&detail")
        elif p.ptr:
            plan.args.append({"out_value": "&v", "out_std_dev": "&s"}.get(p.name, "&" + p.name))
        elif p.name == "when":
            plan.sig.append("when: When = .end")
            plan.args.append("when.rawValue")
        else:
            plan.sig.append(f"{p.label}: UInt32")
            plan.args.append(p.label)
    plan.args = [a.replace("&out_note", "&note").replace("&out_grad", "&grad") for a in plan.args]
    plan.buffers += [f"var v: {num} = 0", f"var s: {num} = 0", "var note: Int32 = 0"]
    plan.buffers.append(f"var grad = [{num}](repeating: 0, count: values.count)")
    plan.ret = "PropagatedF32" if proto.f32 else "Propagated"
    plan.result = f"{plan.ret}(value: v, stdDev: s, note: note, gradient: grad)"


def plan_of(proto: Proto) -> Plan:
    """Return the plan of one function."""
    plan = Plan()
    if proto.kind == "propagate":
        plan_propagate(proto, plan)
        return plan
    plan_inputs(proto, plan)
    outs = plan_outputs(proto, plan)
    plain_args(proto, plan, outs)
    return plan


def swift_function(proto: Proto, words: dict[str, str]) -> str:
    """Return the Swift source of one wrapper function."""
    plan = plan_of(proto)
    para = words.get(norm(proto.base), "").replace("\n", " ")
    doc = [f"    /// {para}" if para else f"    /// Calls the C function `{proto.cname}`."]
    doc += ["    ///", f"    /// C function: `{proto.cname}`."]
    sig = ", ".join(plan.sig)
    if proto.f32 and proto.kind == "plain":
        doc.append("    @_disfavoredOverload")
    head = f"    public static func {proto.swift}({sig}) throws -> {plan.ret} {{"
    body = [f"        {x}" for x in plan.guards + plan.buffers]
    body.append("        var detail = rm_finite_error_detail()")
    call = f"        let status = {proto.cname}({', '.join(plan.args)})"
    body += [call, "        if status != 0 {"]
    fail = f'FiniteMathError(status: status, detail: detail, function: "{proto.swift}")'
    body.extend((f"            throw {fail}", "        }"))
    if plan.result:
        body.append(f"        return {plan.result}")
    return "\n".join([*doc, head, *body, "    }", ""])


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def plain_words() -> dict[str, str]:
    """Return the In plain words paragraph of each function in functions.md."""
    out: dict[str, str] = {}
    for key, body in sections().items():
        para = re.search(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        if para:
            out[key] = para.group(1).strip()
    return out


def sections() -> dict[str, str]:
    """Return the text of each ### section of functions.md."""
    text = FUNCTIONS_PAGE.read_text()
    pattern = r"^###\s+`?([A-Za-z0-9_]+)`?[^\n]*\n(.*?)(?=^#{1,3}\s|\Z)"
    return {
        norm(m.group(1)): m.group(2) for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL)
    }


def swift_file(protos: list[Proto], words: dict[str, str], title: str) -> str:
    """Return the text of one generated Swift file."""
    body = "\n".join(swift_function(p, words) for p in protos)
    head = f"{BANNER}// {title}\n\nimport CRiceMathFiniteMath\n\n"
    return f"{head}extension FiniteMath {{\n{body}}}\n"


def clean_cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return re.sub(r"\s+", " ", text.replace("|", "/")).strip()


def input_units(base: str) -> dict[str, str]:
    """Return the input bullets of a function in functions.md, by input name."""
    text = sections().get(norm(base), "")
    block = re.search(r"\*\*Inputs:\*\*\s*\n(.*?)(?:\n\n\*\*|\Z)", text, re.DOTALL)
    if not block:
        return {}
    return dict(re.findall(r"^- `(\w+)`: (.+)$", block.group(1), re.MULTILINE))


def result_text(base: str) -> str:
    """Return the Result line of a function in functions.md."""
    match = re.search(r"\*\*Result:\*\*\s*(.+)", sections().get(norm(base), ""))
    text = clean_cell(match.group(1)) if match else "A number."
    text = re.sub(r"(is|are) written to `out`", r"\1 the result", text)
    if "`Schedule`" in text:
        text = (
            "A list of `Period` values, one for each payment. A `Period` has `number`, "
            "`payment`, `interest`, `principal` and `balance`, in your currency."
        )
    return text


def kind_label(proto: Proto) -> str:
    """Return the form name of a function for the table."""
    if proto.kind == "propagate":
        return f"`{proto.swift}` " + ("Float" if proto.f32 else "Double") + " with std dev"
    if proto.kind == "measured":
        return "Measured " + ("Float" if proto.f32 else "Double")
    if proto.cname.endswith(("_u", "_u_f32")):
        return f"`{proto.swift}` with std dev"
    return "Float" if proto.f32 else "Double"


def table_row(base: str, group: list[Proto]) -> str:
    """Return the table line of one function."""
    first = next((p for p in group if not p.f32 and p.kind == "plain"), group[0])
    units = input_units(base)
    parts = []
    for p in first.params:
        if p.name == "detail" or (p.ptr and not p.const) or p.name == "count":
            continue
        unit = units.get(p.name, "a whole number" if p.ctype != "double" else "a number")
        unit = unit.replace("`When::End` or `When::Begin`", "`.end` or `.begin`")
        parts.append(f"`{p.label}`: {shown_type(p)} ({clean_cell(unit)})")
    forms = "; ".join(dict.fromkeys(kind_label(p) for p in group))
    inputs = "; ".join(parts) or "none"
    return f"| `{base}` | {inputs} | {result_text(base)} | {forms} |"


def omitted_row(base: str, reason: str) -> str:
    """Return the table line of a function that the package does not have."""
    return f"| `{base}` | none | none | Not in this package: {clean_cell(reason)} |"


def signature_line(proto: Proto) -> str:
    """Return the Swift call text of a function."""
    plan = plan_of(proto)
    labels = ":".join(s.split(":")[0] for s in plan.sig)
    return f"FiniteMath.{proto.swift}({labels + ':' if labels else ''})"


def page_block(wrapped: list[Proto], omitted: list[tuple[Proto, str]]) -> str:
    """Return the generated block of the page."""
    groups: dict[str, list[Proto]] = {}
    for proto in wrapped:
        groups.setdefault(proto.base, []).append(proto)
    words = plain_words()
    head = "| Function | Inputs, with units | Result, with unit | Forms |\n|---|---|---|---|\n"
    rows = list(starmap(table_row, groups.items()))
    seen = {norm(p.base) for p, _ in omitted}
    rows += [omitted_row(p.base, r) for p, r in omitted if p.base not in groups and not p.f32]
    out = [f"{BEGIN}\n\n## Function table\n\n{head}" + "\n".join(rows) + "\n"]
    for base, group in groups.items():
        if norm(base) in words:
            call = signature_line(group[0])
            para = words[norm(base)]
            out.append(f"### {base}\n\n**In plain words:** {para}\n\n**Swift:** `{call}`\n")
    for proto, reason in omitted:
        if norm(proto.base) in words and not proto.f32:
            out.append(
                f"### {proto.base}\n\n**In plain words:** {words[norm(proto.base)]}\n\n"
                f"This function is not in this package. {reason}\n"
            )
    have = {norm(b) for b in groups} | seen
    missing = [k for k in sections() if k not in have]
    names = ", ".join(f"`{n}`" for n in all_names() if norm(n) in missing)
    out.append(f"Not in this language: {names}.\n")
    return "\n".join(out) + f"\n{END}"


def all_names() -> list[str]:
    """Return the ### names of functions.md."""
    return re.findall(r"^###\s+`?([a-z][a-z0-9_]*)`?\s*$", FUNCTIONS_PAGE.read_text(), re.MULTILINE)


def render() -> dict[Path, str]:
    """Return the text of each generated file."""
    protos = parse_headers()
    wrapped, omitted = [], []
    for proto in protos:
        reason = omit_reason(proto)
        if reason:
            omitted.append((proto, reason))
        elif proto.cname in HAND_WRITTEN:
            continue
        else:
            wrapped.append(proto)
    words = plain_words()
    plain = [p for p in wrapped if p.kind == "plain"]
    other = [p for p in wrapped if p.kind != "plain"]
    files = {
        SWIFT_DIR / "FiniteMathCalls.swift": swift_file(plain, words, "Plain calls."),
        SWIFT_DIR / "FiniteMathUncertain.swift": swift_file(other, words, "Calls with a std dev."),
        OMITTED: "".join(f"{p.cname}\t{r}\n" for p, r in omitted),
    }
    text = README.read_text()
    pattern = re.compile(re.escape(BEGIN) + ".*?" + re.escape(END), re.DOTALL)
    if not pattern.search(text):
        message = f"{README}: the markers {BEGIN} and {END} are missing"
        raise SystemExit(message)
    files[README] = pattern.sub(lambda _: page_block(wrapped, omitted), text)
    return files


HAND_WRITTEN = frozenset(
    {
        "rm_finite_error_kind",
        "rm_finite_error_kind_name",
        "rm_finite_status_name",
        "rm_finite_version",
        "rm_finite_math_note_text",
    }
)


def main() -> int:
    """Write the files, or with --check compare them."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    bad = 0
    for path, text in render().items():
        current = path.read_text() if path.exists() else None
        if args.check and current != text:
            sys.stdout.write(f"gen_swift: {path.relative_to(ROOT)} is not up to date\n")
            bad = 1
        elif not args.check and current != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main())
