"""Generate JavaScript number forms, declarations and index example tests."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from gen_c_number_forms import rows, scalar_params
from tools.gen_number_forms import items_of, number, split_top

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
JS = ROOT / "wasm/js/finite-math.js"
DTS = ROOT / "wasm/js/finite-math.d.ts"
PAGE = ROOT / "wasm/js/README.md"
BEGIN = "// @generated number forms begin"
END = "// @generated number forms end"


def camel(name: str) -> str:
    """Keep the binding's camel-case naming convention."""
    return re.sub(r"_([a-z0-9])", lambda m: m[1].upper(), name)


def replace(text: str, block: str, anchor: str) -> str:
    """Replace our generated region, or insert it before its stable anchor."""
    pattern = re.compile(re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n", re.DOTALL)
    block = BEGIN + "\n" + block + END + "\n"
    return (
        pattern.sub(lambda _: block, text)
        if BEGIN in text
        else text.replace(anchor, block + anchor, 1)
    )


def example_row(row: dict[str, str], params: list[tuple[str, str]]) -> str:
    """Translate one indexed scalar example to JavaScript inputs."""
    member = camel(row["function"])
    values, ratios, integers = [], [], []
    for (kind, _), example in zip(params, split_top(row["example"]), strict=True):
        if "When::" in example:
            value = "1" if "Begin" in example else "0"
            values.append(value)
            ratios.append(value)
            integers.append(value)
        else:
            exact = number(example)
            if exact is None:
                raise ValueError(example)
            values.append(repr(float(exact)) if kind == "double" else str(exact.numerator))
            ratios.append(
                f"{{num: {exact.numerator}n, den: {exact.denominator}n}}"
                if kind == "double"
                else values[-1]
            )
            integers.append(f"{exact.numerator}n" if kind == "double" else values[-1])
    args = ", ".join(values)
    return f'  ["{member}", [{args}], [{", ".join(ratios)}], [{", ".join(integers)}]],'


def js_value(text: str) -> str:
    """Translate an indexed example expression without evaluating Rust code."""
    text = text.strip()
    if text.startswith("&["):
        return "[" + ", ".join(js_value(v) for v in items_of(text)) + "]"
    if text.startswith("&Bond {"):
        fields = split_top(text.removeprefix("&Bond {").removesuffix("}"))
        return (
            "{"
            + ", ".join(
                camel(key.strip()) + ": " + js_value(value)
                for key, value in (field.split(":", 1) for field in fields)
            )
            + "}"
        )
    if text.startswith("("):
        return "[" + ", ".join(js_value(v) for v in split_top(text[1:-1])) + "]"
    exact = number(text)
    if exact is None:
        raise ValueError(text)
    return repr(float(exact))


def shape_examples() -> str:
    """Use index examples for arrays and records supported by the binding."""
    cases = []
    records = {
        "loan_summary": [
            "principal",
            "ratePercentPerYear",
            "paymentsPerYear",
            "payments",
            "firstPayment",
        ],
        "extra_payment_effect": [
            "principal",
            "ratePercentPerYear",
            "paymentsPerYear",
            "payments",
            "extraPayment",
        ],
    }
    header = (ROOT / "capi/include/ricemath_finite_math.h").read_text(encoding="utf-8")
    for row in rows():
        if (
            not row["example"]
            or row["f32"] == "-"
            or row["module"] == "batch"
            or scalar_params(row, header)
        ):
            continue
        values = [js_value(v) for v in split_top(row["example"])]
        if row["function"] in records:
            pairs = zip(records[row["function"]], values, strict=True)
            values = ["{" + ", ".join(k + ": " + v for k, v in pairs) + "}"]
        cases.append(f'  ["{camel(row["function"])}", [{", ".join(values)}]],')
    return "\n".join(cases)


def inventory(
    signatures: dict[str, tuple[str, str]], header: str
) -> tuple[list, list, list, list]:
    """Describe supported forms and explicit ABI exclusions."""
    metadata, types, examples, exclusions = [], [], [], []
    for row in rows():
        name = row["function"]
        member = camel(name)
        params = scalar_params(row, header)
        signature = signatures.get(member)
        for col, suffix in (("f32", "F32"), ("ratio", "Ratio"), ("integer", "I64")):
            if row[col] == "-":
                continue
            if signature is None or (suffix != "F32" and not params):
                reason = (
                    (
                        "The binding has no per-lane output-error buffer for batch calls."
                        if row["module"] == "batch"
                        else (
                            "Date inputs use xnpvF32 with UTC conversion; "
                            "there is no separate date-array entry."
                        )
                    )
                    if not signature
                    else (
                        "The present ABI carries arrays or records in floating-point buffers; "
                        "it has no exact-part input buffer for this shape."
                    )
                )
                exclusions.append(f"| {name} | {suffix} | {reason} |")
                continue
            real = [i for i, (kind, _) in enumerate(params) if kind == "double"]
            metadata.append([member, suffix, real])
            arguments, result = signature
            if suffix != "F32":
                pieces = arguments.split(", ")
                pieces = [
                    p.replace(": number", ": RatioInput" if suffix == "Ratio" else ": bigint")
                    if i in real
                    else p
                    for i, p in enumerate(pieces)
                ]
                arguments = ", ".join(pieces)
            types.append(f"  {member}{suffix}({arguments}): {result};")
        if params and signature:
            examples.append(example_row(row, params))
    return metadata, types, examples, exclusions


def render() -> dict[Path, str]:
    """Generate only indexed forms supported by the present ABI."""
    declarations = DTS.read_text(encoding="utf-8")
    plain = re.sub(re.escape(BEGIN) + r".*?" + re.escape(END), "", declarations, flags=re.DOTALL)
    signatures = {}
    for match in re.finditer(r"^  (\w+)\(([^\n]*)\): ([^;]+);$", plain, re.MULTILINE):
        if match[3] != "MeasuredResult":
            signatures.setdefault(match[1], (match[2], match[3]))
    header = (ROOT / "capi/include/ricemath_finite_math.h").read_text(encoding="utf-8")
    metadata, types, examples, exclusions = inventory(signatures, header)
    runtime = (HERE / "number_forms.js.in").read_text(encoding="utf-8")
    encoded = "[\n" + ",\n".join("    " + json.dumps(row) for row in metadata) + "\n  ]"
    runtime = runtime.replace("METADATA", encoded)
    source = replace(
        JS.read_text(encoding="utf-8"), runtime, "  return { version, exports, functionNames,"
    )
    source = re.sub(
        r"f64: functions\(exports\.rm_finite_wasm_call,[^\n]+\n"
        r"    f32: functions\(exports\.rm_finite_wasm_call_f32,[^\n]+",
        "f64, f32 };",
        source,
    )
    marker = "// @generated number-form regions by tools/wasm/gen_number_forms.py.\n"
    if not source.startswith(marker):
        source = marker + source
    if not declarations.startswith(marker):
        declarations = marker + declarations
    types.insert(0, "")
    declarations = replace(declarations, "\n".join(types) + "\n", "  call(name: string")
    if "export type RatioInput" not in declarations:
        declarations = declarations.replace(
            "export type When",
            "export type RatioInput = bigint | { num: bigint; den: bigint };\nexport type When",
        )
    tests = (HERE / "number_forms.mjs.in").read_text(encoding="utf-8")
    tests = tests.replace("EXAMPLES", "\n".join(examples))
    tests = tests.replace("SHAPES", shape_examples())
    page = PAGE.read_text(encoding="utf-8")
    page_begin, page_end = (
        "<!-- number forms exclusions begin -->",
        "<!-- number forms exclusions end -->",
    )
    table = (
        page_begin
        + "\n| Core function | Form | Reason |\n| --- | --- | --- |\n"
        + "\n".join(exclusions)
        + "\n"
        + page_end
    )
    if page_begin in page:
        page = re.sub(
            re.escape(page_begin) + r".*?" + re.escape(page_end),
            lambda _: table,
            page,
            flags=re.DOTALL,
        )
    else:
        page = page.replace("## Accuracy", table + "\n\n## Accuracy")
    return {
        JS: source,
        DTS: declarations,
        ROOT / "wasm/tests/number_forms_generated.mjs": tests,
        PAGE: page,
    }


def main() -> int:
    """Write the generated regions or check that they are current."""
    failed = False
    for path, text in render().items():
        if "--check" in sys.argv:
            if path.read_text(encoding="utf-8") != text:
                print(f"{path.relative_to(ROOT)}: stale wasm number forms")
                failed = True
        else:
            path.write_text(text, encoding="utf-8")
    if not failed:
        print("wasm number forms: index coverage ok")
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
