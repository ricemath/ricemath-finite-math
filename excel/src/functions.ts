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
type FractionRange = (number | string)[][];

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

const CONVENTIONS = [
  "30/360",
  "30E/360",
  "Actual/360",
  "Actual/365",
  "Actual/364",
  "Actual/Actual ISDA",
];

function bondOf(
  face: number,
  coupon_rate: number,
  frequency: number,
  periods: number,
  redemption: number,
  next_coupon_fraction: number,
): {
  face: number;
  couponRate: number;
  frequency: number;
  periods: number;
  redemption: number;
  nextCouponFraction: number;
} {
  return {
    face,
    couponRate: coupon_rate,
    frequency: integer("frequency", frequency, 1),
    periods: integer("periods", periods, 1),
    redemption,
    nextCouponFraction: next_coupon_fraction,
  };
}

/**
 * Bond price at a yield.
 * @customfunction BOND_PRICE
 * @param face Face value, greater than 0.
 * @param coupon_rate Yearly coupon rate as a decimal fraction, at least 0.
 * @param frequency Integer coupons a year, at least 1.
 * @param periods Integer coupons left, at least 1.
 * @param redemption Amount paid with the last coupon, at least 0.
 * @param next_coupon_fraction Part of a coupon period to the next coupon, above 0 and at most 1.
 * @param yield_rate Yearly yield compounded frequency times a year, above -frequency.
 * @returns One row: dirty price, accrued interest, clean price; in face currency units.
 */
export function bond_price(
  face: number,
  coupon_rate: number,
  frequency: number,
  periods: number,
  redemption: number,
  next_coupon_fraction: number,
  yield_rate: number,
): number[][] {
  return call(() => {
    const p = engine().f64.bondPrice(
      bondOf(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction),
      yield_rate,
    );
    return [[p.dirty, p.accrued, p.clean]];
  });
}

/**
 * Bond yield for a dirty price.
 * @customfunction BOND_YIELD
 * @param dirty_price Price with accrued interest, greater than 0.
 * @param face Face value, greater than 0.
 * @param coupon_rate Yearly coupon rate as a decimal fraction, at least 0.
 * @param frequency Integer coupons a year, at least 1.
 * @param periods Integer coupons left, at least 1.
 * @param redemption Amount paid with the last coupon, at least 0.
 * @param next_coupon_fraction Part of a coupon period to the next coupon, above 0 and at most 1.
 * @returns Yearly yield compounded frequency times a year, as a decimal fraction.
 */
export function bond_yield(
  dirty_price: number,
  face: number,
  coupon_rate: number,
  frequency: number,
  periods: number,
  redemption: number,
  next_coupon_fraction: number,
): number {
  return call(() =>
    engine().f64.bondYield(
      dirty_price,
      bondOf(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction),
    ),
  );
}

/**
 * Bond duration, convexity and price change for one basis point.
 * @customfunction BOND_DURATION
 * @param face Face value, greater than 0.
 * @param coupon_rate Yearly coupon rate as a decimal fraction, at least 0.
 * @param frequency Integer coupons a year, at least 1.
 * @param periods Integer coupons left, at least 1.
 * @param redemption Amount paid with the last coupon, at least 0.
 * @param next_coupon_fraction Part of a coupon period to the next coupon, above 0 and at most 1.
 * @param yield_rate Yearly yield compounded frequency times a year, above -frequency.
 * @returns One row: Macaulay duration and modified duration in years, convexity, price change for a rise of one basis point.
 */
export function bond_duration(
  face: number,
  coupon_rate: number,
  frequency: number,
  periods: number,
  redemption: number,
  next_coupon_fraction: number,
  yield_rate: number,
): number[][] {
  return call(() => {
    const d = engine().f64.bondDuration(
      bondOf(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction),
      yield_rate,
    );
    return [[d.macaulay, d.modified, d.convexity, d.priceChange1bp]];
  });
}

/**
 * Price of a zero-coupon bond.
 * @customfunction ZERO_COUPON_PRICE
 * @param face Face value, greater than 0.
 * @param yield_rate Yearly yield compounded frequency times a year, above -frequency.
 * @param frequency Integer compounding periods a year, at least 1.
 * @param years Time to maturity in years, at least 0.
 * @returns Price in face currency units.
 */
export function zero_coupon_price(
  face: number,
  yield_rate: number,
  frequency: number,
  years: number,
): number {
  return call(() =>
    engine().f64.zeroCouponPrice(face, yield_rate, integer("frequency", frequency, 1), years),
  );
}

