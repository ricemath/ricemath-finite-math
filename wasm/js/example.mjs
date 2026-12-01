import { readFileSync } from "node:fs";
import { FiniteMathError, load } from "./finite-math.js";

const m = await load(readFileSync(process.argv[2]));
console.log(`pmt: ${m.f64.pmt(0.05 / 12, 360, 200000, 0).toPrecision(15)}`);
console.log(`fv_f32: ${m.f32.fv(0.05 / 12, 120, -100, -100).toPrecision(6)}`);
console.log(`irr: ${m.f64.irr([-100, 39, 59, 55, 20])}`);
for (const period of m.f64.schedule(0.01, 3, 1000)) {
  console.log(`period: ${[
    period.number, period.payment, period.interest, period.principal, period.balance,
  ].map(value => value.toFixed(6)).join(" ")}`);
}
console.log(`stationary_distribution: ${Array.from(
  m.f64.stationaryDistribution(2, [0.9, 0.1, 0.5, 0.5]),
).join(" ")}`);
try {
  m.f64.fv(-1, 12, -100, -100);
  throw new Error("expected an invalid-rate error");
} catch (error) {
  if (!(error instanceof FiniteMathError)) throw error;
  console.log(`fv error: ${error.status} ${error.code} ${error.input}: ${error.reason}`);
}
