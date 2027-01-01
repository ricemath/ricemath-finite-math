// @generated number-form regions by tools/wasm/gen_number_forms.py.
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
export type RatioInput = bigint | { num: bigint; den: bigint };
export type When = "end" | "begin" | 0 | 1;
export interface Period {
  number: number;
  payment: number;
  interest: number;
  principal: number;
  balance: number;
}
/** A date as [year, month, day], year 1 to 9999. */
export type Date3 = readonly [number, number, number];
export type DayCountConvention =
  | "30/360"
  | "30E/360"
  | "Actual/360"
  | "Actual/365"
  | "Actual/364"
  | "Actual/Actual ISDA"
  | "Actual/Actual ICMA";
export interface Bond {
  face: number;
  couponRate: number;
  frequency: number;
  periods: number;
  redemption: number;
  nextCouponFraction: number;
}
export interface BondPrice {
  dirty: number;
  accrued: number;
  clean: number;
}
export interface BondDuration {
  macaulay: number;
  modified: number;
  convexity: number;
  priceChange1bp: number;
}
export interface DayCountFactor {
  numerator: number;
  denominator: number;
  factor: number;
}
/** A loan for `loanCompare`. Rates are percent a year; `paymentsPerYear` is 1, 2, 3, 4, 6, 12, 26 or 52. */
export interface LoanTerms { principal: number; ratePercentPerYear: number; paymentsPerYear: number; payments: number; fees: number }
export interface LoanSummaryInput { principal: number; ratePercentPerYear: number; paymentsPerYear: number; payments: number; firstPayment: [number, number, number] | Date }
/** The whole picture of a loan. `lastPayment` is [year, month, day]. The schedule comes from `schedule`. */
export interface LoanSummary { payment: number; totalPaid: number; totalInterest: number; firstInterest: number; firstPrincipal: number; lastPayment: [number, number, number] }
export interface LoanComparison {
  paymentA: number; paymentB: number; totalCostA: number; totalCostB: number;
  /** b minus a. */
  paymentDifference: number;
  /** b minus a. */
  costDifference: number;
  cheaper: "first" | "second" | "equal";
}
export interface ExtraPaymentInput { principal: number; ratePercentPerYear: number; paymentsPerYear: number; payments: number; extraPayment: number }
export interface ExtraPaymentEffect {
  payment: number; paymentsBefore: number; paymentsAfter: number; paymentsSaved: number;
  interestBefore: number; interestAfter: number; interestSaved: number; lastPaymentAmount: number;
}
export interface SavingsGoalInput {
  target: number; startBalance: number; ratePercentPerYear: number; depositsPerYear: number; deposits: number;
  when?: "end" | "begin" | 0 | 1;
}
export interface SavingsGoal { deposit: number; totalDeposits: number; valueOfStart: number; interestEarned: number; reachedWithoutDeposits: boolean }
/** A measured input: a value and its standard deviation. */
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
export interface Functions {
// @generated number forms begin

