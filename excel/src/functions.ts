import { FiniteMathError, STATUS } from "../../wasm/js/finite-math.js";
import { call, engine, integer } from "./engine.ts";

/**
 * Loan payments at period end, without currency rounding.
 * @customfunction SCHEDULE
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Integer payment count, 1 through 4294967295.
 * @param principal Finite currency amount; either sign is accepted.
 * @returns Rows: period number, payment, interest, principal, balance; amounts in principal currency units.
 */
export function schedule(rate: number, nper: number, principal: number): number[][] {
  return call(() =>
    engine()
      .f64.schedule(rate, integer("nper", nper, 1), principal)
      .map((p): number[] => [p.number, p.payment, p.interest, p.principal, p.balance]),
  );
}

/**
 * Loan balance after completed payments.
 * @customfunction BALANCE_AFTER
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Integer payment count, 1 through 4294967295.
 * @param principal Finite currency amount; either sign is accepted.
 * @param k Integer completed payment count, 0 through nper.
 * @returns Balance in principal currency units.
 */
export function balance_after(rate: number, nper: number, principal: number, k: number): number {
  return call(() =>
    engine().f64.balanceAfter(rate, integer("nper", nper, 1), principal, integer("k", k, 0, nper)),
  );
}

/**
 * Lifetime loan interest without currency rounding.
 * @customfunction TOTAL_INTEREST
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Integer payment count, 1 through 4294967295.
 * @param principal Finite currency amount; either sign is accepted.
 * @returns Interest in principal currency units.
 */
export function total_interest(rate: number, nper: number, principal: number): number {
  return call(() => engine().f64.totalInterest(rate, integer("nper", nper, 1), principal));
}

/**
 * Lifetime loan payments including principal.
 * @customfunction TOTAL_PAID
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Integer payment count, 1 through 4294967295.
 * @param principal Finite currency amount; either sign is accepted.
 * @returns Total payments in principal currency units.
 */
export function total_paid(rate: number, nper: number, principal: number): number {
  return call(() => engine().f64.totalPaid(rate, integer("nper", nper, 1), principal));
}

/** Present value of level payments.
 * @customfunction ANNUITY_PV
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param payment Finite signed currency amount per period.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Present value in payment currency units. */
export function annuity_pv(rate: number, nper: number, payment: number, when: number): number {
  return call(() => engine().f64.annuityPv(rate, nper, payment, timing(when)));
}
/** Accumulated value of level payments.
 * @customfunction ANNUITY_FV
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param payment Finite signed currency amount per period.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Future value in payment currency units. */
export function annuity_fv(rate: number, nper: number, payment: number, when: number): number {
  return call(() => engine().f64.annuityFv(rate, nper, payment, timing(when)));
}
/** Present value of growing period-end payments.
 * @customfunction GROWING_ANNUITY_PV
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param growth Finite decimal growth rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param payment Finite signed first period-end currency amount.
 * @returns Present value in payment currency units. */
export function growing_annuity_pv(
  rate: number,
  growth: number,
  nper: number,
  payment: number,
): number {
  return call(() => engine().f64.growingAnnuityPv(rate, growth, nper, payment));
}
/** Present value of level payments continuing forever.
 * @customfunction PERPETUITY
 * @param rate Finite decimal rate per payment period, greater than -1; a finite value requires rate > 0.
 * @param payment Finite signed currency amount per period.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Present value in payment currency units. */
export function perpetuity(rate: number, payment: number, when: number): number {
  return call(() => engine().f64.perpetuity(rate, payment, timing(when)));
}
/** Present value of growing payments continuing forever.
 * @customfunction GROWING_PERPETUITY
 * @param rate Finite decimal discount rate per payment period, greater than -1; must exceed growth for a finite value.
 * @param growth Finite decimal growth rate per payment period, greater than -1.
 * @param payment Finite signed first period-end currency amount.
 * @returns Present value in payment currency units. */
