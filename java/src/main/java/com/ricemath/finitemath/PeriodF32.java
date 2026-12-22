package com.ricemath.finitemath;

/**
 * One payment of a loan table, in single precision.
 *
 * @param number the number of the payment, from 1
 * @param payment the amount paid
 * @param interest the part of the payment that is interest
 * @param principal the part of the payment that reduces the loan
 * @param balance what you still owe after the payment
 */
public record PeriodF32(long number, float payment, float interest, float principal, float balance) {
}