/**
 * Yield of a zero-coupon bond.
 * @customfunction ZERO_COUPON_YIELD
 * @param price Price, greater than 0.
 * @param face Face value, greater than 0.
 * @param frequency Integer compounding periods a year, at least 1.
 * @param years Time to maturity in years, greater than 0.
 * @returns Yearly yield compounded frequency times a year, as a decimal fraction.
 */
export function zero_coupon_yield(
  price: number,
  face: number,
  frequency: number,
  years: number,
): number {
  return call(() =>
    engine().f64.zeroCouponYield(price, face, integer("frequency", frequency, 1), years),
  );
}

/**
 * Whole days from a start date to an end date.
 * @customfunction DAYS_BETWEEN
 * @param year1 Integer start year, 1 through 9999.
 * @param month1 Integer start month, 1 through 12.
 * @param day1 Integer start day of the month.
 * @param year2 Integer end year, 1 through 9999.
 * @param month2 Integer end month, 1 through 12.
 * @param day2 Integer end day of the month.
 * @returns Days; negative when the end is before the start.
 */
export function days_between(
  year1: number,
  month1: number,
  day1: number,
  year2: number,
  month2: number,
  day2: number,
): number {
  return call(() => engine().f64.daysBetween([year1, month1, day1], [year2, month2, day2]));
}

/**
 * Day count fraction of a period, from a convention number 0 through 5.
 * @customfunction DAY_COUNT_FACTOR
 * @param year1 Integer start year, 1 through 9999.
 * @param month1 Integer start month, 1 through 12.
 * @param day1 Integer start day of the month.
 * @param year2 Integer end year, 1 through 9999, not before the start.
 * @param month2 Integer end month, 1 through 12.
 * @param day2 Integer end day of the month.
 * @param convention Integer 0 for 30/360, 1 for 30E/360, 2 for Actual/360, 3 for Actual/365, 4 for Actual/364, 5 for Actual/Actual ISDA.
 * @returns One row: numerator, denominator, factor in years.
 */
export function day_count_factor(
  year1: number,
  month1: number,
  day1: number,
  year2: number,
  month2: number,
  day2: number,
  convention: number,
): number[][] {
  return call(() => {
    const name = CONVENTIONS[integer("convention", convention, 0, CONVENTIONS.length - 1)];
    const r = engine().f64.dayCountFactor(
      [year1, month1, day1],
      [year2, month2, day2],
      name as "30/360",
    );
    return [[r.numerator, r.denominator, r.factor]];
  });
}

/**
 * Day count fraction of a period by Actual/Actual ICMA.
 * @customfunction DAY_COUNT_FACTOR_ICMA
 * @param year1 Integer start year, 1 through 9999.
 * @param month1 Integer start month, 1 through 12.
 * @param day1 Integer start day of the month.
 * @param year2 Integer end year, 1 through 9999, not before the start.
 * @param month2 Integer end month, 1 through 12.
 * @param day2 Integer end day of the month.
 * @param next_year Integer year of the next coupon date.
 * @param next_month Integer month of the next coupon date.
 * @param next_day Integer day of the next coupon date.
 * @param frequency Integer coupons a year, at least 1.
 * @returns One row: numerator, denominator, factor in years.
 */
export function day_count_factor_icma(
  year1: number,
  month1: number,
  day1: number,
  year2: number,
  month2: number,
  day2: number,
  next_year: number,
  next_month: number,
  next_day: number,
  frequency: number,
): number[][] {
  return call(() => {
    const r = engine().f64.dayCountFactor(
      [year1, month1, day1],
      [year2, month2, day2],
      "Actual/Actual ICMA",
      {
        nextCoupon: [next_year, next_month, next_day],
        frequency: integer("frequency", frequency, 1),
      },
    );
    return [[r.numerator, r.denominator, r.factor]];
  });
}

/**
 * Leap year test by the Gregorian rule.
 * @customfunction IS_LEAP_YEAR
 * @param year Integer year.
 * @returns TRUE for a leap year, FALSE otherwise.
 */
