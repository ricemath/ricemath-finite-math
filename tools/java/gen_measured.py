"""Writes the measured overloads and the Propagate methods of the Java binding.

It replaces the block between the two GENERATED markers at the end of
java/src/main/java/com/ricemath/finitemath/FiniteMath.java. Run it again after a change of
the table below; do not edit the block by hand. Standard library only.
"""

from itertools import starmap
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
TARGET = ROOT / "java/src/main/java/com/ricemath/finitemath/FiniteMath.java"
BEGIN = "    // BEGIN GENERATED MEASURED (tools/java/gen_measured.py)"
END = "    // END GENERATED MEASURED"

# Java name, parameters in plain order: R real, L integer selector, W when.
FUNCTIONS = [
    ("fv", "R rate R nper R pmt R pv W when"),
    ("pv", "R rate R nper R pmt R fv W when"),
    ("pmt", "R rate R nper R pv R fv W when"),
    ("nper", "R rate R pmt R pv R fv W when"),
    ("rate", "R nper R pmt R pv R fv W when"),
    ("ipmt", "R rate L per R nper R pv R fv W when"),
    ("ppmt", "R rate L per R nper R pv R fv W when"),
    ("simpleInterest", "R principal R rate R time"),
    ("compoundAmount", "R principal R annualRate L periodsPerYear R years"),
    ("continuousAmount", "R principal R annualRate R years"),
    ("effectiveRate", "R nominalRate L periodsPerYear"),
    ("nominalRate", "R effectiveRate L periodsPerYear"),
    ("timeToMultiple", "R rate R multiple"),
    ("annuityPv", "R rate R nper R payment W when"),
    ("annuityFv", "R rate R nper R payment W when"),
    ("growingAnnuityPv", "R rate R growth R nper R payment"),
    ("perpetuity", "R rate R payment W when"),
    ("growingPerpetuity", "R rate R growth R payment"),
    ("sinkingFundPayment", "R rate R nper R futureValue W when"),
    ("straightLine", "R cost R salvage L life"),
    ("decliningBalance", "R cost R salvage L life L period"),
    ("doubleDecliningBalance", "R cost R salvage L life L period"),
    ("sumOfYearsDigits", "R cost R salvage L life L period"),
    ("balanceAfter", "R rate L nper R principal L k"),
    ("totalInterest", "R rate L nper R principal"),
    ("totalPaid", "R rate L nper R principal"),
]

KINDS = {"R": "Measured ", "L": "long ", "W": "When "}


def snake(name: str) -> str:
    """Turn a Java method name into the C name."""
    return re.sub(r"(?<!^)([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def parse(spec: str) -> list[tuple[str, str]]:
    """Split a parameter spec into (kind, name) pairs."""
    items = spec.split()
    return list(zip(items[0::2], items[1::2], strict=True))


def emit(name: str, spec: str) -> str:
    """Write the two methods of one function."""
    params = parse(spec)
    reals = [n for t, n in params if t == "R"]
    ints = [n for t, n in params if t == "L"]
    has_when = any(t == "W" for t, _ in params)
    c_name = snake(name)
    names = "new String[] {" + ", ".join(f'"{n}"' for n in reals) + "}"
    tail = [f'Native.u32("{n}", {n})' for n in ints]
    if has_when:
        tail.append("when.value")
    tail_text = "new int[] {" + ", ".join(tail) + "}"
    plain_decl = ", ".join(KINDS[t] + n for t, n in params)
    prop_decl = "double[] value, double[] stdDev, double[] corr" + "".join(
        ", " + KINDS[t] + n for t, n in params if t != "R"
    )
    meas_args = ", ".join(reals)
    real_docs = "".join(f"     * @param {n} measured input {n}\n" for n in reals)
    other_docs = ""
    for t, n in params:
        if t != "R":
            text = "the exact selector, not measured" if t == "L" else "when the payment is made"
            other_docs += f"     * @param {n} {text}\n"
    guard = "when" if has_when else reals[0]
    extra = "".join(", " + n for t, n in params if t != "R")
    check = '        Objects.requireNonNull(when, "when");\n' if has_when else ""
    plain_order = ", ".join(reals)
    return f"""
    /**
     * Measured form of {{@link #{name}}}: each real input is a {{@link Measured}}, in plain order.
     * Use {{@link Measured#exact(double)}} for an exact input.
     *
{real_docs}{other_docs}     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult {name}({plain_decl}) {{
        Objects.requireNonNull({guard}, "{guard}");
        double[] v = Propagation.values({meas_args});
        return {name}Propagate(v, Propagation.stdDevs({meas_args}), null{extra});
    }}

    /**
     * Propagates uncertainty of {{@link #{name}}} through {{@code rm_finite_{c_name}_propagate}}.
     *
     * @param value the real input values, in the plain order ({plain_order})
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {{@code null}} for the identity
{other_docs}     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult {name}Propagate({prop_decl}) {{
{check}        return Propagation.run(
                "{name}", "{c_name}", {names},
                value, stdDev, corr, {tail_text});
    }}
"""


def main() -> None:
    """Splice the generated block into FiniteMath.java."""
    text = TARGET.read_text()
    block = BEGIN + "\n" + "".join(starmap(emit, FUNCTIONS)) + END + "\n"
    if BEGIN in text:
        head, rest = text.split(BEGIN, 1)
        tail = rest.split(END + "\n", 1)[1]
        text = head + block + tail
    else:
        idx = text.rstrip().rfind("}")
        text = text[:idx] + block + "}\n"
    TARGET.write_text(text)


if __name__ == "__main__":
    main()
