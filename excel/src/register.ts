import { load } from "../../wasm/js/finite-math.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as dated from "./dated.ts";
import * as functions from "./functions.ts";
import * as uncertain from "./uncertain.ts";
declare const Office: { onReady(callback: () => Promise<void>): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, fn: object): void;
  Error: new (code: string, message: string) => object;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const registrations = {
  LOAN_SUMMARY: functions.loan_summary,
  LOAN_COMPARE: functions.loan_compare,
  EXTRA_PAYMENT_EFFECT: functions.extra_payment_effect,
  SAVINGS_GOAL: functions.savings_goal,
  LP_SOLVE_STEPS: functions.lp_solve_steps,
  SCHEDULE: functions.schedule,
  BALANCE_AFTER: functions.balance_after,
  TOTAL_INTEREST: functions.total_interest,
  TOTAL_PAID: functions.total_paid,
  ANNUITY_PV: functions.annuity_pv,
  ANNUITY_FV: functions.annuity_fv,
  GROWING_ANNUITY_PV: functions.growing_annuity_pv,
  PERPETUITY: functions.perpetuity,
  GROWING_PERPETUITY: functions.growing_perpetuity,
  SINKING_FUND_PAYMENT: functions.sinking_fund_payment,
  NPV: functions.npv,
  IRR: functions.irr,
  MIRR: functions.mirr,
  STRAIGHT_LINE: functions.straight_line,
  DECLINING_BALANCE: functions.declining_balance,
  DOUBLE_DECLINING_BALANCE: functions.double_declining_balance,
  SUM_OF_YEARS_DIGITS: functions.sum_of_years_digits,
  SIMPLE_INTEREST: functions.simple_interest,
  COMPOUND_AMOUNT: functions.compound_amount,
  BOND_PRICE: functions.bond_price,
  BOND_YIELD: functions.bond_yield,
  BOND_DURATION: functions.bond_duration,
  ZERO_COUPON_PRICE: functions.zero_coupon_price,
  ZERO_COUPON_YIELD: functions.zero_coupon_yield,
  DAYS_BETWEEN: functions.days_between,
  DAY_COUNT_FACTOR: functions.day_count_factor,
  DAY_COUNT_FACTOR_ICMA: functions.day_count_factor_icma,
  IS_LEAP_YEAR: functions.is_leap_year,
  CONTINUOUS_AMOUNT: functions.continuous_amount,
  EFFECTIVE_RATE: functions.effective_rate,
  NOMINAL_RATE: functions.nominal_rate,
  TIME_TO_MULTIPLE: functions.time_to_multiple,
  DETERMINANT: functions.determinant,
  SOLVE: functions.solve,
  LP_SOLVE: functions.lp_solve,
  LP_SOLVE_EXACT: functions.lp_solve_exact,
  INVERSE: functions.inverse,
  FUNDAMENTAL_MATRIX: functions.fundamental_matrix,
  EXPECTED_STEPS: functions.expected_steps,
  ABSORPTION_PROBABILITIES: functions.absorption_probabilities,
  IS_ROW_STOCHASTIC: functions.is_row_stochastic,
  DISTRIBUTION_AFTER: functions.distribution_after,
  STATIONARY_DISTRIBUTION: functions.stationary_distribution,
  ADD: functions.add,
  MULTIPLY: functions.multiply,
  POWER: functions.power,
  NPER: functions.nper,
  RATE: functions.rate,
  FV: functions.fv,
  PV: functions.pv,
  PMT: functions.pmt,
  IPMT: functions.ipmt,
  PPMT: functions.ppmt,
  FV_U: uncertain.fv_u,
  PV_U: uncertain.pv_u,
  PMT_U: uncertain.pmt_u,
  NPER_U: uncertain.nper_u,
  RATE_U: uncertain.rate_u,
  IPMT_U: uncertain.ipmt_u,
  PPMT_U: uncertain.ppmt_u,
  SIMPLE_INTEREST_U: uncertain.simple_interest_u,
  COMPOUND_AMOUNT_U: uncertain.compound_amount_u,
  CONTINUOUS_AMOUNT_U: uncertain.continuous_amount_u,
  EFFECTIVE_RATE_U: uncertain.effective_rate_u,
  NOMINAL_RATE_U: uncertain.nominal_rate_u,
  TIME_TO_MULTIPLE_U: uncertain.time_to_multiple_u,
  ANNUITY_PV_U: uncertain.annuity_pv_u,
  ANNUITY_FV_U: uncertain.annuity_fv_u,
  GROWING_ANNUITY_PV_U: uncertain.growing_annuity_pv_u,
  PERPETUITY_U: uncertain.perpetuity_u,
  GROWING_PERPETUITY_U: uncertain.growing_perpetuity_u,
  SINKING_FUND_PAYMENT_U: uncertain.sinking_fund_payment_u,
  BALANCE_AFTER_U: uncertain.balance_after_u,
  TOTAL_INTEREST_U: uncertain.total_interest_u,
  TOTAL_PAID_U: uncertain.total_paid_u,
  STRAIGHT_LINE_U: uncertain.straight_line_u,
  DECLINING_BALANCE_U: uncertain.declining_balance_u,
  DOUBLE_DECLINING_BALANCE_U: uncertain.double_declining_balance_u,
  SUM_OF_YEARS_DIGITS_U: uncertain.sum_of_years_digits_u,
  NPV_AT_TIMES: dated.npv_at_times,
  IRR_AT_TIMES: dated.irr_at_times,
  NPV_ON_DATES: dated.npv_on_dates,
  NPV_ON_DATES_YEAR: dated.npv_on_dates_year,
  IRR_ON_DATES: dated.irr_on_dates,
  IRR_ON_DATES_ALL: dated.irr_on_dates_all,
  NPV_ON_DATES_U: dated.npv_on_dates_u,
  IRR_ON_DATES_U: dated.irr_on_dates_u,
};
void Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_finite_math_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`FiniteMath module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = CustomFunctions.ErrorCode;
  const errors = {
    "#NUM!": codes.invalidNumber,
    "#N/A": codes.notAvailable,
    "#VALUE!": codes.invalidValue,
  };
  setErrorFactory((code, message): object => new CustomFunctions.Error(errors[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
