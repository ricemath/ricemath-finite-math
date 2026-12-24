#!/usr/bin/env python3
"""Writes the measured overloads and the Propagate methods of the Java binding.

It replaces the block between the two GENERATED markers at the end of
java/src/main/java/com/ricemath/finitemath/FiniteMath.java. Run it again after a change of
the table below; do not edit the block by hand. Standard library only.
"""
import pathlib
import re

TARGET = pathlib.Path(__file__).resolve().parents[2] / "java/src/main/java/com/ricemath/finitemath/FiniteMath.java"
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


def snake(name):
    return re.sub(r"(?<!^)([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def parse(spec):
    items = spec.split()
    return list(zip(items[0::2], items[1::2]))


def emit(name, spec):
    params = parse(spec)
    reals = [n for t, n in params if t == "R"]
    ints = [n for t, n in params if t == "L"]
    has_when = any(t == "W" for t, _ in params)
    c_name = snake(name)
    names = "new String[] {" + ", ".join('"%s"' % n for n in reals) + "}"
    tail = ["Native.u32(\"%s\", %s)" % (n, n) for n in ints]
    if has_when:
        tail.append("when.value")
    tail_text = "new int[] {" + ", ".join(tail) + "}"
    plain_decl = ", ".join(
        {"R": "Measured ", "L": "long ", "W": "When "}[t] + n for t, n in params)
    prop_decl = "double[] value, double[] stdDev, double[] corr" + "".join(
        ", " + {"L": "long ", "W": "When "}[t] + n for t, n in params if t != "R")
    prop_args = "value, stdDev, corr" + "".join(", " + n for t, n in params if t != "R")
    meas_args = ", ".join(reals)
    real_docs = "".join(
        "     * @param %s measured input %s\n" % (n, n) for n in reals)
    other_docs = "".join(
        "     * @param %s %s\n" % (n, "the exact selector, not measured" if t == "L" else "when the payment is made")
        for t, n in params if t != "R")
    out = []
    out.append("""
    /**
     * Measured form of {@link #%(n)s}: each real input is a {@link Measured} in the plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
%(rd)s%(od)s     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult %(n)s(%(pd)s) {
        Objects.requireNonNull(%(nn)s, "%(nn)s");
        return %(n)sPropagate(Propagation.values(%(ma)s), Propagation.stdDevs(%(ma)s), null%(ta)s);
    }
""" % dict(n=name, rd=real_docs, od=other_docs, pd=plain_decl, ma=meas_args,
           nn=("when" if has_when else reals[0]),
           ta="".join(", " + n for t, n in params if t != "R")))
    out.append("""
    /**
     * Propagates uncertainty of {@link #%(n)s} through the C function {@code rm_finite_%(c)s_propagate}.
     *
     * @param value the real input values, in the plain order (%(names)s)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
%(od)s     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult %(n)sPropagate(%(pp)s) {
%(chk)s        return Propagation.run("%(n)s", "%(c)s", %(nm)s, %(args)s, %(tail)s);
    }
""" % dict(n=name, c=c_name, names=", ".join(reals), od=other_docs, pp=prop_decl,
           chk=("        Objects.requireNonNull(when, \"when\");\n" if has_when else ""),
           nm=names, args="value, stdDev, corr", tail=tail_text))
    return "".join(out)


def main():
    text = TARGET.read_text()
    block = BEGIN + "\n" + "".join(emit(n, s) for n, s in FUNCTIONS) + END + "\n"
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