export function growing_perpetuity(rate: number, growth: number, payment: number): number {
  return call(() => engine().f64.growingPerpetuity(rate, growth, payment));
}
/** Level deposit needed for a savings target.
 * @customfunction SINKING_FUND_PAYMENT
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite positive deposit period count.
 * @param future_value Finite signed target currency amount.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Deposit per period in target currency units. */
export function sinking_fund_payment(
  rate: number,
  nper: number,
  future_value: number,
  when: number,
): number {
  return call(() => engine().f64.sinkingFundPayment(rate, nper, future_value, timing(when)));
}
/** Net present value with the first cash flow at time zero.
 * @customfunction NPV
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param values Range of at least one finite currency amount, read row by row; payments negative, receipts positive, equally spaced from today.
 * @returns Present value in cash-flow currency units. */
export function npv(rate: number, values: number[][]): number {
  return call(() => engine().f64.npv(rate, values.flat()));
}
/** Return nearest zero among the roots found on the solver grid.
 * @customfunction IRR
 * @param values Range of at least two finite currency amounts, read row by row, equally spaced from today; both signs required.
 * @returns Decimal return per cash-flow interval, greater than -1. */
export function irr(values: number[][]): number {
  return call(() => engine().f64.irr(values.flat()));
}
/** Modified return with separate financing and reinvestment rates.
 * @customfunction MIRR
 * @param values Range of at least two finite currency amounts, read row by row, equally spaced from today; both signs required.
 * @param finance_rate Finite decimal financing rate per cash-flow interval, greater than -1.
 * @param reinvest_rate Finite decimal reinvestment rate per cash-flow interval, greater than -1.
 * @returns Decimal return per cash-flow interval. */
export function mirr(values: number[][], finance_rate: number, reinvest_rate: number): number {
  return call(() => engine().f64.mirr(values.flat(), finance_rate, reinvest_rate));
}
/** Constant depreciation per period.
 * @customfunction STRAIGHT_LINE
 * @param cost Finite positive asset cost in currency units.
 * @param salvage Finite residual currency amount, 0 through cost.
 * @param life Integer asset life in periods, 1 through 4294967295.
 * @returns Depreciation expense for one period in cost currency units. */
export function straight_line(cost: number, salvage: number, life: number): number {
  return call(() => engine().f64.straightLine(cost, salvage, integer("life", life, 1)));
}
/** Fixed declining depreciation without rate rounding.
 * @customfunction DECLINING_BALANCE
 * @param cost Finite positive asset cost in currency units.
 * @param salvage Finite residual currency amount, 0 through cost.
 * @param life Integer asset life in periods, 1 through 4294967295.
 * @param period Integer period number, 1 through life.
 * @returns Depreciation expense for one period in cost currency units. */
export function declining_balance(
  cost: number,
  salvage: number,
  life: number,
  period: number,
): number {
  return call(() =>
    engine().f64.decliningBalance(
      cost,
      salvage,
      integer("life", life, 1),
      integer("period", period, 1, life),
    ),
  );
}
/** Double declining depreciation capped to preserve salvage, without a straight-line switch.
 * @customfunction DOUBLE_DECLINING_BALANCE
 * @param cost Finite positive asset cost in currency units.
 * @param salvage Finite residual currency amount, 0 through cost.
 * @param life Integer asset life in periods, 1 through 4294967295.
 * @param period Integer period number, 1 through life.
 * @returns Depreciation expense for one period in cost currency units. */
export function double_declining_balance(
  cost: number,
  salvage: number,
  life: number,
  period: number,
): number {
  return call(() =>
    engine().f64.doubleDecliningBalance(
      cost,
      salvage,
      integer("life", life, 1),
      integer("period", period, 1, life),
    ),
  );
}
/** Depreciation weighted by remaining life.
 * @customfunction SUM_OF_YEARS_DIGITS
 * @param cost Finite positive asset cost in currency units.
 * @param salvage Finite residual currency amount, 0 through cost.
 * @param life Integer asset life in periods, 1 through 4294967295.
 * @param period Integer period number, 1 through life.
 * @returns Depreciation expense for one period in cost currency units. */
