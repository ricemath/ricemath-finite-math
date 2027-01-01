package com.ricemath.finitemath;

import java.time.LocalDate;

/** Result types for the loan and savings methods of {@link FiniteMath}. */
public final class WholeTask {
    private WholeTask() {
    }

    /** The loan with the lower total cost, including fees. */
    public enum Cheaper {
        /** The first loan costs less. */
        FIRST,
        /** The second loan costs less. */
        SECOND,
        /** Both loans have the same total cost. */
        EQUAL
    }

    /**
     * Terms of a loan, with rates in percent a year.
     *
     * @param principal amount borrowed
     * @param ratePercentPerYear nominal rate in percent a year
     * @param paymentsPerYear payments a year
     * @param payments number of payments
     * @param fees fees paid once
     */
    public record LoanTerms(double principal, double ratePercentPerYear, long paymentsPerYear, long payments, double fees) {
    }

    /**
     * Summary of a loan; use schedule for the payment table.
     *
     * @param payment regular payment
     * @param totalPaid sum of payments
     * @param totalInterest sum of interest
     * @param firstInterest interest in the first payment
     * @param firstPrincipal principal in the first payment
     * @param lastDate date of the last payment
     */
    public record LoanSummary(double payment, double totalPaid, double totalInterest, double firstInterest, double firstPrincipal, LocalDate lastDate) {
    }

    /**
     * Comparison of two loans including fees.
     *
     * @param paymentA payment of the first loan
     * @param paymentB payment of the second loan
     * @param totalCostA total cost of the first loan
     * @param totalCostB total cost of the second loan
     * @param paymentDifference second payment minus first payment
     * @param costDifference second cost minus first cost
     * @param cheaper loan with the lower total cost
     */
    public record LoanComparison(double paymentA, double paymentB, double totalCostA, double totalCostB, double paymentDifference, double costDifference, Cheaper cheaper) {
    }

    /**
     * Effect of adding a fixed amount to every payment.
     *
     * @param payment regular payment without the extra amount
     * @param paymentsBefore payments without the extra amount
     * @param paymentsAfter payments with the extra amount
     * @param paymentsSaved number of payments saved
     * @param interestBefore interest without the extra amount
     * @param interestAfter interest with the extra amount
     * @param interestSaved interest saved
     * @param lastPaymentAmount last payment including the extra amount
     */
    public record ExtraPaymentEffect(double payment, long paymentsBefore, long paymentsAfter, long paymentsSaved, double interestBefore, double interestAfter, double interestSaved, double lastPaymentAmount) {
    }

    /**
     * Deposits needed to reach a savings goal.
     *
     * @param deposit deposit each period
     * @param totalDeposits sum of deposits
     * @param valueOfStart future value of the starting balance
     * @param interestEarned interest earned
     * @param reachedWithoutDeposits whether the starting balance alone reaches the goal
     */
    public record SavingsGoal(double deposit, double totalDeposits, double valueOfStart, double interestEarned, boolean reachedWithoutDeposits) {
    }
}
