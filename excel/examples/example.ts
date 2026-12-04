// Excel rows for docs/excel.md: formula, tab, 12 significant digits or an error cell.
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/finite-math.js";
import { setEngine } from "../src/engine.ts";
import {
  annuity_pv,
  compound_amount,
  determinant,
  fv,
  pmt,
  solve,
  straight_line,
} from "../src/functions.ts";

const modulePath = process.argv[2];
if (modulePath === undefined) throw new Error("usage: example.ts <wasm module>");
setEngine(await load(readFileSync(modulePath)));

function cell(error: unknown): string | undefined {
  if (!(error instanceof Error) || !("code" in error)) return undefined;
  if (error.code !== "#NUM!" && error.code !== "#VALUE!") return undefined;
  return error.message;
}

function show(formula: string, run: () => unknown): void {
  let shown: string;
  try {
    const value = run();
    if (typeof value !== "number") throw new Error(`${formula} did not return a number`);
    shown = value.toPrecision(12);
  } catch (error: unknown) {
    const message = cell(error);
    if (message === undefined) throw error;
    shown = message;
  }
  console.log(`${formula}\t${shown}`);
}

show("=FINITEMATH.PMT(0.005,12,1000,0,0)", (): number => pmt(0.005, 12, 1000, 0, 0));
show("=FINITEMATH.COMPOUND_AMOUNT(1000,0.06,12,2)", (): number =>
  compound_amount(1000, 0.06, 12, 2),
);
show("=FINITEMATH.ANNUITY_PV(0.05,10,100,0)", (): number => annuity_pv(0.05, 10, 100, 0));
show("=FINITEMATH.STRAIGHT_LINE(1000,100,3)", (): number => straight_line(1000, 100, 3));
show("=FINITEMATH.DETERMINANT(2,{4,1;2,3})", (): number =>
  determinant(2, [
    [4, 1],
    [2, 3],
  ]),
);
show("=FINITEMATH.FV(-1,2,3,4,0)", (): number => fv(-1, 2, 3, 4, 0));
show(
  "=FINITEMATH.SOLVE(2,{1,1;1,1},{1;2})",
  (): number[][] =>
    solve(
      2,
      [
        [1, 1],
        [1, 1],
      ],
      [[1], [2]],
    ),
);