export function sum_of_years_digits(
  cost: number,
  salvage: number,
  life: number,
  period: number,
): number {
  return call(() =>
    engine().f64.sumOfYearsDigits(
      cost,
      salvage,
      integer("life", life, 1),
      integer("period", period, 1, life),
    ),
  );
}
/** Interest earned without compounding.
 * @customfunction SIMPLE_INTEREST
 * @param principal Finite signed principal in currency units.
 * @param rate Any finite decimal rate per time unit.
 * @param time Finite elapsed time in matching units, at least 0.
 * @returns Interest alone in principal currency units. */
export function simple_interest(principal: number, rate: number, time: number): number {
  return call(() => engine().f64.simpleInterest(principal, rate, time));
}
/** Principal plus periodically compounded interest.
 * @customfunction COMPOUND_AMOUNT
 * @param principal Finite signed principal in currency units.
 * @param annual_rate Finite nominal annual decimal rate; annual_rate / periods_per_year > -1.
 * @param periods_per_year Integer compounding count per year, 1 through 4294967295.
 * @param years Finite elapsed years, at least 0; fractions accepted.
 * @returns Balance including principal in principal currency units. */
export function compound_amount(
  principal: number,
  annual_rate: number,
  periods_per_year: number,
  years: number,
): number {
  return call(() =>
    engine().f64.compoundAmount(
      principal,
      annual_rate,
      integer("periods_per_year", periods_per_year, 1),
      years,
    ),
  );
}
/** Principal plus continuously compounded interest.
 * @customfunction CONTINUOUS_AMOUNT
 * @param principal Finite signed principal in currency units.
 * @param annual_rate Any finite continuous annual decimal rate.
 * @param years Finite elapsed years, at least 0.
 * @returns Balance including principal in principal currency units. */
export function continuous_amount(principal: number, annual_rate: number, years: number): number {
  return call(() => engine().f64.continuousAmount(principal, annual_rate, years));
}
/** Convert a nominal annual rate to an effective annual rate.
 * @customfunction EFFECTIVE_RATE
 * @param nominal_rate Finite annual decimal rate; nominal_rate / periods_per_year > -1.
 * @param periods_per_year Integer compounding count per year, 1 through 4294967295.
 * @returns Effective annual decimal rate. */
export function effective_rate(nominal_rate: number, periods_per_year: number): number {
  return call(() =>
    engine().f64.effectiveRate(nominal_rate, integer("periods_per_year", periods_per_year, 1)),
  );
}
/** Convert an effective annual rate to a nominal annual rate.
 * @customfunction NOMINAL_RATE
 * @param effective_rate Finite effective annual decimal rate, greater than -1.
 * @param periods_per_year Integer compounding count per year, 1 through 4294967295.
 * @returns Nominal annual decimal rate. */
export function nominal_rate(effective_rate: number, periods_per_year: number): number {
  return call(() =>
    engine().f64.nominalRate(effective_rate, integer("periods_per_year", periods_per_year, 1)),
  );
}
/** Compounding periods needed to reach a target multiple.
 * @customfunction TIME_TO_MULTIPLE
 * @param rate Finite decimal rate per period, greater than -1; zero has no finite value.
 * @param multiple Finite positive target-to-start ratio; 2 means doubling.
 * @returns Number of rate periods; may be negative. */
export function time_to_multiple(rate: number, multiple: number): number {
  return call(() => engine().f64.timeToMultiple(rate, multiple));
}

export function timing(when: number): 0 | 1 {
  return integer("when", when, 0, 1) === 0 ? 0 : 1;
}

const int = integer;
type Range = number[][];

/** Signed determinant by partial-pivot elimination.
 * @customfunction DETERMINANT
 * @param n Integer n dimension, 1 through 4294967295.
 * @param a Range of exactly n*n finite entries, read row by row; compatible entry units.
 * @returns Determinant in products of matrix-entry units. */
