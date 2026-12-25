import { FiniteMathError, STATUS } from "../../wasm/js/finite-math.js";
import { call, engine } from "./engine.ts";

/** Date serial numbers of the worksheet as whole day numbers; a time of day is cut off. */
function days(dates: number[][]): number[] {
  return dates.flat().map((d): number => Math.trunc(d));
}

/**
 * Present value of amounts at times in years. The U form NPV_ON_DATES_U also returns the standard deviation, for dates.
 * @customfunction NPV_AT_TIMES
 * @param rate Finite decimal rate per year, greater than -1.
 * @param amounts Range of at least one finite currency amount, read row by row.
 * @param times Range of times in years, one for each amount, each at least 0.
 * @returns Present value in amount currency units.
 */
export function npv_at_times(rate: number, amounts: number[][], times: number[][]): number {
  return call(() => engine().f64.npvDated(rate, amounts.flat(), times.flat()));
}

/**
 * Yearly rate of return of amounts at times in years, the rate nearest to 0 where the present value is 0.
 * @customfunction IRR_AT_TIMES
 * @param amounts Range of finite currency amounts, read row by row; both signs required.
 * @param times Range of times in years, one for each amount, each at least 0.
 * @returns Decimal rate per year, greater than -1.
 */
export function irr_at_times(amounts: number[][], times: number[][]): number {
  return call(() => engine().f64.irrDated(amounts.flat(), times.flat()));
}

/**
 * Present value of amounts on dates, a 365-day year, discounted to the first date. The U form NPV_ON_DATES_U also returns the uncertainty (standard deviation).
 * @customfunction NPV_ON_DATES
 * @param rate Finite decimal rate per year, greater than -1.
 * @param amounts Range of at least one finite currency amount, read row by row.
 * @param dates Range of date serial numbers, one for each amount; none before the first.
 * @returns Present value in amount currency units.
 */
export function npv_on_dates(rate: number, amounts: number[][], dates: number[][]): number {
  return call(() => engine().f64.xnpv(rate, amounts.flat(), days(dates)));
}

/**
 * Present value of amounts on dates with a chosen number of days in a year.
 * @customfunction NPV_ON_DATES_YEAR
 * @param rate Finite decimal rate per year, greater than -1.
 * @param amounts Range of at least one finite currency amount, read row by row.
 * @param dates Range of date serial numbers, one for each amount; none before the first.
 * @param year_days Days in a year, greater than 0, for example 365 or 360.
 * @returns Present value in amount currency units.
 */
export function npv_on_dates_year(
  rate: number,
  amounts: number[][],
  dates: number[][],
  year_days: number,
): number {
  return call(() => engine().f64.xnpvWith(rate, amounts.flat(), days(dates), year_days));
}

/**
 * Yearly rate of return of amounts on dates, the rate nearest to the guess where the present value is 0. The U form IRR_ON_DATES_U also returns the uncertainty (standard deviation).
 * @customfunction IRR_ON_DATES
 * @param amounts Range of finite currency amounts, read row by row; both signs required.
 * @param dates Range of date serial numbers, one for each amount; none before the first.
 * @param guess Finite decimal rate per year, greater than -1; 0.1 is usual.
 * @returns Decimal rate per year, greater than -1.
 */
export function irr_on_dates(amounts: number[][], dates: number[][], guess: number): number {
  return call(() => engine().f64.xirr(amounts.flat(), days(dates), guess));
}

/**
 * All yearly rates of return of amounts on dates between two limits, in one row.
 * @customfunction IRR_ON_DATES_ALL
 * @param amounts Range of finite currency amounts, read row by row; both signs required.
 * @param dates Range of date serial numbers, one for each amount; none before the first.
 * @param low Lowest rate, at least -0.999999.
 * @param high Highest rate, greater than low and at most 1000000.
 * @param max_roots Largest count of rates to give, 1 through 1000.
 * @returns One row of rates, lowest first.
 */
export function irr_on_dates_all(
  amounts: number[][],
  dates: number[][],
  low: number,
  high: number,
  max_roots: number,
): number[][] {
  return call((): number[][] => {
    const roots = engine().f64.xirrAll(amounts.flat(), days(dates), low, high, max_roots);
    if (roots.length === 0) {
      throw new FiniteMathError(STATUS.NO_SOLUTION, "no_solution", "", "no rate found");
    }
    return [Array.from(roots)];
  });
}

/**
 * Uncertainty form of NPV_ON_DATES: present value and its standard deviation, from independent inputs.
 * @customfunction NPV_ON_DATES_U
 * @param rate Finite decimal rate per year, greater than -1.
 * @param rate_std_dev Standard deviation of the rate, at least 0.
 * @param amounts Range of at least one finite currency amount, read row by row.
 * @param amount_std_devs Range of standard deviations, one for each amount, each at least 0.
 * @param dates Range of date serial numbers, one for each amount; none before the first.
 * @returns One row: present value, then its standard deviation, in amount currency units.
 */
export function npv_on_dates_u(
  rate: number,
  rate_std_dev: number,
  amounts: number[][],
  amount_std_devs: number[][],
  dates: number[][],
): number[][] {
  return call((): number[][] => {
    const r = engine().f64.xnpvU(
      rate,
      rate_std_dev,
      amounts.flat(),
      amount_std_devs.flat(),
      days(dates),
    );
    return [[r.value, r.stdDev]];
  });
}

/**
 * Uncertainty form of IRR_ON_DATES: rate of return and its standard deviation, from independent amounts.
 * @customfunction IRR_ON_DATES_U
 * @param amounts Range of finite currency amounts, read row by row; both signs required.
 * @param amount_std_devs Range of standard deviations, one for each amount, each at least 0.
 * @param dates Range of date serial numbers, one for each amount; none before the first.
 * @param guess Finite decimal rate per year, greater than -1; 0.1 is usual.
 * @returns One row: decimal rate per year, then its standard deviation.
 */
export function irr_on_dates_u(
  amounts: number[][],
  amount_std_devs: number[][],
  dates: number[][],
  guess: number,
): number[][] {
  return call((): number[][] => {
    const r = engine().f64.xirrU(amounts.flat(), amount_std_devs.flat(), days(dates), guess);
    return [[r.value, r.stdDev]];
  });
}
