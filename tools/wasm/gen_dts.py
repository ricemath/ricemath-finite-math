"""Adds the measured-input overloads to wasm/js/finite-math.d.ts after each plain signature.

The plain signature stays first. A real input accepts `number | Measured`; the integer
selectors and `when` stay exact. Run: python3 tools/wasm/gen_dts.py [--check]
"""

import re
import sys
from pathlib import Path

PATH = Path(__file__).resolve().parents[2] / "wasm/js/finite-math.d.ts"
EXACT = {"per", "periodsPerYear", "life", "period", "k", "when"}
# nper is an integer selector for the amortization functions only.
EXACT_NPER = {"balanceAfter", "totalInterest", "totalPaid"}
SKIP = {
    "call",
    "npv",
    "irr",
    "mirr",
    "determinant",
    "add",
    "multiply",
    "power",
    "solve",
    "inverse",
    "distributionAfter",
    "stationaryDistribution",
    "fundamentalMatrix",
    "expectedSteps",
    "absorptionProbabilities",
    "isRowStochastic",
    "schedule",
    "bondYield",
    "zeroCouponPrice",
    "zeroCouponYield",
    "daysBetween",
    "lpSolve",
    "npvDated",
    "irrDated",
    "xnpv",
    "xnpvWith",
    "xirr",
    "xirrAll",
    "xnpvU",
    "xirrU",
}
TYPES = """/** A measured input: a value and its standard deviation. */
export interface Measured {
  value: number;
  stdDev: number;
}
/** The result of a call with at least one measured input. */
export interface MeasuredResult {
  value: number;
  stdDev: number;
  /** Partial derivative of the value for each real input, in call order. */
  gradient: number[];
  /** The input whose 2-standard-deviation interval leaves its range or hits a corner, or null. */
  near_limit: string | null;
  warnings: string[];
  /** Outputs without a usable deviation, with reasons (empty for one-output calls). */
  unavailable: Record<string, string>;
}
"""


def generate(text: str) -> str:
    """Return the declarations with the measured overloads after each plain signature."""
    lines = [x for x in text.split("\n") if not x.endswith("): MeasuredResult;")]
    text = "\n".join(lines)
    start = text.find("/** A measured input:")
    if start >= 0:
        text = text[:start] + text[text.index("export interface Functions {") :]
    text = text.replace("export interface Functions {", TYPES + "export interface Functions {", 1)
    out = []
    for line in text.split("\n"):
        out.append(line)
        m = re.match(r"^  (\w+)\((.*)\): number;$", line)
        if not m or m.group(1) in SKIP or m.group(1).endswith(("F32", "Ratio", "I64")):
            continue
        name, params = m.group(1), m.group(2)
        new = []
        for p in params.split(", "):
            pn, _ = p.split(": ")
            bare = pn.rstrip("?")
            exact = bare in EXACT or (bare == "nper" and name in EXACT_NPER)
            new.append(p if exact else f"{pn}: number | Measured")
        out.append(f"  {name}({', '.join(new)}): MeasuredResult;")
    return "\n".join(out)


def main() -> int:
    """Write the file, or with --check compare it."""
    old = PATH.read_text()
    new = generate(old)
    if "--check" in sys.argv:
        if new != old:
            print("wasm/js/finite-math.d.ts is not up to date; run tools/wasm/gen_dts.py")
            return 1
        return 0
    PATH.write_text(new)
    return 0


if __name__ == "__main__":
    sys.exit(main())
