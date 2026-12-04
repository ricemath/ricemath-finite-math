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