export function determinant(n: number, a: Range): number {
  return call(() => engine().f64.determinant(int("n", n, 1), a.flat()));
}
/** Solve a linear system by partial-pivot elimination.
 * @customfunction SOLVE
 * @param n Integer n dimension, 1 through 4294967295.
 * @param a Range of exactly n*n finite entries, read row by row; compatible entry units.
 * @param b Range of exactly n finite entries, read row by row; compatible entry units.
 * @returns Solution column in units implied by a and b. */
export function solve(n: number, a: Range, b: Range): Range {
  return call(() => column(engine().f64.solve(int("n", n, 1), a.flat(), b.flat())));
}
/** Inverse of a square matrix.
 * @customfunction INVERSE
 * @param n Integer n dimension, 1 through 4294967295.
 * @param a Range of exactly n*n finite entries, read row by row; compatible entry units.
 * @returns Row-major inverse entries as a column, in reciprocal entry units. */
export function inverse(n: number, a: Range): Range {
  return call(() => column(engine().f64.inverse(int("n", n, 1), a.flat())));
}
/** Expected visits to transient states; caller supplies a valid transient block.
 * @customfunction FUNDAMENTAL_MATRIX
 * @param t Integer t dimension, 1 through 4294967295.
 * @param q Range of exactly t*t finite entries, read row by row; dimensionless probabilities.
 * @returns Row-major expected visit counts as a column. */
export function fundamental_matrix(t: number, q: Range): Range {
  return call(() => column(engine().f64.fundamentalMatrix(int("t", t, 1), q.flat())));
}
/** Expected transitions before absorption; caller supplies a valid transient block.
 * @customfunction EXPECTED_STEPS
 * @param t Integer t dimension, 1 through 4294967295.
 * @param q Range of exactly t*t finite entries, read row by row; dimensionless probabilities.
 * @returns Expected transition counts as a column. */
export function expected_steps(t: number, q: Range): Range {
  return call(() => column(engine().f64.expectedSteps(int("t", t, 1), q.flat())));
}
/** Absorption destinations; caller ensures valid canonical blocks.
 * @customfunction ABSORPTION_PROBABILITIES
 * @param t Integer t dimension, 1 through 4294967295.
 * @param a Integer a dimension, 1 through 4294967295.
 * @param q Range of exactly t*t finite entries, read row by row; dimensionless probabilities.
 * @param r Range of exactly t*a finite entries, read row by row; dimensionless probabilities.
 * @returns Row-major dimensionless absorption probabilities as a column. */
export function absorption_probabilities(t: number, a: number, q: Range, r: Range): Range {
  return call(() =>
    column(
      engine().f64.absorptionProbabilities(int("t", t, 1), int("a", a, 1), q.flat(), r.flat()),
    ),
  );
}
/** Check nonnegative entries and row sums within absolute tolerance.
 * @customfunction IS_ROW_STOCHASTIC
 * @param n Integer n dimension, 1 through 4294967295.
 * @param p Range of exactly n*n finite entries, read row by row; dimensionless probabilities.
 * @param tol Finite nonnegative absolute tolerance on dimensionless row sums.
 * @returns TRUE for a row-stochastic matrix, otherwise FALSE. */
export function is_row_stochastic(n: number, p: Range, tol: number): boolean {
  return call(() => engine().f64.isRowStochastic(int("n", n, 1), p.flat(), tol));
}
/** Evolve a starting row vector; stochasticity is not checked.
 * @customfunction DISTRIBUTION_AFTER
 * @param n Integer n dimension, 1 through 4294967295.
 * @param p Range of exactly n*n finite entries, read row by row; dimensionless probabilities.
 * @param start Range of n finite dimensionless starting entries, read row by row.
 * @param steps Integer transition count, 0 through 4294967295.
 * @returns State probabilities as a dimensionless column; zero steps copies start. */
