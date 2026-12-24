import { FiniteMathError, STATUS } from "../../wasm/js/finite-math.js";
import type { Measured, MeasuredResult } from "../../wasm/js/finite-math.js";
import { call, engine, integer } from "./engine.ts";
import { period, timing } from "./functions.ts";

/** Pair a value with its standard deviation; an empty cell counts as 0. */
function measured(name: string, value: number, stdDev: unknown): Measured {
  const deviation = stdDev === undefined || stdDev === null || stdDev === "" ? 0 : Number(stdDev);
  if (!Number.isFinite(deviation) || deviation < 0) {
    throw new FiniteMathError(
      STATUS.INVALID_INPUT,
      "invalid_std_dev",
      name,
      "std_dev must be finite and not negative",
    );
  }
  return { value, stdDev: deviation };
}

/** One result row: value, std_dev, note (empty, or the near_limit warning). */
function row(result: MeasuredResult): (number | string)[][] {
  return [[result.value, result.stdDev, result.warnings.join("; ")]];
}

/** Future value with receipts positive and payments negative. With standard deviations: one result row of value, std_dev and note.
 * @customfunction FV_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param pmt Finite signed currency amount per period; received positive, paid negative.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param pmt_std_dev Standard deviation of pmt, in the unit of pmt; an empty cell counts as 0.
 * @param pv_std_dev Standard deviation of pv, in the unit of pv; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function fv_u(
  rate: number,
  nper: number,
  pmt: number,
  pv: number,
  when: number,
  rate_std_dev: number,
  nper_std_dev: number,
  pmt_std_dev: number,
  pv_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.fv(
        measured("rate", rate, rate_std_dev),
        measured("nper", nper, nper_std_dev),
        measured("pmt", pmt, pmt_std_dev),
        measured("pv", pv, pv_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Present value with receipts positive and payments negative. With standard deviations: one result row of value, std_dev and note.
 * @customfunction PV_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param pmt Finite signed currency amount per period; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param pmt_std_dev Standard deviation of pmt, in the unit of pmt; an empty cell counts as 0.
 * @param fv_std_dev Standard deviation of fv, in the unit of fv; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function pv_u(
  rate: number,
  nper: number,
  pmt: number,
  fv: number,
  when: number,
  rate_std_dev: number,
  nper_std_dev: number,
  pmt_std_dev: number,
  fv_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.pv(
        measured("rate", rate, rate_std_dev),
        measured("nper", nper, nper_std_dev),
        measured("pmt", pmt, pmt_std_dev),
        measured("fv", fv, fv_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Level periodic payment with receipts positive and payments negative. With standard deviations: one result row of value, std_dev and note.
 * @customfunction PMT_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, greater than 0.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param pv_std_dev Standard deviation of pv, in the unit of pv; an empty cell counts as 0.
 * @param fv_std_dev Standard deviation of fv, in the unit of fv; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function pmt_u(
  rate: number,
  nper: number,
  pv: number,
  fv: number,
  when: number,
  rate_std_dev: number,
  nper_std_dev: number,
  pv_std_dev: number,
  fv_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.pmt(
        measured("rate", rate, rate_std_dev),
        measured("nper", nper, nper_std_dev),
        measured("pv", pv, pv_std_dev),
        measured("fv", fv, fv_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Payment periods needed to reach a terminal value. With standard deviations: one result row of value, std_dev and note.
 * @customfunction NPER_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param pmt Finite signed currency amount per period; received positive, paid negative.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param pmt_std_dev Standard deviation of pmt, in the unit of pmt; an empty cell counts as 0.
 * @param pv_std_dev Standard deviation of pv, in the unit of pv; an empty cell counts as 0.
 * @param fv_std_dev Standard deviation of fv, in the unit of fv; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function nper_u(
  rate: number,
  pmt: number,
  pv: number,
  fv: number,
  when: number,
  rate_std_dev: number,
  pmt_std_dev: number,
  pv_std_dev: number,
  fv_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.nper(
        measured("rate", rate, rate_std_dev),
        measured("pmt", pmt, pmt_std_dev),
        measured("pv", pv, pv_std_dev),
        measured("fv", fv, fv_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Rate nearest zero among the roots found on the solver grid. With standard deviations: one result row of value, std_dev and note.
 * @customfunction RATE_U
 * @param nper Finite period count, greater than 0.
 * @param pmt Finite signed currency amount per period; received positive, paid negative.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param pmt_std_dev Standard deviation of pmt, in the unit of pmt; an empty cell counts as 0.
 * @param pv_std_dev Standard deviation of pv, in the unit of pv; an empty cell counts as 0.
 * @param fv_std_dev Standard deviation of fv, in the unit of fv; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function rate_u(
  nper: number,
  pmt: number,
  pv: number,
  fv: number,
  when: number,
  nper_std_dev: number,
  pmt_std_dev: number,
  pv_std_dev: number,
  fv_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.rate(
        measured("nper", nper, nper_std_dev),
        measured("pmt", pmt, pmt_std_dev),
        measured("pv", pv, pv_std_dev),
        measured("fv", fv, fv_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Interest portion of a periodic payment, with paid cash negative. With standard deviations: one result row of value, std_dev and note.
 * @customfunction IPMT_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param per Integer payment index, 1 through min(nper, 4294967295).
 * @param nper Finite period count, greater than 0.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param pv_std_dev Standard deviation of pv, in the unit of pv; an empty cell counts as 0.
 * @param fv_std_dev Standard deviation of fv, in the unit of fv; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function ipmt_u(
  rate: number,
  per: number,
  nper: number,
  pv: number,
  fv: number,
  when: number,
  rate_std_dev: number,
  nper_std_dev: number,
  pv_std_dev: number,
  fv_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.ipmt(
        measured("rate", rate, rate_std_dev),
        period(per, nper),
        measured("nper", nper, nper_std_dev),
        measured("pv", pv, pv_std_dev),
        measured("fv", fv, fv_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Principal portion of a periodic payment, with paid cash negative. With standard deviations: one result row of value, std_dev and note.
 * @customfunction PPMT_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param per Integer payment index, 1 through min(nper, 4294967295).
 * @param nper Finite period count, greater than 0.
 * @param pv Finite signed present currency amount; received positive, paid negative.
 * @param fv Finite signed terminal currency amount; received positive, paid negative.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param pv_std_dev Standard deviation of pv, in the unit of pv; an empty cell counts as 0.
 * @param fv_std_dev Standard deviation of fv, in the unit of fv; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function ppmt_u(
  rate: number,
  per: number,
  nper: number,
  pv: number,
  fv: number,
  when: number,
  rate_std_dev: number,
  nper_std_dev: number,
  pv_std_dev: number,
  fv_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.ppmt(
        measured("rate", rate, rate_std_dev),
        period(per, nper),
        measured("nper", nper, nper_std_dev),
        measured("pv", pv, pv_std_dev),
        measured("fv", fv, fv_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Interest earned without compounding. With standard deviations: one result row of value, std_dev and note.
 * @customfunction SIMPLE_INTEREST_U
 * @param principal Finite signed principal in currency units.
 * @param rate Any finite decimal rate per time unit.
 * @param time Finite elapsed time in matching units, at least 0.
 * @param principal_std_dev Standard deviation of principal, in the unit of principal; an empty cell counts as 0.
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param time_std_dev Standard deviation of time, in the unit of time; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function simple_interest_u(
  principal: number,
  rate: number,
  time: number,
  principal_std_dev: number,
  rate_std_dev: number,
  time_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.simpleInterest(
        measured("principal", principal, principal_std_dev),
        measured("rate", rate, rate_std_dev),
        measured("time", time, time_std_dev),
      ),
    ),
  );
}
/** Principal plus periodically compounded interest. With standard deviations: one result row of value, std_dev and note.
 * @customfunction COMPOUND_AMOUNT_U
 * @param principal Finite signed principal in currency units.
 * @param annual_rate Finite nominal annual decimal rate; annual_rate / periods_per_year > -1.
 * @param periods_per_year Integer compounding count per year, 1 through 4294967295.
 * @param years Finite elapsed years, at least 0; fractions accepted.
 * @param principal_std_dev Standard deviation of principal, in the unit of principal; an empty cell counts as 0.
 * @param annual_rate_std_dev Standard deviation of annual_rate, in the unit of annual_rate; an empty cell counts as 0.
 * @param years_std_dev Standard deviation of years, in the unit of years; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function compound_amount_u(
  principal: number,
  annual_rate: number,
  periods_per_year: number,
  years: number,
  principal_std_dev: number,
  annual_rate_std_dev: number,
  years_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.compoundAmount(
        measured("principal", principal, principal_std_dev),
        measured("annual_rate", annual_rate, annual_rate_std_dev),
        integer("periods_per_year", periods_per_year, 1),
        measured("years", years, years_std_dev),
      ),
    ),
  );
}
/** Principal plus continuously compounded interest. With standard deviations: one result row of value, std_dev and note.
 * @customfunction CONTINUOUS_AMOUNT_U
 * @param principal Finite signed principal in currency units.
 * @param annual_rate Any finite continuous annual decimal rate.
 * @param years Finite elapsed years, at least 0.
 * @param principal_std_dev Standard deviation of principal, in the unit of principal; an empty cell counts as 0.
 * @param annual_rate_std_dev Standard deviation of annual_rate, in the unit of annual_rate; an empty cell counts as 0.
 * @param years_std_dev Standard deviation of years, in the unit of years; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function continuous_amount_u(
  principal: number,
  annual_rate: number,
  years: number,
  principal_std_dev: number,
  annual_rate_std_dev: number,
  years_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.continuousAmount(
        measured("principal", principal, principal_std_dev),
        measured("annual_rate", annual_rate, annual_rate_std_dev),
        measured("years", years, years_std_dev),
      ),
    ),
  );
}
/** Convert a nominal annual rate to an effective annual rate. With standard deviations: one result row of value, std_dev and note.
 * @customfunction EFFECTIVE_RATE_U
 * @param nominal_rate Finite annual decimal rate; nominal_rate / periods_per_year > -1.
 * @param periods_per_year Integer compounding count per year, 1 through 4294967295.
 * @param nominal_rate_std_dev Standard deviation of nominal_rate, in the unit of nominal_rate; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function effective_rate_u(
  nominal_rate: number,
  periods_per_year: number,
  nominal_rate_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.effectiveRate(
        measured("nominal_rate", nominal_rate, nominal_rate_std_dev),
        integer("periods_per_year", periods_per_year, 1),
      ),
    ),
  );
}
/** Convert an effective annual rate to a nominal annual rate. With standard deviations: one result row of value, std_dev and note.
 * @customfunction NOMINAL_RATE_U
 * @param effective_rate Finite effective annual decimal rate, greater than -1.
 * @param periods_per_year Integer compounding count per year, 1 through 4294967295.
 * @param effective_rate_std_dev Standard deviation of effective_rate, in the unit of effective_rate; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function nominal_rate_u(
  effective_rate: number,
  periods_per_year: number,
  effective_rate_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.nominalRate(
        measured("effective_rate", effective_rate, effective_rate_std_dev),
        integer("periods_per_year", periods_per_year, 1),
      ),
    ),
  );
}
/** Compounding periods needed to reach a target multiple. With standard deviations: one result row of value, std_dev and note.
 * @customfunction TIME_TO_MULTIPLE_U
 * @param rate Finite decimal rate per period, greater than -1; zero has no finite value.
 * @param multiple Finite positive target-to-start ratio; 2 means doubling.
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param multiple_std_dev Standard deviation of multiple, in the unit of multiple; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function time_to_multiple_u(
  rate: number,
  multiple: number,
  rate_std_dev: number,
  multiple_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.timeToMultiple(
        measured("rate", rate, rate_std_dev),
        measured("multiple", multiple, multiple_std_dev),
      ),
    ),
  );
}
/** Present value of level payments. With standard deviations: one result row of value, std_dev and note.
 * @customfunction ANNUITY_PV_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param payment Finite signed currency amount per period.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param payment_std_dev Standard deviation of payment, in the unit of payment; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function annuity_pv_u(
  rate: number,
  nper: number,
  payment: number,
  when: number,
  rate_std_dev: number,
  nper_std_dev: number,
  payment_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.annuityPv(
        measured("rate", rate, rate_std_dev),
        measured("nper", nper, nper_std_dev),
        measured("payment", payment, payment_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Accumulated value of level payments. With standard deviations: one result row of value, std_dev and note.
 * @customfunction ANNUITY_FV_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param payment Finite signed currency amount per period.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param payment_std_dev Standard deviation of payment, in the unit of payment; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function annuity_fv_u(
  rate: number,
  nper: number,
  payment: number,
  when: number,
  rate_std_dev: number,
  nper_std_dev: number,
  payment_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.annuityFv(
        measured("rate", rate, rate_std_dev),
        measured("nper", nper, nper_std_dev),
        measured("payment", payment, payment_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Present value of growing period-end payments. With standard deviations: one result row of value, std_dev and note.
 * @customfunction GROWING_ANNUITY_PV_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param growth Finite decimal growth rate per payment period, greater than -1.
 * @param nper Finite period count, at least 0.
 * @param payment Finite signed first period-end currency amount.
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param growth_std_dev Standard deviation of growth, in the unit of growth; an empty cell counts as 0.
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param payment_std_dev Standard deviation of payment, in the unit of payment; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function growing_annuity_pv_u(
  rate: number,
  growth: number,
  nper: number,
  payment: number,
  rate_std_dev: number,
  growth_std_dev: number,
  nper_std_dev: number,
  payment_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.growingAnnuityPv(
        measured("rate", rate, rate_std_dev),
        measured("growth", growth, growth_std_dev),
        measured("nper", nper, nper_std_dev),
        measured("payment", payment, payment_std_dev),
      ),
    ),
  );
}
/** Present value of level payments continuing forever. With standard deviations: one result row of value, std_dev and note.
 * @customfunction PERPETUITY_U
 * @param rate Finite decimal rate per payment period, greater than -1; a finite value requires rate > 0.
 * @param payment Finite signed currency amount per period.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param payment_std_dev Standard deviation of payment, in the unit of payment; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function perpetuity_u(
  rate: number,
  payment: number,
  when: number,
  rate_std_dev: number,
  payment_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.perpetuity(
        measured("rate", rate, rate_std_dev),
        measured("payment", payment, payment_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Present value of growing payments continuing forever. With standard deviations: one result row of value, std_dev and note.
 * @customfunction GROWING_PERPETUITY_U
 * @param rate Finite decimal discount rate per payment period, greater than -1; must exceed growth for a finite value.
 * @param growth Finite decimal growth rate per payment period, greater than -1.
 * @param payment Finite signed first period-end currency amount.
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param growth_std_dev Standard deviation of growth, in the unit of growth; an empty cell counts as 0.
 * @param payment_std_dev Standard deviation of payment, in the unit of payment; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function growing_perpetuity_u(
  rate: number,
  growth: number,
  payment: number,
  rate_std_dev: number,
  growth_std_dev: number,
  payment_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.growingPerpetuity(
        measured("rate", rate, rate_std_dev),
        measured("growth", growth, growth_std_dev),
        measured("payment", payment, payment_std_dev),
      ),
    ),
  );
}
/** Level deposit needed for a savings target. With standard deviations: one result row of value, std_dev and note.
 * @customfunction SINKING_FUND_PAYMENT_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Finite positive deposit period count.
 * @param future_value Finite signed target currency amount.
 * @param when Payment timing: 0 = End (period end), 1 = Begin (period start).
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param nper_std_dev Standard deviation of nper, in the unit of nper; an empty cell counts as 0.
 * @param future_value_std_dev Standard deviation of future_value, in the unit of future_value; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function sinking_fund_payment_u(
  rate: number,
  nper: number,
  future_value: number,
  when: number,
  rate_std_dev: number,
  nper_std_dev: number,
  future_value_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.sinkingFundPayment(
        measured("rate", rate, rate_std_dev),
        measured("nper", nper, nper_std_dev),
        measured("future_value", future_value, future_value_std_dev),
        timing(when),
      ),
    ),
  );
}
/** Loan balance after completed payments. With standard deviations: one result row of value, std_dev and note.
 * @customfunction BALANCE_AFTER_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Integer payment count, 1 through 4294967295.
 * @param principal Finite currency amount; either sign is accepted.
 * @param k Integer completed payment count, 0 through nper.
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param principal_std_dev Standard deviation of principal, in the unit of principal; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function balance_after_u(
  rate: number,
  nper: number,
  principal: number,
  k: number,
  rate_std_dev: number,
  principal_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.balanceAfter(
        measured("rate", rate, rate_std_dev),
        integer("nper", nper, 1),
        measured("principal", principal, principal_std_dev),
        integer("k", k, 0, nper),
      ),
    ),
  );
}
/** Lifetime loan interest without currency rounding. With standard deviations: one result row of value, std_dev and note.
 * @customfunction TOTAL_INTEREST_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Integer payment count, 1 through 4294967295.
 * @param principal Finite currency amount; either sign is accepted.
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param principal_std_dev Standard deviation of principal, in the unit of principal; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function total_interest_u(
  rate: number,
  nper: number,
  principal: number,
  rate_std_dev: number,
  principal_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.totalInterest(
        measured("rate", rate, rate_std_dev),
        integer("nper", nper, 1),
        measured("principal", principal, principal_std_dev),
      ),
    ),
  );
}
/** Lifetime loan payments including principal. With standard deviations: one result row of value, std_dev and note.
 * @customfunction TOTAL_PAID_U
 * @param rate Finite decimal rate per payment period, greater than -1.
 * @param nper Integer payment count, 1 through 4294967295.
 * @param principal Finite currency amount; either sign is accepted.
 * @param rate_std_dev Standard deviation of rate, in the unit of rate; an empty cell counts as 0.
 * @param principal_std_dev Standard deviation of principal, in the unit of principal; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function total_paid_u(
  rate: number,
  nper: number,
  principal: number,
  rate_std_dev: number,
  principal_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.totalPaid(
        measured("rate", rate, rate_std_dev),
        integer("nper", nper, 1),
        measured("principal", principal, principal_std_dev),
      ),
    ),
  );
}
/** Constant depreciation per period. With standard deviations: one result row of value, std_dev and note.
 * @customfunction STRAIGHT_LINE_U
 * @param cost Finite positive asset cost in currency units.
 * @param salvage Finite residual currency amount, 0 through cost.
 * @param life Integer asset life in periods, 1 through 4294967295.
 * @param cost_std_dev Standard deviation of cost, in the unit of cost; an empty cell counts as 0.
 * @param salvage_std_dev Standard deviation of salvage, in the unit of salvage; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function straight_line_u(
  cost: number,
  salvage: number,
  life: number,
  cost_std_dev: number,
  salvage_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.straightLine(
        measured("cost", cost, cost_std_dev),
        measured("salvage", salvage, salvage_std_dev),
        integer("life", life, 1),
      ),
    ),
  );
}
/** Fixed declining depreciation without rate rounding. With standard deviations: one result row of value, std_dev and note.
 * @customfunction DECLINING_BALANCE_U
 * @param cost Finite positive asset cost in currency units.
 * @param salvage Finite residual currency amount, 0 through cost.
 * @param life Integer asset life in periods, 1 through 4294967295.
 * @param period Integer period number, 1 through life.
 * @param cost_std_dev Standard deviation of cost, in the unit of cost; an empty cell counts as 0.
 * @param salvage_std_dev Standard deviation of salvage, in the unit of salvage; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function declining_balance_u(
  cost: number,
  salvage: number,
  life: number,
  period: number,
  cost_std_dev: number,
  salvage_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.decliningBalance(
        measured("cost", cost, cost_std_dev),
        measured("salvage", salvage, salvage_std_dev),
        integer("life", life, 1),
        integer("period", period, 1, life),
      ),
    ),
  );
}
/** Double declining depreciation capped to preserve salvage, without a straight-line switch. With standard deviations: one result row of value, std_dev and note.
 * @customfunction DOUBLE_DECLINING_BALANCE_U
 * @param cost Finite positive asset cost in currency units.
 * @param salvage Finite residual currency amount, 0 through cost.
 * @param life Integer asset life in periods, 1 through 4294967295.
 * @param period Integer period number, 1 through life.
 * @param cost_std_dev Standard deviation of cost, in the unit of cost; an empty cell counts as 0.
 * @param salvage_std_dev Standard deviation of salvage, in the unit of salvage; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function double_declining_balance_u(
  cost: number,
  salvage: number,
  life: number,
  period: number,
  cost_std_dev: number,
  salvage_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.doubleDecliningBalance(
        measured("cost", cost, cost_std_dev),
        measured("salvage", salvage, salvage_std_dev),
        integer("life", life, 1),
        integer("period", period, 1, life),
      ),
    ),
  );
}
/** Depreciation weighted by remaining life. With standard deviations: one result row of value, std_dev and note.
 * @customfunction SUM_OF_YEARS_DIGITS_U
 * @param cost Finite positive asset cost in currency units.
 * @param salvage Finite residual currency amount, 0 through cost.
 * @param life Integer asset life in periods, 1 through 4294967295.
 * @param period Integer period number, 1 through life.
 * @param cost_std_dev Standard deviation of cost, in the unit of cost; an empty cell counts as 0.
 * @param salvage_std_dev Standard deviation of salvage, in the unit of salvage; an empty cell counts as 0.
 * @returns One row: value (the plain result), std_dev, note (empty, or the near_limit warning). */
export function sum_of_years_digits_u(
  cost: number,
  salvage: number,
  life: number,
  period: number,
  cost_std_dev: number,
  salvage_std_dev: number,
): (number | string)[][] {
  return call(() =>
    row(
      engine().f64.sumOfYearsDigits(
        measured("cost", cost, cost_std_dev),
        measured("salvage", salvage, salvage_std_dev),
        integer("life", life, 1),
        integer("period", period, 1, life),
      ),
    ),
  );
}
