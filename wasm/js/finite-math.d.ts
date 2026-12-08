export declare const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; LENGTH_MISMATCH: 2; SINGULAR: 3; NO_VALUE: 4;
  NO_SOLUTION: 5; NULL_POINTER: 6; PANIC: 7; UNKNOWN_ERROR: 8; BAD_CALL: 100;
}>;
export declare class FiniteMathError extends Error {
  name: "FiniteMathError";
  status: number;
  code: string;
  input: string;
  reason: string;
  expected: number;
  found: number;
  constructor(status: number, code: string, input?: string, reason?: string, expected?: number, found?: number);
}
export type When = "end" | "begin" | 0 | 1;
export interface Period {
  number: number;
  payment: number;
  interest: number;
  principal: number;
  balance: number;
}
export interface Functions {
  call(name: string, args: ArrayLike<number>, when?: When): Float64Array;
  fv(rate: number, nper: number, pmt: number, pv: number, when?: When): number;
  pv(rate: number, nper: number, pmt: number, fv: number, when?: When): number;
  pmt(rate: number, nper: number, pv: number, fv: number, when?: When): number;
  nper(rate: number, pmt: number, pv: number, fv: number, when?: When): number;
  rate(nper: number, pmt: number, pv: number, fv: number, when?: When): number;
  ipmt(rate: number, per: number, nper: number, pv: number, fv: number, when?: When): number;
  ppmt(rate: number, per: number, nper: number, pv: number, fv: number, when?: When): number;
  npv(rate: number, values: ArrayLike<number>): number;
  irr(values: ArrayLike<number>): number;
  mirr(values: ArrayLike<number>, financeRate: number, reinvestRate: number): number;
  simpleInterest(principal: number, rate: number, time: number): number;
  compoundAmount(principal: number, annualRate: number, periodsPerYear: number, years: number): number;
  continuousAmount(principal: number, annualRate: number, years: number): number;
  effectiveRate(nominalRate: number, periodsPerYear: number): number;
  nominalRate(effectiveRate: number, periodsPerYear: number): number;
  timeToMultiple(rate: number, multiple: number): number;
  annuityPv(rate: number, nper: number, payment: number, when?: When): number;
  annuityFv(rate: number, nper: number, payment: number, when?: When): number;
  growingAnnuityPv(rate: number, growth: number, nper: number, payment: number): number;
  perpetuity(rate: number, payment: number, when?: When): number;
  growingPerpetuity(rate: number, growth: number, payment: number): number;
  sinkingFundPayment(rate: number, nper: number, futureValue: number, when?: When): number;
  balanceAfter(rate: number, nper: number, principal: number, k: number): number;
  totalInterest(rate: number, nper: number, principal: number): number;
  totalPaid(rate: number, nper: number, principal: number): number;
  straightLine(cost: number, salvage: number, life: number): number;
  decliningBalance(cost: number, salvage: number, life: number, period: number): number;
  doubleDecliningBalance(cost: number, salvage: number, life: number, period: number): number;
  sumOfYearsDigits(cost: number, salvage: number, life: number, period: number): number;
  determinant(n: number, a: ArrayLike<number>): number;
  add(rows: number, cols: number, a: ArrayLike<number>, b: ArrayLike<number>): Float64Array;
  multiply(m: number, k: number, p: number, a: ArrayLike<number>, b: ArrayLike<number>): Float64Array;
  power(n: number, a: ArrayLike<number>, e: number): Float64Array;
  solve(n: number, a: ArrayLike<number>, b: ArrayLike<number>): Float64Array;
  inverse(n: number, a: ArrayLike<number>): Float64Array;
  distributionAfter(n: number, p: ArrayLike<number>, start: ArrayLike<number>, steps: number): Float64Array;
  stationaryDistribution(n: number, p: ArrayLike<number>): Float64Array;
  fundamentalMatrix(t: number, q: ArrayLike<number>): Float64Array;
  expectedSteps(t: number, q: ArrayLike<number>): Float64Array;
  absorptionProbabilities(t: number, a: number, q: ArrayLike<number>, r: ArrayLike<number>): Float64Array;
  isRowStochastic(n: number, p: ArrayLike<number>, tol: number): boolean;
  schedule(rate: number, nper: number, principal: number): Period[];
}
export interface FiniteMath {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: ReadonlyArray<string>;
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads finite-math.wasm packaged next to finite-math.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<FiniteMath>;