  fundamentalMatrixF32(t: number, q: ArrayLike<number>): Float64Array;
  expectedStepsF32(t: number, q: ArrayLike<number>): Float64Array;
  absorptionProbabilitiesF32(t: number, a: number, q: ArrayLike<number>, r: ArrayLike<number>): Float64Array;
  scheduleF32(rate: number, nper: number, principal: number): Period[];
  balanceAfterF32(rate: number, nper: number, principal: number, k: number): number;
  balanceAfterRatio(rate: RatioInput, nper: number, principal: RatioInput, k: number): number;
  balanceAfterI64(rate: bigint, nper: number, principal: bigint, k: number): number;
  totalInterestF32(rate: number, nper: number, principal: number): number;
  totalInterestRatio(rate: RatioInput, nper: number, principal: RatioInput): number;
  totalInterestI64(rate: bigint, nper: number, principal: bigint): number;
  totalPaidF32(rate: number, nper: number, principal: number): number;
  totalPaidRatio(rate: RatioInput, nper: number, principal: RatioInput): number;
  totalPaidI64(rate: bigint, nper: number, principal: bigint): number;
  annuityPvF32(rate: number, nper: number, payment: number, when?: When): number;
  annuityPvRatio(rate: RatioInput, nper: RatioInput, payment: RatioInput, when?: When): number;
  annuityPvI64(rate: bigint, nper: bigint, payment: bigint, when?: When): number;
  annuityFvF32(rate: number, nper: number, payment: number, when?: When): number;
  annuityFvRatio(rate: RatioInput, nper: RatioInput, payment: RatioInput, when?: When): number;
  annuityFvI64(rate: bigint, nper: bigint, payment: bigint, when?: When): number;
  growingAnnuityPvF32(rate: number, growth: number, nper: number, payment: number): number;
  growingAnnuityPvRatio(rate: RatioInput, growth: RatioInput, nper: RatioInput, payment: RatioInput): number;
  growingAnnuityPvI64(rate: bigint, growth: bigint, nper: bigint, payment: bigint): number;
  perpetuityF32(rate: number, payment: number, when?: When): number;
  perpetuityRatio(rate: RatioInput, payment: RatioInput, when?: When): number;
  perpetuityI64(rate: bigint, payment: bigint, when?: When): number;
  growingPerpetuityF32(rate: number, growth: number, payment: number): number;
  growingPerpetuityRatio(rate: RatioInput, growth: RatioInput, payment: RatioInput): number;
  growingPerpetuityI64(rate: bigint, growth: bigint, payment: bigint): number;
  sinkingFundPaymentF32(rate: number, nper: number, futureValue: number, when?: When): number;
  sinkingFundPaymentRatio(rate: RatioInput, nper: RatioInput, futureValue: RatioInput, when?: When): number;
  sinkingFundPaymentI64(rate: bigint, nper: bigint, futureValue: bigint, when?: When): number;
  bondPriceF32(bond: Bond, yieldRate: number): BondPrice;
  bondYieldF32(dirtyPrice: number, bond: Bond): number;
  bondDurationF32(bond: Bond, yieldRate: number): BondDuration;
  zeroCouponPriceF32(face: number, yieldRate: number, frequency: number, years: number): number;
  zeroCouponPriceRatio(face: RatioInput, yieldRate: RatioInput, frequency: number, years: RatioInput): number;
  zeroCouponPriceI64(face: bigint, yieldRate: bigint, frequency: number, years: bigint): number;
  zeroCouponYieldF32(price: number, face: number, frequency: number, years: number): number;
  zeroCouponYieldRatio(price: RatioInput, face: RatioInput, frequency: number, years: RatioInput): number;
  zeroCouponYieldI64(price: bigint, face: bigint, frequency: number, years: bigint): number;
  npvF32(rate: number, values: ArrayLike<number>): number;
  irrF32(values: ArrayLike<number>): number;
  mirrF32(values: ArrayLike<number>, financeRate: number, reinvestRate: number): number;
  npvDatedF32(rate: number, amounts: ArrayLike<number>, times: ArrayLike<number>): number;
  xnpvWithF32(rate: number, amounts: ArrayLike<number>, days: ArrayLike<number | Date>, yearDays: number): number;
  xnpvF32(rate: number, amounts: ArrayLike<number>, days: ArrayLike<number | Date>): number;
  irrDatedF32(amounts: ArrayLike<number>, times: ArrayLike<number>): number;
  xirrF32(amounts: ArrayLike<number>, days: ArrayLike<number | Date>, guess?: number): number;
  xirrAllF32(amounts: ArrayLike<number>, days: ArrayLike<number | Date>, low: number, high: number, maxRoots?: number): Float64Array;
  dayCountFactorF32(start: Date3, end: Date3, convention: DayCountConvention, icma?: { nextCoupon: Date3; frequency: number }): DayCountFactor;
  straightLineF32(cost: number, salvage: number, life: number): number;
  straightLineRatio(cost: RatioInput, salvage: RatioInput, life: number): number;
  straightLineI64(cost: bigint, salvage: bigint, life: number): number;
  decliningBalanceF32(cost: number, salvage: number, life: number, period: number): number;
  decliningBalanceRatio(cost: RatioInput, salvage: RatioInput, life: number, period: number): number;
  decliningBalanceI64(cost: bigint, salvage: bigint, life: number, period: number): number;
  doubleDecliningBalanceF32(cost: number, salvage: number, life: number, period: number): number;
  doubleDecliningBalanceRatio(cost: RatioInput, salvage: RatioInput, life: number, period: number): number;
  doubleDecliningBalanceI64(cost: bigint, salvage: bigint, life: number, period: number): number;
  sumOfYearsDigitsF32(cost: number, salvage: number, life: number, period: number): number;
  sumOfYearsDigitsRatio(cost: RatioInput, salvage: RatioInput, life: number, period: number): number;
  sumOfYearsDigitsI64(cost: bigint, salvage: bigint, life: number, period: number): number;
  simpleInterestF32(principal: number, rate: number, time: number): number;
  simpleInterestRatio(principal: RatioInput, rate: RatioInput, time: RatioInput): number;
  simpleInterestI64(principal: bigint, rate: bigint, time: bigint): number;
  compoundAmountF32(principal: number, annualRate: number, periodsPerYear: number, years: number): number;
  compoundAmountRatio(principal: RatioInput, annualRate: RatioInput, periodsPerYear: number, years: RatioInput): number;
  compoundAmountI64(principal: bigint, annualRate: bigint, periodsPerYear: number, years: bigint): number;
  continuousAmountF32(principal: number, annualRate: number, years: number): number;
  continuousAmountRatio(principal: RatioInput, annualRate: RatioInput, years: RatioInput): number;
  continuousAmountI64(principal: bigint, annualRate: bigint, years: bigint): number;
  effectiveRateF32(nominalRate: number, periodsPerYear: number): number;
  effectiveRateRatio(nominalRate: RatioInput, periodsPerYear: number): number;
  effectiveRateI64(nominalRate: bigint, periodsPerYear: number): number;
  nominalRateF32(effectiveRate: number, periodsPerYear: number): number;
  nominalRateRatio(effectiveRate: RatioInput, periodsPerYear: number): number;
  nominalRateI64(effectiveRate: bigint, periodsPerYear: number): number;
  timeToMultipleF32(rate: number, multiple: number): number;
  timeToMultipleRatio(rate: RatioInput, multiple: RatioInput): number;
  timeToMultipleI64(rate: bigint, multiple: bigint): number;
  determinantF32(n: number, a: ArrayLike<number>): number;
  solveF32(n: number, a: ArrayLike<number>, b: ArrayLike<number>): Float64Array;
  inverseF32(n: number, a: ArrayLike<number>): Float64Array;
  isRowStochasticF32(n: number, p: ArrayLike<number>, tol: number): boolean;
  distributionAfterF32(n: number, p: ArrayLike<number>, start: ArrayLike<number>, steps: number): Float64Array;
  stationaryDistributionF32(n: number, p: ArrayLike<number>): Float64Array;
  addF32(rows: number, cols: number, a: ArrayLike<number>, b: ArrayLike<number>): Float64Array;
  multiplyF32(m: number, k: number, p: number, a: ArrayLike<number>, b: ArrayLike<number>): Float64Array;
  powerF32(n: number, a: ArrayLike<number>, e: number): Float64Array;
  ipmtF32(rate: number, per: number, nper: number, pv: number, fv: number, when?: When): number;
  ipmtRatio(rate: RatioInput, per: number, nper: RatioInput, pv: RatioInput, fv: RatioInput, when?: When): number;
  ipmtI64(rate: bigint, per: number, nper: bigint, pv: bigint, fv: bigint, when?: When): number;
  ppmtF32(rate: number, per: number, nper: number, pv: number, fv: number, when?: When): number;
  ppmtRatio(rate: RatioInput, per: number, nper: RatioInput, pv: RatioInput, fv: RatioInput, when?: When): number;
  ppmtI64(rate: bigint, per: number, nper: bigint, pv: bigint, fv: bigint, when?: When): number;
  nperF32(rate: number, pmt: number, pv: number, fv: number, when?: When): number;
  nperRatio(rate: RatioInput, pmt: RatioInput, pv: RatioInput, fv: RatioInput, when?: When): number;
  nperI64(rate: bigint, pmt: bigint, pv: bigint, fv: bigint, when?: When): number;
  rateF32(nper: number, pmt: number, pv: number, fv: number, when?: When): number;
  rateRatio(nper: RatioInput, pmt: RatioInput, pv: RatioInput, fv: RatioInput, when?: When): number;
  rateI64(nper: bigint, pmt: bigint, pv: bigint, fv: bigint, when?: When): number;
  fvF32(rate: number, nper: number, pmt: number, pv: number, when?: When): number;
  fvRatio(rate: RatioInput, nper: RatioInput, pmt: RatioInput, pv: RatioInput, when?: When): number;
  fvI64(rate: bigint, nper: bigint, pmt: bigint, pv: bigint, when?: When): number;
  pvF32(rate: number, nper: number, pmt: number, fv: number, when?: When): number;
  pvRatio(rate: RatioInput, nper: RatioInput, pmt: RatioInput, fv: RatioInput, when?: When): number;
  pvI64(rate: bigint, nper: bigint, pmt: bigint, fv: bigint, when?: When): number;
  pmtF32(rate: number, nper: number, pv: number, fv: number, when?: When): number;
  pmtRatio(rate: RatioInput, nper: RatioInput, pv: RatioInput, fv: RatioInput, when?: When): number;
  pmtI64(rate: bigint, nper: bigint, pv: bigint, fv: bigint, when?: When): number;
  loanSummaryF32(input: LoanSummaryInput): LoanSummary;
  loanCompareF32(input: { a: LoanTerms; b: LoanTerms }): LoanComparison;
  extraPaymentEffectF32(input: ExtraPaymentInput): ExtraPaymentEffect;
  savingsGoalF32(input: SavingsGoalInput): SavingsGoal;
// @generated number forms end
  call(name: string, args: ArrayLike<number>, when?: When): Float64Array;
  fv(rate: number, nper: number, pmt: number, pv: number, when?: When): number;
  fv(rate: number | Measured, nper: number | Measured, pmt: number | Measured, pv: number | Measured, when?: When): MeasuredResult;
  pv(rate: number, nper: number, pmt: number, fv: number, when?: When): number;
  pv(rate: number | Measured, nper: number | Measured, pmt: number | Measured, fv: number | Measured, when?: When): MeasuredResult;
  pmt(rate: number, nper: number, pv: number, fv: number, when?: When): number;
  pmt(rate: number | Measured, nper: number | Measured, pv: number | Measured, fv: number | Measured, when?: When): MeasuredResult;
  nper(rate: number, pmt: number, pv: number, fv: number, when?: When): number;
  nper(rate: number | Measured, pmt: number | Measured, pv: number | Measured, fv: number | Measured, when?: When): MeasuredResult;
  rate(nper: number, pmt: number, pv: number, fv: number, when?: When): number;
  rate(nper: number | Measured, pmt: number | Measured, pv: number | Measured, fv: number | Measured, when?: When): MeasuredResult;
  ipmt(rate: number, per: number, nper: number, pv: number, fv: number, when?: When): number;
  ipmt(rate: number | Measured, per: number, nper: number | Measured, pv: number | Measured, fv: number | Measured, when?: When): MeasuredResult;
  ppmt(rate: number, per: number, nper: number, pv: number, fv: number, when?: When): number;
  ppmt(rate: number | Measured, per: number, nper: number | Measured, pv: number | Measured, fv: number | Measured, when?: When): MeasuredResult;
  npv(rate: number, values: ArrayLike<number>): number;
  irr(values: ArrayLike<number>): number;
  mirr(values: ArrayLike<number>, financeRate: number, reinvestRate: number): number;
  simpleInterest(principal: number, rate: number, time: number): number;
  simpleInterest(principal: number | Measured, rate: number | Measured, time: number | Measured): MeasuredResult;
  compoundAmount(principal: number, annualRate: number, periodsPerYear: number, years: number): number;
  compoundAmount(principal: number | Measured, annualRate: number | Measured, periodsPerYear: number, years: number | Measured): MeasuredResult;
  continuousAmount(principal: number, annualRate: number, years: number): number;
  continuousAmount(principal: number | Measured, annualRate: number | Measured, years: number | Measured): MeasuredResult;
  effectiveRate(nominalRate: number, periodsPerYear: number): number;
  effectiveRate(nominalRate: number | Measured, periodsPerYear: number): MeasuredResult;
  nominalRate(effectiveRate: number, periodsPerYear: number): number;
  nominalRate(effectiveRate: number | Measured, periodsPerYear: number): MeasuredResult;
  timeToMultiple(rate: number, multiple: number): number;
  timeToMultiple(rate: number | Measured, multiple: number | Measured): MeasuredResult;
  annuityPv(rate: number, nper: number, payment: number, when?: When): number;
  annuityPv(rate: number | Measured, nper: number | Measured, payment: number | Measured, when?: When): MeasuredResult;
  annuityFv(rate: number, nper: number, payment: number, when?: When): number;
  annuityFv(rate: number | Measured, nper: number | Measured, payment: number | Measured, when?: When): MeasuredResult;
  growingAnnuityPv(rate: number, growth: number, nper: number, payment: number): number;
  growingAnnuityPv(rate: number | Measured, growth: number | Measured, nper: number | Measured, payment: number | Measured): MeasuredResult;
  perpetuity(rate: number, payment: number, when?: When): number;
  perpetuity(rate: number | Measured, payment: number | Measured, when?: When): MeasuredResult;
  growingPerpetuity(rate: number, growth: number, payment: number): number;
  growingPerpetuity(rate: number | Measured, growth: number | Measured, payment: number | Measured): MeasuredResult;
  sinkingFundPayment(rate: number, nper: number, futureValue: number, when?: When): number;
  sinkingFundPayment(rate: number | Measured, nper: number | Measured, futureValue: number | Measured, when?: When): MeasuredResult;
  balanceAfter(rate: number, nper: number, principal: number, k: number): number;
  balanceAfter(rate: number | Measured, nper: number, principal: number | Measured, k: number): MeasuredResult;
  totalInterest(rate: number, nper: number, principal: number): number;
  totalInterest(rate: number | Measured, nper: number, principal: number | Measured): MeasuredResult;
  totalPaid(rate: number, nper: number, principal: number): number;
  totalPaid(rate: number | Measured, nper: number, principal: number | Measured): MeasuredResult;
  straightLine(cost: number, salvage: number, life: number): number;
  straightLine(cost: number | Measured, salvage: number | Measured, life: number): MeasuredResult;
  decliningBalance(cost: number, salvage: number, life: number, period: number): number;
  decliningBalance(cost: number | Measured, salvage: number | Measured, life: number, period: number): MeasuredResult;
  doubleDecliningBalance(cost: number, salvage: number, life: number, period: number): number;
  doubleDecliningBalance(cost: number | Measured, salvage: number | Measured, life: number, period: number): MeasuredResult;
  sumOfYearsDigits(cost: number, salvage: number, life: number, period: number): number;
  sumOfYearsDigits(cost: number | Measured, salvage: number | Measured, life: number, period: number): MeasuredResult;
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
  /** Price of a bond at a yield: dirty, accrued and clean. */
  bondPrice(bond: Bond, yieldRate: number): BondPrice;
  /** Yield of a bond for a dirty price. */
  bondYield(dirtyPrice: number, bond: Bond): number;
  /** Macaulay and modified duration, convexity and the price change for 1 basis point. */
  bondDuration(bond: Bond, yieldRate: number): BondDuration;
  zeroCouponPrice(face: number, yieldRate: number, frequency: number, years: number): number;
  zeroCouponYield(price: number, face: number, frequency: number, years: number): number;
  /** Day count fraction of two dates [year, month, day]; `icma` is needed for "Actual/Actual ICMA". */
  dayCountFactor(start: Date3, end: Date3, convention: DayCountConvention, icma?: { nextCoupon: Date3; frequency: number }): DayCountFactor;
  /** Whole days from start to end. */
  daysBetween(start: Date3, end: Date3): number;
  isLeapYear(year: number): boolean;
  lpSolve(sense: "max" | "min", c: ArrayLike<number>, a: ArrayLike<number>, relations: ReadonlyArray<"<=" | ">=" | "=">, b: ArrayLike<number>): LpResult;
  lpSolveExact(sense: "max" | "min", c: ArrayLike<LpFraction>, a: ArrayLike<LpFraction>, relations: ReadonlyArray<"<=" | ">=" | "=">, b: ArrayLike<LpFraction>): LpExactResult;
  lpSolveSteps(sense: "max" | "min", c: ArrayLike<LpFraction>, a: ArrayLike<LpFraction>, relations: ReadonlyArray<"<=" | ">=" | "=">, b: ArrayLike<LpFraction>, onTableau: (tableau: LpTableau) => void): { status: "optimal" | "infeasible" | "unbounded"; pivots: number; alternativeOptima: boolean };
  loanSummary(input: LoanSummaryInput): LoanSummary;
  loanCompare(input: { a: LoanTerms; b: LoanTerms }): LoanComparison;
  extraPaymentEffect(input: ExtraPaymentInput): ExtraPaymentEffect;
  savingsGoal(input: SavingsGoalInput): SavingsGoal;
  npvDated(rate: number, amounts: ArrayLike<number>, times: ArrayLike<number>): number;
  irrDated(amounts: ArrayLike<number>, times: ArrayLike<number>): number;
  xnpv(rate: number, amounts: ArrayLike<number>, days: ArrayLike<number | Date>): number;
  xnpvWith(rate: number, amounts: ArrayLike<number>, days: ArrayLike<number | Date>, yearDays: number): number;
  xirr(amounts: ArrayLike<number>, days: ArrayLike<number | Date>, guess?: number): number;
  xirrAll(amounts: ArrayLike<number>, days: ArrayLike<number | Date>, low: number, high: number, maxRoots?: number): Float64Array;
  xnpvU(rate: number, rateStdDev: number, amounts: ArrayLike<number>, amountStdDevs: ArrayLike<number>, days: ArrayLike<number | Date>): { value: number; stdDev: number };
  xirrU(amounts: ArrayLike<number>, amountStdDevs: ArrayLike<number>, days: ArrayLike<number | Date>, guess?: number): { value: number; stdDev: number };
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
/** The result of lpSolve. For infeasible and unbounded problems only status and pivots are meaningful. */
export interface LpResult {
  status: "optimal" | "infeasible" | "unbounded";
  objective: number;
  pivots: number;
  alternativeOptima: boolean;
  x: number[];
  slack: number[];
  dual: number[];
  reducedCost: number[];
}
/** A fraction input: a whole number, a text "p/q" or a [p, q] pair. Each part has at most 2^53 in size. */
export type LpFraction = number | string | [number, number];
export interface LpValue { num: number; den: number }
/** The result of lpSolveExact: fractions in lowest terms. For infeasible and unbounded problems only status and pivots are meaningful. */
export interface LpExactResult {
  status: "optimal" | "infeasible" | "unbounded";
  pivots: number;
  alternativeOptima: boolean;
  objective: LpValue;
  x: LpValue[];
  slack: LpValue[];
  dual: LpValue[];
  reducedCost: LpValue[];
}
/** One tableau given to the callback of lpSolveSteps. */
export interface LpTableau {
  phase: number;
  entering: number | null;
  leaving: number | null;
  rows: number;
  cols: number;
  cells: LpValue[][];
}