export function distribution_after(n: number, p: Range, start: Range, steps: number): Range {
  return call(() =>
    column(
      engine().f64.distributionAfter(
        int("n", n, 1),
        p.flat(),
        start.flat(),
        int("steps", steps, 0),
      ),
    ),
  );
}
/** Normalized stationary vector; regularity is not checked.
 * @customfunction STATIONARY_DISTRIBUTION
 * @param n Integer n dimension, 1 through 4294967295.
 * @param p Range of exactly n*n finite entries, read row by row; dimensionless probabilities.
 * @returns Stationary dimensionless probabilities as a column. */
export function stationary_distribution(n: number, p: Range): Range {
  return call(() => column(engine().f64.stationaryDistribution(int("n", n, 1), p.flat())));
}
/** Elementwise sum of two matrices with compatible units.
 * @customfunction ADD
 * @param rows Integer rows dimension, 1 through 4294967295.
 * @param cols Integer cols dimension, 1 through 4294967295.
 * @param a Range of exactly rows*cols finite entries, read row by row; compatible entry units.
 * @param b Range of exactly rows*cols finite entries, read row by row; compatible entry units.
 * @returns Row-major sums as a column, in input entry units. */
export function add(rows: number, cols: number, a: Range, b: Range): Range {
  return call(() =>
    column(engine().f64.add(int("rows", rows, 1), int("cols", cols, 1), a.flat(), b.flat())),
  );
}
/** Product of an m by k matrix and a k by p matrix.
 * @customfunction MULTIPLY
 * @param m Integer m dimension, 1 through 4294967295.
 * @param k Integer k dimension, 1 through 4294967295.
 * @param p Integer p dimension, 1 through 4294967295.
 * @param a Range of exactly m*k finite entries, read row by row; compatible entry units.
 * @param b Range of exactly k*p finite entries, read row by row; compatible entry units.
 * @returns Row-major m by p product as a column, in products of input units. */
export function multiply(m: number, k: number, p: number, a: Range, b: Range): Range {
  return call(() =>
    column(
      engine().f64.multiply(int("m", m, 1), int("k", k, 1), int("p", p, 1), a.flat(), b.flat()),
    ),
  );
}
/** Nonnegative integer matrix power; exponent zero gives identity.
 * @customfunction POWER
 * @param n Integer n dimension, 1 through 4294967295.
 * @param a Range of exactly n*n finite entries, read row by row; compatible entry units.
 * @param e Integer dimensionless exponent, 0 through 4294967295.
 * @returns Row-major powered entries as a column, in entry units raised to e. */
export function power(n: number, a: Range, e: number): Range {
  return call(() => column(engine().f64.power(int("n", n, 1), a.flat(), int("e", e, 0))));
}
/** Payment periods needed to reach a terminal value.
 * @customfunction NPER
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param pmt Finite signed currency amount per period; received positive, paid negative.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Period count; fractions accepted. */
export function nper(rate: number, pmt: number, pv: number, fv: number, when: number): number {
  return call(() => engine().f64.nper(rate, pmt, pv, fv, timing(when)));
}
/** Rate nearest zero among the roots found on the solver grid.
 * @customfunction RATE
 * @param nper Finite period count, greater than 0.
 * @param pmt Finite signed currency amount per period; received positive, paid negative.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Decimal rate per payment period, greater than -1; grid search can miss roots. */
export function rate(nper: number, pmt: number, pv: number, fv: number, when: number): number {
  return call(() => engine().f64.rate(nper, pmt, pv, fv, timing(when)));
}
/** Future value with receipts positive and payments negative.
 * @customfunction FV
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param pmt Finite signed currency amount per period; received positive, paid negative.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Terminal value in input currency units. */
export function fv(rate: number, nper: number, pmt: number, pv: number, when: number): number {
  return call(() => engine().f64.fv(rate, nper, pmt, pv, timing(when)));
}
/** Present value with receipts positive and payments negative.
 * @customfunction PV
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param pmt Finite signed currency amount per period; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Present value in input currency units. */
export function pv(rate: number, nper: number, pmt: number, fv: number, when: number): number {
  return call(() => engine().f64.pv(rate, nper, pmt, fv, timing(when)));
}
/** Level periodic payment with receipts positive and payments negative.
 * @customfunction PMT
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, greater than 0.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Payment per period in input currency units. */
export function pmt(rate: number, nper: number, pv: number, fv: number, when: number): number {
  return call(() => engine().f64.pmt(rate, nper, pv, fv, timing(when)));
}
/** Interest portion of a periodic payment, with paid cash negative.
 * @customfunction IPMT
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param per Integer payment index, 1 through min(nper, 4294967295).
 * @param nper Finite period count, greater than 0.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Interest in input currency units. */
