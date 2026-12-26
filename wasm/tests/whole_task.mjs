// Whole-task functions through the WebAssembly module: node wasm/tests/whole_task.mjs <module.wasm>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { FiniteMathError, load } from "../js/finite-math.js";

const m = await load(readFileSync(process.argv[2]));
const close = (got, want, tol = 1e-9) => assert.ok(Math.abs(got - want) <= tol * Math.abs(want), `${got} vs ${want}`);

const s = m.f64.loanSummary({ principal: 310000, ratePercentPerYear: 6.4, paymentsPerYear: 12, payments: 360, firstPayment: [2027, 2, 1] });
close(s.payment, 1939.068318709);
close(s.totalInterest, 388064.594735223);
close(s.firstPrincipal, 285.734985376);
assert.deepEqual(s.lastPayment, [2057, 1, 1]);
assert.deepEqual(m.f64.loanSummary({ principal: 18000, ratePercentPerYear: 7.9, paymentsPerYear: 12, payments: 60, firstPayment: new Date(Date.UTC(2027, 0, 31)) }).lastPayment, [2031, 12, 31]);
// same bits as the single functions that the record joins
assert.equal(s.totalInterest, m.f64.totalInterest(0.064 / 12, 360, 310000));

const c = m.f64.loanCompare({
  a: { principal: 200000, ratePercentPerYear: 6.0, paymentsPerYear: 12, payments: 360, fees: 0 },
  b: { principal: 200000, ratePercentPerYear: 5.5, paymentsPerYear: 12, payments: 360, fees: 4000 },
});
close(c.paymentA, 1199.101050306);
close(c.costDifference, -18868.297140145);
assert.equal(c.cheaper, "second");

const e = m.f64.extraPaymentEffect({ principal: 310000, ratePercentPerYear: 6.4, paymentsPerYear: 12, payments: 360, extraPayment: 300 });
assert.equal(e.paymentsAfter, 253);
assert.equal(e.paymentsSaved, 107);
close(e.interestSaved, 133600.3868266, 1e-9);
close(e.lastPaymentAmount, 218.99159398, 1e-7);

const g = m.f64.savingsGoal({ target: 20000, startBalance: 2000, ratePercentPerYear: 3.0, depositsPerYear: 12, deposits: 60, when: "end" });
close(g.deposit, 273.436431953);
close(g.valueOfStart, 2323.233563111);
assert.equal(g.reachedWithoutDeposits, false);
const z = m.f64.savingsGoal({ target: 10000, startBalance: 0, ratePercentPerYear: 0, depositsPerYear: 12, deposits: 40 });
assert.equal(z.deposit, 250);
assert.equal(z.interestEarned, 0);
assert.ok(Math.abs(m.f32.savingsGoal({ target: 20000, startBalance: 2000, ratePercentPerYear: 3, depositsPerYear: 12, deposits: 60 }).deposit - 273.436) < 0.1);

for (const [fn, input, name] of [
  ["loanSummary", { principal: NaN, ratePercentPerYear: 6, paymentsPerYear: 12, payments: 12, firstPayment: [2027, 1, 1] }, "principal"],
  ["loanSummary", { principal: 1000, ratePercentPerYear: 6, paymentsPerYear: 5, payments: 12, firstPayment: [2027, 1, 1] }, "payments_per_year"],
  ["extraPaymentEffect", { principal: 1000, ratePercentPerYear: 6, paymentsPerYear: 12, payments: 12, extraPayment: -1 }, "extra_payment"],
  ["savingsGoal", { target: 1000, startBalance: 0, ratePercentPerYear: Infinity, depositsPerYear: 12, deposits: 12 }, "rate_percent_per_year"],
]) {
  assert.throws(() => m.f64[fn](input), (err) => err instanceof FiniteMathError && err.input === name, `${fn} ${name}`);
}
console.log("whole_task: ok");
