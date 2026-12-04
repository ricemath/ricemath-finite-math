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

function timing(when: number): 0 | 1 {
  return integer("when", when, 0, 1) === 0 ? 0 : 1;
}
