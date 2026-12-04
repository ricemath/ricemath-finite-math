import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { FiniteMathError, load, STATUS } from "../../wasm/js/finite-math.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { balance_after, schedule, total_interest, total_paid } from "../src/functions.ts";

await test("Given no engine, when engine is read, then it throws", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine/i);
});
const path = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(path, "RICEMATH_FINITE_MATH_WASM must name the wasm module");
const wasm = await load(await readFile(path));
setEngine(wasm);

await test("Given f64, when amortization functions run, then every result has equal bits", (): void => {
  for (const rate of [0, 0.005, -0.01, 1e-12]) {
    for (const principal of [1000, 0, -1000]) {
      const nper = 12;
      assert.deepEqual(
        schedule(rate, nper, principal),
        wasm.f64
          .schedule(rate, nper, principal)
          .map((p): number[] => [p.number, p.payment, p.interest, p.principal, p.balance]),
      );
      for (const k of [0, 1, nper]) {
        assert.ok(
          Object.is(
            balance_after(rate, nper, principal, k),
            wasm.f64.balanceAfter(rate, nper, principal, k),
          ),
        );
      }
      assert.ok(
        Object.is(
          total_interest(rate, nper, principal),
          wasm.f64.totalInterest(rate, nper, principal),
        ),
      );
      assert.ok(
        Object.is(total_paid(rate, nper, principal), wasm.f64.totalPaid(rate, nper, principal)),
      );
    }
  }
});

await test("Given invalid inputs, when dispatched, then NUM names the input", (): void => {
  for (const run of [
    (): unknown => schedule(-1, 12, 1000),
    (): unknown => total_paid(0, 1.5, 1000),
    (): unknown => total_interest(0, 0, 1000),
    (): unknown => balance_after(0, 12, 1000, 13),
    (): unknown => balance_after(0, 12, 1000, Infinity),
    (): unknown => total_paid(0, 4294967296, 1000),
    (): unknown => schedule(0, NaN, 1000),
    (): unknown => balance_after(0, 12, 1000, -1),
  ]) {
    assert.throws(
      run,
      (error: unknown): boolean =>
        error instanceof Error &&
        "code" in error &&
        error.code === "#NUM!" &&
        /rate|nper|k/.test(error.message),
    );
  }
});

await test("Given module faults, when called, then numeric and other errors map correctly", (): void => {
  for (const status of [
    STATUS.INVALID_INPUT,
    STATUS.NO_VALUE,
    STATUS.SINGULAR,
    STATUS.NO_SOLUTION,
    STATUS.BAD_CALL,
  ]) {
    const fault = new FiniteMathError(status, "fault", "principal", "test reason");
    assert.throws(
      (): void => {
        call((): never => {
          throw fault;
        });
      },
      (error: unknown): boolean =>
        error instanceof Error &&
        "code" in error &&
        error.code ===
          (([STATUS.INVALID_INPUT, STATUS.NO_VALUE] as number[]).includes(status)
            ? "#NUM!"
            : "#VALUE!") &&
        error.message.includes("principal"),
    );
  }
});

await test("Given other exceptions and a factory, when called, then identity and factory are preserved", (): void => {
  const original = new TypeError("unrelated");
  assert.throws(
    (): void => {
      call((): never => {
        throw original;
      });
    },
    (error: unknown): boolean => error === original,
  );
  const custom = new Error("custom Excel error");
  setErrorFactory((code, message): Error => {
    assert.equal(code, "#NUM!");
    assert.match(message, /rate/);
    return custom;
  });
  assert.throws(
    (): void => {
      total_paid(-1, 1, 1000);
    },
    (error: unknown): boolean => error === custom,
  );
});