export function is_leap_year(year: number): boolean {
  return call(() => engine().f64.isLeapYear(integer("year", year, -2147483648, 2147483647)));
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
  relations: string[][],
  b: Range,
): (number | string)[][] {
  return call(() => {
    const kind = sense.trim().toLowerCase();
    if (kind !== "max" && kind !== "min") throw badInput("sense", "must be max or min");
    const rel = relations.flat().map((r) => r.trim());
    const result = engine().f64.lpSolve(
      kind,
      c.flat(),
      a.flat(),
      rel as ("<=" | ">=" | "=")[],
      b.flat(),
    );
    const head: (number | string)[][] = [["status", result.status, result.pivots]];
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

/** Exact linear programming with fractions: maximize or minimize c'x for a*x (<=, =, >=) b with x at least 0. The optimum is a fraction in lowest terms.
 * @customfunction LP_SOLVE_EXACT
 * @param sense Text max or min.
 * @param c Range of n objective coefficients, one row or one column; each a whole number or a fraction text such as 3/4.
 * @param a Range of exactly m*n constraint entries, read row by row; each a whole number or a fraction text such as 3/4.
 * @param relations Range of m texts, each <=, = or >=, one row or one column.
 * @param b Range of m right-hand sides, one row or one column; each a whole number or a fraction text such as 3/4.
 * @returns Rows: status and pivots; objective, then one row per x, then one row per dual value, each as label, numerator, denominator. */
export function lp_solve_exact(
  sense: string,
  c: FractionRange,
  a: FractionRange,
  relations: string[][],
  b: FractionRange,
): (number | string)[][] {
  return call(() => {
    const kind = sense.trim().toLowerCase();
    if (kind !== "max" && kind !== "min") throw badInput("sense", "must be max or min");
    const rel = relations.flat().map((r) => r.trim());
    const result = engine().f64.lpSolveExact(
      kind,
      c.flat(),
      a.flat(),
      rel as ("<=" | ">=" | "=")[],
      b.flat(),
    );
    const head: (number | string)[][] = [["status", result.status, result.pivots]];
    if (result.status !== "optimal") return head;
    const row = (label: string, v: { num: number; den: number }): (number | string)[] => [
      label,
      v.num,
      v.den,
    ];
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

/** Convert a financial record to a rectangular label/value spill; dates occupy three columns. */
function recordRows(result: object): (number | string)[][] {
  const rows = Object.entries(result).map(
    ([label, value]: [string, unknown]): (number | string)[] => {
      if (Array.isArray(value)) return [label, ...(value as number[])];
      return [label, typeof value === "boolean" ? Number(value) : (value as number | string)];
    },
  );
  const width = Math.max(...rows.map((row): number => row.length));
  return rows.map((row): (number | string)[] => [
    ...row,
    ...Array<string>(width - row.length).fill(""),
  ]);
}

/** Whole loan summary, with annual rates in percent.
 * @customfunction LOAN_SUMMARY
 * @param principal Positive loan amount in currency units.
 * @param rate_percent_per_year Annual interest rate in percent.
 * @param payments_per_year Payment frequency: 1, 2, 3, 4, 6, 12, 26 or 52.
 * @param payments Positive integer payment count.
 * @param year First payment year as an integer.
 * @param month First payment month, 1 through 12.
 * @param day First payment day, 1 through 31; must form a valid date.
 * @returns Label/value rows: payment, totalPaid, totalInterest, firstInterest, firstPrincipal and lastPayment (year, month, day); blank padding. */
export function loan_summary(
  principal: number,
  rate_percent_per_year: number,
  payments_per_year: number,
  payments: number,
  year: number,
  month: number,
  day: number,
): (number | string)[][] {
  return call(() =>
    recordRows(
      engine().f64.loanSummary({
        principal,
        ratePercentPerYear: rate_percent_per_year,
        paymentsPerYear: integer("payments_per_year", payments_per_year, 1),
        payments: integer("payments", payments, 1),
        firstPayment: [
          integer("year", year, -2147483648, 2147483647),
          integer("month", month, 1, 12),
          integer("day", day, 1, 31),
        ],
      }),
    ),
  );
}

/** Read five loan terms from a row or column. */
function loanTerms(values: Range): import("../../wasm/js/finite-math.js").LoanTerms {
  const flat = values.flat();
  if (flat.length !== 5)
    throw badInput(
      "terms",
      "requires principal, annual percent rate, frequency, payments and fees",
    );
  const [principal, ratePercentPerYear, frequency, payments, fees] = flat as [
    number,
    number,
    number,
    number,
    number,
  ];
  return {
    principal,
    ratePercentPerYear,
    paymentsPerYear: integer("payments_per_year", frequency, 1),
    payments: integer("payments", payments, 1),
    fees,
  };
}

/** Compare loan payments and costs including fees, with differences as second minus first.
 * @customfunction LOAN_COMPARE
 * @param a Five numeric cells: principal, annual percent rate, payments per year, payment count, fees.
 * @param b Five numeric cells for the second loan in the same order.
 * @returns Label/value rows: paymentA, paymentB, totalCostA, totalCostB, paymentDifference, costDifference, cheaper (first, second or equal). */
export function loan_compare(a: Range, b: Range): (number | string)[][] {
  return call(() => recordRows(engine().f64.loanCompare({ a: loanTerms(a), b: loanTerms(b) })));
}

/** Effect of a fixed extra payment on loan duration and interest.
 * @customfunction EXTRA_PAYMENT_EFFECT
 * @param principal Positive loan amount in currency units.
 * @param rate_percent_per_year Annual interest rate in percent.
 * @param payments_per_year Payment frequency: 1, 2, 3, 4, 6, 12, 26 or 52.
 * @param payments Positive integer payment count.
 * @param extra_payment Nonnegative additional amount per payment in currency units.
 * @returns Label/value rows: payment, paymentsBefore, paymentsAfter, paymentsSaved, interestBefore, interestAfter, interestSaved and lastPaymentAmount. */
export function extra_payment_effect(
  principal: number,
  rate_percent_per_year: number,
  payments_per_year: number,
  payments: number,
  extra_payment: number,
): (number | string)[][] {
  return call(() =>
    recordRows(
      engine().f64.extraPaymentEffect({
        principal,
        ratePercentPerYear: rate_percent_per_year,
        paymentsPerYear: integer("payments_per_year", payments_per_year, 1),
        payments: integer("payments", payments, 1),
        extraPayment: extra_payment,
      }),
    ),
  );
}

/** Level deposits needed for a savings target, including the starting balance.
 * @customfunction SAVINGS_GOAL
 * @param target Positive target in currency units.
 * @param start_balance Nonnegative starting balance in currency units.
 * @param rate_percent_per_year Annual interest rate in percent.
 * @param deposits_per_year Deposit frequency: 1, 2, 3, 4, 6, 12, 26 or 52.
 * @param deposits Positive integer deposit count.
 * @param when Timing: 0 for period end, 1 for period start.
 * @returns Label/value rows: deposit, totalDeposits, valueOfStart, interestEarned, reachedWithoutDeposits (1 for true, 0 for false). */
export function savings_goal(
  target: number,
  start_balance: number,
  rate_percent_per_year: number,
  deposits_per_year: number,
  deposits: number,
  when: number,
): (number | string)[][] {
  return call(() =>
    recordRows(
      engine().f64.savingsGoal({
        target,
        startBalance: start_balance,
        ratePercentPerYear: rate_percent_per_year,
        depositsPerYear: integer("deposits_per_year", deposits_per_year, 1),
        deposits: integer("deposits", deposits, 1),
        when: timing(when),
      }),
    ),
  );
}

/** Exact simplex tableau trace as a rectangular spill, using zero-based pivot and cell indexes.
 * @customfunction LP_SOLVE_STEPS
 * @param sense Text max or min.
 * @param c Objective coefficients, each an integer or fraction text, in one row or column.
 * @param a Constraint coefficients read row by row, each an integer or fraction text.
 * @param relations Constraint relations: <=, = or >=, one row or column.
 * @param b Right-hand sides, each an integer or fraction text, in one row or column.
 * @returns Eight columns: step (1-based), phase, entering, leaving, row, column, numerator, denominator. Null pivots are blank. First row contains status, pivots and alternativeOptima (1 or 0). */
export function lp_solve_steps(
  sense: string,
  c: FractionRange,
  a: FractionRange,
  relations: string[][],
  b: FractionRange,
): (number | string)[][] {
  return call(() => {
    const kind = sense.trim().toLowerCase();
    if (kind !== "max" && kind !== "min") throw badInput("sense", "must be max or min");
    const rows: (number | string)[][] = [];
    let step = 0;
    const result = engine().f64.lpSolveSteps(
      kind,
      c.flat(),
      a.flat(),
      relations.flat().map((r) => r.trim()) as ("<=" | ">=" | "=")[],
      b.flat(),
      (tableau): void => {
        step++;
        tableau.cells.forEach((cells, i): void => {
          cells.forEach((value, j): void => {
            rows.push([
              step,
              tableau.phase,
              tableau.entering ?? "",
              tableau.leaving ?? "",
              i,
              j,
              value.num,
              value.den,
            ]);
          });
        });
      },
    );
    return [
      [
        "status",
        result.status,
        "pivots",
        result.pivots,
        "alternativeOptima",
        Number(result.alternativeOptima),
        "",
        "",
      ],
      ...rows,
    ];
  });
}