export function ipmt(
  rate: number,
  per: number,
  nper: number,
  pv: number,
  fv: number,
  when: number,
): number {
  return call(() => engine().f64.ipmt(rate, period(per, nper), nper, pv, fv, timing(when)));
}
/** Principal portion of a periodic payment, with paid cash negative.
 * @customfunction PPMT
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param per Integer payment index, 1 through min(nper, 4294967295).
 * @param nper Finite period count, greater than 0.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @returns Principal in input currency units. */
export function ppmt(
  rate: number,
  per: number,
  nper: number,
  pv: number,
  fv: number,
  when: number,
): number {
  return call(() => engine().f64.ppmt(rate, period(per, nper), nper, pv, fv, timing(when)));
}

function column(values: Float64Array): Range {
  return Array.from(values, (value): number[] => [value]);
}

export function period(per: number, nper: number): number {
  return integer("per", per, 1, Math.min(nper, 4294967295));
}

/** The shortest fraction p/q with q up to 1000000 that has the same float value as x. */
function fractionText(x: number): string {
  if (!Number.isFinite(x) || Number.isInteger(x)) return String(x);
  let [p0, q0, p1, q1] = [0, 1, 1, 0];
  let rest = Math.abs(x);
  for (let step = 0; step < 40; step++) {
    const whole = Math.floor(rest);
    [p0, q0, p1, q1] = [p1, q1, whole * p1 + p0, whole * q1 + q0];
    if (q1 > 1000000) return String(x);
    if (p1 / q1 === Math.abs(x)) return `${x < 0 ? "-" : ""}${String(p1)}/${String(q1)}`;
    rest = 1 / (rest - whole);
  }
  return String(x);
}

/** Exact linear programming: maximize or minimize c'x for a*x (<=, =, >=) b with x at least 0.
 * @customfunction LP_SOLVE
 * @param sense Text max or min.
 * @param c Range of n objective coefficients, one row or one column; objective units per x unit.
 * @param a Range of exactly m*n finite constraint entries, read row by row.
 * @param relations Range of m texts, each <=, = or >=, one row or one column.
 * @param b Range of m finite right-hand sides, one row or one column.
 * @returns Rows: status and pivots; objective with its float and fraction text; then one row per x, then one row per dual value, each as label, float, fraction text. */
export function lp_solve(
  sense: string,
  c: Range,
  a: Range,
  relations: (number | string)[][],
  b: Range,
): (number | string)[][] {
  return call(() => {
    const kind = sense.trim().toLowerCase();
    if (kind !== "max" && kind !== "min") throw badInput("sense", "must be max or min");
    const rel = relations.flat().map((r) => String(r).trim());
    const result = engine().f64.lpSolve(
      kind,
      c.flat(),
      a.flat(),
      rel as ("<=" | ">=" | "=")[],
      b.flat(),
    );
    const head: (number | string)[][] = [
      ["status", result.status, result.pivots],
    ];
    if (result.status !== "optimal") return head;
    const row = (label: string, v: number): (number | string)[] => [label, v, fractionText(v)];
    return [
      ...head,
      row("objective", result.objective),
      ...result.x.map((v, j) => row(`x${String(j + 1)}`, v)),
      ...result.dual.map((v, i) => row(`dual${String(i + 1)}`, v)),
    ];
  });
}

function badInput(name: string, reason: string): FiniteMathError {
  return new FiniteMathError(STATUS.INVALID_INPUT, "invalid_input", name, reason);
}
