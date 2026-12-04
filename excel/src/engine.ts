import { FiniteMathError, STATUS } from "../../wasm/js/finite-math.js";
import type { FiniteMath } from "../../wasm/js/finite-math.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: FiniteMath | undefined;
let errorFactory: ErrorFactory = (code, message): Error =>
  Object.assign(new Error(`${code}: ${message}`), { code });

export function setEngine(value: FiniteMath): void {
  current = value;
}

export function engine(): FiniteMath {
  if (!current) throw new Error("FiniteMath engine has not been set");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof FiniteMathError)) throw error;
    const numeric = error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE;
    throw errorFactory(numeric ? "#NUM!" : "#VALUE!", error.message);
  }
}

export function integer(name: string, value: number, min: number, max = 4294967295): number {
  if (!Number.isInteger(value) || value < min || value > max) {
    throw new FiniteMathError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      `must be an integer in ${String(min)}..${String(max)}`,
    );
  }
  return value;
}
