import { load } from "../../wasm/js/finite-math.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, fn: object): void;
  Error: new (code: string, message: string) => object;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const registrations = {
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
  CONTINUOUS_AMOUNT: functions.continuous_amount,
  EFFECTIVE_RATE: functions.effective_rate,
  NOMINAL_RATE: functions.nominal_rate,
  TIME_TO_MULTIPLE: functions.time_to_multiple,
  DETERMINANT: functions.determinant,
  SOLVE: functions.solve,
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
