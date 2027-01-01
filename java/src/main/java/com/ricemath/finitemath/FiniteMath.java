package com.ricemath.finitemath;

import java.time.LocalDate;
import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.Objects;

/**
 * Finite mathematics for loans, savings, interest, depreciation, matrices and Markov chains.
 *
 * <p>Each method calls the C library {@code ricemath_finite_math_capi}. A method that takes {@code double}
 * has an overload that takes {@code float} and calculates in single precision. A method throws
 * {@link FiniteMathException} when the library rejects an input. All methods are static and keep no state,
 * so you can call them from many threads at the same time.</p>
 */
public final class FiniteMath {
    private static final long MAX_SCHEDULE = Integer.MAX_VALUE - 8L;

    private FiniteMath() {
    }

    /**
     * Returns the version of the C library.
     *
     * @return the version text, for example {@code 0.1.2}
     */
    public static String version() {
        return Native.version();
    }

    /**
     * Returns the C name of an error kind, ignoring encoded argument bits.
     *
     * @param code C error kind or encoded error code
     * @return lower case C name, or {@code unknown}
     */
    public static String errorKindName(int code) {
        return Native.name("rm_finite_error_kind_name", code);
    }

    /**
     * Returns the C name of an unencoded status.
     *
     * @param status raw C status; encoded argument codes give {@code unknown}
     * @return lower case C name, including {@code ok} for zero
     */
    public static String statusName(int status) {
        return Native.name("rm_finite_status_name", status);
    }

    /**
     * Gives the payment, totals, first payment parts and last payment date of a loan.
     *
     * @param principal amount borrowed, above zero
     * @param ratePercentPerYear nominal annual rate in percent, from 0 to 1000
     * @param paymentsPerYear frequency: 1, 2, 3, 4, 6, 12, 26 or 52
     * @param payments number of payments, from 1 to 10000
     * @param firstDate date of the first payment; year from 1 to 9999
     * @return the loan summary; use {@link #schedule(double, long, double)} for its table
     * @throws FiniteMathException when the C library rejects an input
     */
    public static WholeTask.LoanSummary loanSummary(double principal, double ratePercentPerYear,
            long paymentsPerYear, long payments, LocalDate firstDate) {
        Objects.requireNonNull(firstDate, "firstDate");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 56);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_loan_summary", "ddiiiiipp", principal, ratePercentPerYear,
                    Native.u32("payments_per_year", paymentsPerYear), Native.u32("payments", payments),
                    firstDate.getYear(), firstDate.getMonthValue(), firstDate.getDayOfMonth(), out, detail);
            Native.check("loanSummary", status, detail);
            return new WholeTask.LoanSummary(out.get(ValueLayout.JAVA_DOUBLE, 0),
                    out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16),
                    out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32),
                    LocalDate.of(out.get(ValueLayout.JAVA_INT, 40), out.get(ValueLayout.JAVA_INT, 44),
                            out.get(ValueLayout.JAVA_INT, 48)));
        }
    }

    private static MemorySegment loanTerms(Arena arena, WholeTask.LoanTerms terms) {
        MemorySegment out = Native.output(arena, 1, 32);
        out.set(ValueLayout.JAVA_DOUBLE, 0, terms.principal());
        out.set(ValueLayout.JAVA_DOUBLE, 8, terms.ratePercentPerYear());
        out.set(ValueLayout.JAVA_INT, 16, Native.u32("payments_per_year", terms.paymentsPerYear()));
        out.set(ValueLayout.JAVA_INT, 20, Native.u32("payments", terms.payments()));
        out.set(ValueLayout.JAVA_DOUBLE, 24, terms.fees());
        return out;
    }

    /**
     * Compares two loans including their fees.
     *
     * @param a terms of the first loan; fees are finite and nonnegative
     * @param b terms of the second loan; the ranges of {@link #loanSummary} apply to both loans
     * @return payments, costs, signed differences and the cheaper loan
     * @throws FiniteMathException when the C library rejects an input
     */
    public static WholeTask.LoanComparison loanCompare(WholeTask.LoanTerms a, WholeTask.LoanTerms b) {
        Objects.requireNonNull(a, "a");
        Objects.requireNonNull(b, "b");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 56);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_loan_compare", "pppp", loanTerms(arena, a),
                    loanTerms(arena, b), out, detail);
            Native.check("loanCompare", status, detail);
            WholeTask.Cheaper cheaper = switch (out.get(ValueLayout.JAVA_INT, 48)) {
                case 0 -> WholeTask.Cheaper.FIRST;
                case 1 -> WholeTask.Cheaper.SECOND;
                case 2 -> WholeTask.Cheaper.EQUAL;
                default -> throw new IllegalStateException("unknown cheaper loan code");
            };
            return new WholeTask.LoanComparison(out.get(ValueLayout.JAVA_DOUBLE, 0),
                    out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16),
                    out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32),
                    out.get(ValueLayout.JAVA_DOUBLE, 40), cheaper);
        }
    }

    /**
     * Gives the savings from adding an extra amount to every loan payment.
     *
     * @param principal amount borrowed, above zero
     * @param ratePercentPerYear nominal annual rate in percent, from 0 to 1000
     * @param paymentsPerYear frequency: 1, 2, 3, 4, 6, 12, 26 or 52
     * @param payments number of payments, from 1 to 10000
     * @param extraPayment finite extra amount, zero or more
     * @return payment counts, interest saved and final payment
     * @throws FiniteMathException when the C library rejects an input
     */
    public static WholeTask.ExtraPaymentEffect extraPaymentEffect(double principal, double ratePercentPerYear,
            long paymentsPerYear, long payments, double extraPayment) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 56);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_extra_payment_effect", "ddiidpp", principal,
                    ratePercentPerYear, Native.u32("payments_per_year", paymentsPerYear),
                    Native.u32("payments", payments), extraPayment, out, detail);
            Native.check("extraPaymentEffect", status, detail);
            return new WholeTask.ExtraPaymentEffect(out.get(ValueLayout.JAVA_DOUBLE, 0),
                    Integer.toUnsignedLong(out.get(ValueLayout.JAVA_INT, 8)),
                    Integer.toUnsignedLong(out.get(ValueLayout.JAVA_INT, 12)),
                    Integer.toUnsignedLong(out.get(ValueLayout.JAVA_INT, 16)),
                    out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32),
                    out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48));
        }
    }

    /**
     * Gives the regular deposit needed to reach a target balance.
     *
     * @param target finite target, above zero
     * @param startBalance finite initial balance, zero or more
     * @param ratePercentPerYear nominal annual rate in percent, from 0 to 1000
     * @param depositsPerYear frequency: 1, 2, 3, 4, 6, 12, 26 or 52
     * @param deposits deposit count, from 1 to 10000
     * @param when whether deposits occur at the start or end of each period
     * @return deposit, totals and whether the goal needs no deposits
     * @throws FiniteMathException when the C library rejects an input
     */
    public static WholeTask.SavingsGoal savingsGoal(double target, double startBalance,
            double ratePercentPerYear, long depositsPerYear, long deposits, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 40);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_savings_goal", "dddiiipp", target, startBalance,
                    ratePercentPerYear, Native.u32("deposits_per_year", depositsPerYear),
                    Native.u32("deposits", deposits), when.value, out, detail);
            Native.check("savingsGoal", status, detail);
            return new WholeTask.SavingsGoal(out.get(ValueLayout.JAVA_DOUBLE, 0),
                    out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16),
                    out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_INT, 32) != 0);
        }
    }

    /**
     * Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of periods; finite, 0 or more
     * @param pmt payment in each period, in your currency; finite
     * @param pv amount at the start, in your currency; finite
     * @param when when the payment is made
     * @return The future value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double fv(double rate, double nper, double pmt, double pv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_fv", "ddddipp", rate, nper, pmt, pv, when.value, out, detail);
            Native.check("fv", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of periods; finite, 0 or more
     * @param pmt payment in each period, in your currency; finite
     * @param pv amount at the start, in your currency; finite
     * @param when when the payment is made
     * @return The future value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float fv(float rate, float nper, float pmt, float pv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_fv_f32", "ffffipp", rate, nper, pmt, pv, when.value, out, detail);
            Native.check("fv", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of periods; finite, 0 or more
     * @param pmt payment in each period; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double pv(double rate, double nper, double pmt, double fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_pv", "ddddipp", rate, nper, pmt, fv, when.value, out, detail);
            Native.check("pv", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of periods; finite, 0 or more
     * @param pmt payment in each period; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float pv(float rate, float nper, float pmt, float fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_pv_f32", "ffffipp", rate, nper, pmt, fv, when.value, out, detail);
            Native.check("pv", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of periods; finite, greater than 0
     * @param pv amount at the start; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The payment in each period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double pmt(double rate, double nper, double pv, double fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_pmt", "ddddipp", rate, nper, pv, fv, when.value, out, detail);
            Native.check("pmt", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of periods; finite, greater than 0
     * @param pv amount at the start; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The payment in each period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float pmt(float rate, float nper, float pv, float fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_pmt_f32", "ffffipp", rate, nper, pv, fv, when.value, out, detail);
            Native.check("pmt", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param pmt payment in each period; finite
     * @param pv amount at the start; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The number of periods. It can have a fraction.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double nper(double rate, double pmt, double pv, double fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_nper", "ddddipp", rate, pmt, pv, fv, when.value, out, detail);
            Native.check("nper", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param pmt payment in each period; finite
     * @param pv amount at the start; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The number of periods. It can have a fraction.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float nper(float rate, float pmt, float pv, float fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_nper_f32", "ffffipp", rate, pmt, pv, fv, when.value, out, detail);
            Native.check("nper", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
     *
     * @param nper number of periods; finite, greater than 0
     * @param pmt payment in each period; finite
     * @param pv amount at the start; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The rate for one period, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double rate(double nper, double pmt, double pv, double fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_rate", "ddddipp", nper, pmt, pv, fv, when.value, out, detail);
            Native.check("rate", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param nper number of periods; finite, greater than 0
     * @param pmt payment in each period; finite
     * @param pv amount at the start; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The rate for one period, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float rate(float nper, float pmt, float pv, float fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_rate_f32", "ffffipp", nper, pmt, pv, fv, when.value, out, detail);
            Native.check("rate", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param per the payment number; a whole number from 1 to {@code nper}
     * @param nper number of periods; finite, greater than 0
     * @param pv loan amount; finite
     * @param fv amount left at the end; finite
     * @param when when the payment is made
     * @return The interest part of payment number {@code per}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double ipmt(double rate, long per, double nper, double pv, double fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_ipmt", "didddipp", rate, Native.u32("per", per), nper, pv, fv, when.value, out, detail);
            Native.check("ipmt", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param per the payment number; a whole number from 1 to {@code nper}
     * @param nper number of periods; finite, greater than 0
     * @param pv loan amount; finite
     * @param fv amount left at the end; finite
     * @param when when the payment is made
     * @return The interest part of payment number {@code per}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float ipmt(float rate, long per, float nper, float pv, float fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_ipmt_f32", "fifffipp", rate, Native.u32("per", per), nper, pv, fv, when.value, out, detail);
            Native.check("ipmt", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param per the payment number; a whole number from 1 to {@code nper}
     * @param nper number of periods; finite, greater than 0
     * @param pv loan amount; finite
     * @param fv amount left at the end; finite
     * @param when when the payment is made
     * @return The principal part of payment number {@code per}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double ppmt(double rate, long per, double nper, double pv, double fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_ppmt", "didddipp", rate, Native.u32("per", per), nper, pv, fv, when.value, out, detail);
            Native.check("ppmt", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param per the payment number; a whole number from 1 to {@code nper}
     * @param nper number of periods; finite, greater than 0
     * @param pv loan amount; finite
     * @param fv amount left at the end; finite
     * @param when when the payment is made
     * @return The principal part of payment number {@code per}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float ppmt(float rate, long per, float nper, float pv, float fv, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_ppmt_f32", "fifffipp", rate, Native.u32("per", per), nper, pv, fv, when.value, out, detail);
            Native.check("ppmt", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
     *
     * @param principal starting amount; finite
     * @param rate decimal rate per time unit; finite
     * @param time number of time units; finite, 0 or more
     * @return The interest earned, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double simpleInterest(double principal, double rate, double time) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_simple_interest", "dddpp", principal, rate, time, out, detail);
            Native.check("simpleInterest", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param principal starting amount; finite
     * @param rate decimal rate per time unit; finite
     * @param time number of time units; finite, 0 or more
     * @return The interest earned, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float simpleInterest(float principal, float rate, float time) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_simple_interest_f32", "fffpp", principal, rate, time, out, detail);
            Native.check("simpleInterest", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how much money you have after interest is added to the amount again and again.
     *
     * @param principal starting amount; finite
     * @param annualRate the annualRate input
     * @param periodsPerYear the periodsPerYear input
     * @param years time in years; finite, 0 or more
     * @return The total amount, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double compoundAmount(double principal, double annualRate, long periodsPerYear, double years) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_compound_amount", "ddidpp", principal, annualRate, Native.u32("periodsPerYear", periodsPerYear), years, out, detail);
            Native.check("compoundAmount", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much money you have after interest is added to the amount again and again.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param principal starting amount; finite
     * @param annualRate the annualRate input
     * @param periodsPerYear the periodsPerYear input
     * @param years time in years; finite, 0 or more
     * @return The total amount, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float compoundAmount(float principal, float annualRate, long periodsPerYear, float years) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_compound_amount_f32", "ffifpp", principal, annualRate, Native.u32("periodsPerYear", periodsPerYear), years, out, detail);
            Native.check("compoundAmount", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how much money you have when interest is added at every moment.
     *
     * @param principal starting amount; finite
     * @param annualRate the annualRate input
     * @param years time in years; finite, 0 or more
     * @return The total amount, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double continuousAmount(double principal, double annualRate, double years) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_continuous_amount", "dddpp", principal, annualRate, years, out, detail);
            Native.check("continuousAmount", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much money you have when interest is added at every moment.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param principal starting amount; finite
     * @param annualRate the annualRate input
     * @param years time in years; finite, 0 or more
     * @return The total amount, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float continuousAmount(float principal, float annualRate, float years) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_continuous_amount_f32", "fffpp", principal, annualRate, years, out, detail);
            Native.check("continuousAmount", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the real yearly rate that you get when interest is added several times a year.
     *
     * @param nominalRate the nominalRate input
     * @param periodsPerYear the periodsPerYear input
     * @return The effective yearly rate, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double effectiveRate(double nominalRate, long periodsPerYear) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_effective_rate", "dipp", nominalRate, Native.u32("periodsPerYear", periodsPerYear), out, detail);
            Native.check("effectiveRate", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the real yearly rate that you get when interest is added several times a year.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param nominalRate the nominalRate input
     * @param periodsPerYear the periodsPerYear input
     * @return The effective yearly rate, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float effectiveRate(float nominalRate, long periodsPerYear) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_effective_rate_f32", "fipp", nominalRate, Native.u32("periodsPerYear", periodsPerYear), out, detail);
            Native.check("effectiveRate", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of {@code effective_rate}.
     *
     * @param effectiveRate the effectiveRate input
     * @param periodsPerYear the periodsPerYear input
     * @return The quoted yearly rate, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double nominalRate(double effectiveRate, long periodsPerYear) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_nominal_rate", "dipp", effectiveRate, Native.u32("periodsPerYear", periodsPerYear), out, detail);
            Native.check("nominalRate", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of {@code effective_rate}.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param effectiveRate the effectiveRate input
     * @param periodsPerYear the periodsPerYear input
     * @return The quoted yearly rate, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float nominalRate(float effectiveRate, long periodsPerYear) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_nominal_rate_f32", "fipp", effectiveRate, Native.u32("periodsPerYear", periodsPerYear), out, detail);
            Native.check("nominalRate", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how long it takes for money to double, triple or grow by any other factor.
     *
     * @param rate decimal rate per time unit; finite, greater than -1
     * @param multiple the growth factor you want (2 means double); finite, greater than 0
     * @return The time, in the time unit of the rate.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double timeToMultiple(double rate, double multiple) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_time_to_multiple", "ddpp", rate, multiple, out, detail);
            Native.check("timeToMultiple", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how long it takes for money to double, triple or grow by any other factor.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per time unit; finite, greater than -1
     * @param multiple the growth factor you want (2 means double); finite, greater than 0
     * @return The time, in the time unit of the rate.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float timeToMultiple(float rate, float multiple) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_time_to_multiple_f32", "ffpp", rate, multiple, out, detail);
            Native.check("timeToMultiple", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you what a series of equal payments is worth today.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double annuityPv(double rate, double nper, double payment, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_annuity_pv", "dddipp", rate, nper, payment, when.value, out, detail);
            Native.check("annuityPv", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you what a series of equal payments is worth today.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float annuityPv(float rate, float nper, float payment, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_annuity_pv_f32", "fffipp", rate, nper, payment, when.value, out, detail);
            Native.check("annuityPv", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how much a series of equal payments grows to by the end.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The future value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double annuityFv(double rate, double nper, double payment, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_annuity_fv", "dddipp", rate, nper, payment, when.value, out, detail);
            Native.check("annuityFv", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much a series of equal payments grows to by the end.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The future value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float annuityFv(float rate, float nper, float payment, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_annuity_fv_f32", "fffipp", rate, nper, payment, when.value, out, detail);
            Native.check("annuityFv", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you what a series of payments is worth today when each payment is larger than the one before.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param growth decimal growth of the payment per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment the first payment; finite
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double growingAnnuityPv(double rate, double growth, double nper, double payment) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_growing_annuity_pv", "ddddpp", rate, growth, nper, payment, out, detail);
            Native.check("growingAnnuityPv", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you what a series of payments is worth today when each payment is larger than the one before.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param growth decimal growth of the payment per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment the first payment; finite
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float growingAnnuityPv(float rate, float growth, float nper, float payment) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_growing_annuity_pv_f32", "ffffpp", rate, growth, nper, payment, out, detail);
            Native.check("growingAnnuityPv", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
     *
     * @param rate decimal rate per period; finite, greater than 0
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double perpetuity(double rate, double payment, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_perpetuity", "ddipp", rate, payment, when.value, out, detail);
            Native.check("perpetuity", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than 0
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float perpetuity(float rate, float payment, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_perpetuity_f32", "ffipp", rate, payment, when.value, out, detail);
            Native.check("perpetuity", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you what a never-ending payment that grows each period is worth today.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param growth decimal growth per period; finite, greater than -1; less than {@code rate}
     * @param payment the first payment; finite
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double growingPerpetuity(double rate, double growth, double payment) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_growing_perpetuity", "dddpp", rate, growth, payment, out, detail);
            Native.check("growingPerpetuity", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you what a never-ending payment that grows each period is worth today.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param growth decimal growth per period; finite, greater than -1; less than {@code rate}
     * @param payment the first payment; finite
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float growingPerpetuity(float rate, float growth, float payment) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_growing_perpetuity_f32", "fffpp", rate, growth, payment, out, detail);
            Native.check("growingPerpetuity", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how much to save in each period to reach a target amount.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, greater than 0
     * @param futureValue the futureValue input
     * @param when when the payment is made
     * @return The payment in each period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double sinkingFundPayment(double rate, double nper, double futureValue, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_sinking_fund_payment", "dddipp", rate, nper, futureValue, when.value, out, detail);
            Native.check("sinkingFundPayment", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much to save in each period to reach a target amount.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, greater than 0
     * @param futureValue the futureValue input
     * @param when when the payment is made
     * @return The payment in each period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float sinkingFundPayment(float rate, float nper, float futureValue, When when) {
        Objects.requireNonNull(when, "when");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_sinking_fund_payment_f32", "fffipp", rate, nper, futureValue, when.value, out, detail);
            Native.check("sinkingFundPayment", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the loss of value of an asset in each period when it loses the same amount every period.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to {@code cost}
     * @param life number of periods; a whole number, 1 or more
     * @return The depreciation of one period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double straightLine(double cost, double salvage, long life) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_straight_line", "ddipp", cost, salvage, Native.u32("life", life), out, detail);
            Native.check("straightLine", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the loss of value of an asset in each period when it loses the same amount every period.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to {@code cost}
     * @param life number of periods; a whole number, 1 or more
     * @return The depreciation of one period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float straightLine(float cost, float salvage, long life) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_straight_line_f32", "ffipp", cost, salvage, Native.u32("life", life), out, detail);
            Native.check("straightLine", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to {@code cost}
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to {@code life}
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double decliningBalance(double cost, double salvage, long life, long period) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_declining_balance", "ddiipp", cost, salvage, Native.u32("life", life), Native.u32("period", period), out, detail);
            Native.check("decliningBalance", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to {@code cost}
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to {@code life}
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float decliningBalance(float cost, float salvage, long life, long period) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_declining_balance_f32", "ffiipp", cost, salvage, Native.u32("life", life), Native.u32("period", period), out, detail);
            Native.check("decliningBalance", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to {@code cost}
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to {@code life}
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double doubleDecliningBalance(double cost, double salvage, long life, long period) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_double_declining_balance", "ddiipp", cost, salvage, Native.u32("life", life), Native.u32("period", period), out, detail);
            Native.check("doubleDecliningBalance", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to {@code cost}
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to {@code life}
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float doubleDecliningBalance(float cost, float salvage, long life, long period) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_double_declining_balance_f32", "ffiipp", cost, salvage, Native.u32("life", life), Native.u32("period", period), out, detail);
            Native.check("doubleDecliningBalance", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the loss of value of an asset in one period when it loses more in the early years.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to {@code cost}
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to {@code life}
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double sumOfYearsDigits(double cost, double salvage, long life, long period) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_sum_of_years_digits", "ddiipp", cost, salvage, Native.u32("life", life), Native.u32("period", period), out, detail);
            Native.check("sumOfYearsDigits", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the loss of value of an asset in one period when it loses more in the early years.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to {@code cost}
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to {@code life}
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float sumOfYearsDigits(float cost, float salvage, long life, long period) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_sum_of_years_digits_f32", "ffiipp", cost, salvage, Native.u32("life", life), Native.u32("period", period), out, detail);
            Native.check("sumOfYearsDigits", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how much you still owe on a loan after some payments.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @param k the number of payments made; a whole number from 0 to {@code nper}
     * @return The balance, in your currency. It is 0 when {@code k} equals {@code nper}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double balanceAfter(double rate, long nper, double principal, long k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_balance_after", "didipp", rate, Native.u32("nper", nper), principal, Native.u32("k", k), out, detail);
            Native.check("balanceAfter", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much you still owe on a loan after some payments.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @param k the number of payments made; a whole number from 0 to {@code nper}
     * @return The balance, in your currency. It is 0 when {@code k} equals {@code nper}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float balanceAfter(float rate, long nper, float principal, long k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_balance_after_f32", "fifipp", rate, Native.u32("nper", nper), principal, Native.u32("k", k), out, detail);
            Native.check("balanceAfter", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you how much interest you pay over the whole life of a loan.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return The total interest, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double totalInterest(double rate, long nper, double principal) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_total_interest", "didpp", rate, Native.u32("nper", nper), principal, out, detail);
            Native.check("totalInterest", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you how much interest you pay over the whole life of a loan.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return The total interest, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float totalInterest(float rate, long nper, float principal) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_total_interest_f32", "fifpp", rate, Native.u32("nper", nper), principal, out, detail);
            Native.check("totalInterest", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the total of all payments of a loan.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return The sum of all payments, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double totalPaid(double rate, long nper, double principal) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_total_paid", "didpp", rate, Native.u32("nper", nper), principal, out, detail);
            Native.check("totalPaid", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the total of all payments of a loan.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return The sum of all payments, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float totalPaid(float rate, long nper, float principal) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_total_paid_f32", "fifpp", rate, Native.u32("nper", nper), principal, out, detail);
            Native.check("totalPaid", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
     *
     * @param rate decimal rate per step; finite, greater than -1
     * @param values the amounts; at least one, all finite
     * @return The net present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double npv(double rate, double[] values) {
        Objects.requireNonNull(values, "values");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment valuesSeg = Native.input(arena, values);
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_npv", "dplpp", rate, valuesSeg, (long) values.length, out, detail);
            Native.check("npv", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per step; finite, greater than -1
     * @param values the amounts; at least one, all finite
     * @return The net present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float npv(float rate, float[] values) {
        Objects.requireNonNull(values, "values");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment valuesSeg = Native.input(arena, values);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_npv_f32", "fplpp", rate, valuesSeg, (long) values.length, out, detail);
            Native.check("npv", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the return of a project: the rate at which its payments and receipts cancel out.
     *
     * @param values the amounts; at least two, all finite, with both a negative and a positive amount
     * @return The internal rate of return per time step, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double irr(double[] values) {
        Objects.requireNonNull(values, "values");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment valuesSeg = Native.input(arena, values);
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_irr", "plpp", valuesSeg, (long) values.length, out, detail);
            Native.check("irr", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the return of a project: the rate at which its payments and receipts cancel out.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param values the amounts; at least two, all finite, with both a negative and a positive amount
     * @return The internal rate of return per time step, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float irr(float[] values) {
        Objects.requireNonNull(values, "values");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment valuesSeg = Native.input(arena, values);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_irr_f32", "plpp", valuesSeg, (long) values.length, out, detail);
            Native.check("irr", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
     *
     * @param values the amounts; at least two, all finite, with both signs
     * @param financeRate the financeRate input
     * @param reinvestRate the reinvestRate input
     * @return The modified internal rate of return per time step.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double mirr(double[] values, double financeRate, double reinvestRate) {
        Objects.requireNonNull(values, "values");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment valuesSeg = Native.input(arena, values);
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_mirr", "plddpp", valuesSeg, (long) values.length, financeRate, reinvestRate, out, detail);
            Native.check("mirr", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param values the amounts; at least two, all finite, with both signs
     * @param financeRate the financeRate input
     * @param reinvestRate the reinvestRate input
     * @return The modified internal rate of return per time step.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float mirr(float[] values, float financeRate, float reinvestRate) {
        Objects.requireNonNull(values, "values");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment valuesSeg = Native.input(arena, values);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_mirr_f32", "plffpp", valuesSeg, (long) values.length, financeRate, reinvestRate, out, detail);
            Native.check("mirr", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Adds two tables of numbers, cell by cell.
     *
     * @param rows the rows input
     * @param cols the cols input
     * @param a the a input
     * @param b the b input
     * @return The sum is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] add(int rows, int cols, double[] a, double[] b) {
        Objects.requireNonNull(a, "a");
        Objects.requireNonNull(b, "b");
        long rowsL = Native.dim("rows", rows);
        long colsL = Native.dim("cols", cols);
        Native.length("a", a.length, rowsL * colsL);
        Native.length("b", b.length, rowsL * colsL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment bSeg = Native.input(arena, b);
            MemorySegment out = Native.output(arena, rowsL * colsL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_add", "llpppp", rowsL, colsL, aSeg, bSeg, out, detail);
            Native.check("add", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Adds two tables of numbers, cell by cell.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rows the rows input
     * @param cols the cols input
     * @param a the a input
     * @param b the b input
     * @return The sum is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] add(int rows, int cols, float[] a, float[] b) {
        Objects.requireNonNull(a, "a");
        Objects.requireNonNull(b, "b");
        long rowsL = Native.dim("rows", rows);
        long colsL = Native.dim("cols", cols);
        Native.length("a", a.length, rowsL * colsL);
        Native.length("b", b.length, rowsL * colsL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment bSeg = Native.input(arena, b);
            MemorySegment out = Native.output(arena, rowsL * colsL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_add_f32", "llpppp", rowsL, colsL, aSeg, bSeg, out, detail);
            Native.check("add", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
     *
     * @param m the m input
     * @param k the k input
     * @param p the p input
     * @param a the a input
     * @param b the b input
     * @return The product is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] multiply(int m, int k, int p, double[] a, double[] b) {
        Objects.requireNonNull(a, "a");
        Objects.requireNonNull(b, "b");
        long mL = Native.dim("m", m);
        long kL = Native.dim("k", k);
        long pL = Native.dim("p", p);
        Native.length("a", a.length, mL * kL);
        Native.length("b", b.length, kL * pL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment bSeg = Native.input(arena, b);
            MemorySegment out = Native.output(arena, mL * pL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_multiply", "lllpppp", mL, kL, pL, aSeg, bSeg, out, detail);
            Native.check("multiply", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param m the m input
     * @param k the k input
     * @param p the p input
     * @param a the a input
     * @param b the b input
     * @return The product is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] multiply(int m, int k, int p, float[] a, float[] b) {
        Objects.requireNonNull(a, "a");
        Objects.requireNonNull(b, "b");
        long mL = Native.dim("m", m);
        long kL = Native.dim("k", k);
        long pL = Native.dim("p", p);
        Native.length("a", a.length, mL * kL);
        Native.length("b", b.length, kL * pL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment bSeg = Native.input(arena, b);
            MemorySegment out = Native.output(arena, mL * pL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_multiply_f32", "lllpppp", mL, kL, pL, aSeg, bSeg, out, detail);
            Native.check("multiply", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Applies a table of numbers to itself several times. Use it to look many steps ahead.
     *
     * @param n the size of the square matrix; 1 or more
     * @param a the matrix; {@code n * n} finite numbers
     * @param e the power; a whole number, 0 or more
     * @return The matrix to the power {@code e} is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] power(int n, double[] a, long e) {
        Objects.requireNonNull(a, "a");
        long nL = Native.dim("n", n);
        Native.length("a", a.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment out = Native.output(arena, nL * nL, 8);
            MemorySegment work = Native.output(arena, 2 * nL * nL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_power", "lpippp", nL, aSeg, Native.u32("e", e), out, work, detail);
            Native.check("power", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Applies a table of numbers to itself several times. Use it to look many steps ahead.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param n the size of the square matrix; 1 or more
     * @param a the matrix; {@code n * n} finite numbers
     * @param e the power; a whole number, 0 or more
     * @return The matrix to the power {@code e} is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] power(int n, float[] a, long e) {
        Objects.requireNonNull(a, "a");
        long nL = Native.dim("n", n);
        Native.length("a", a.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment out = Native.output(arena, nL * nL, 4);
            MemorySegment work = Native.output(arena, 2 * nL * nL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_power_f32", "lpippp", nL, aSeg, Native.u32("e", e), out, work, detail);
            Native.check("power", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
     *
     * @param n the size; 1 or more
     * @param a the matrix; {@code n * n} finite numbers
     * @return The determinant.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double determinant(int n, double[] a) {
        Objects.requireNonNull(a, "a");
        long nL = Native.dim("n", n);
        Native.length("a", a.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment work = Native.output(arena, nL * nL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_determinant", "lpppp", nL, aSeg, work, out, detail);
            Native.check("determinant", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param n the size; 1 or more
     * @param a the matrix; {@code n * n} finite numbers
     * @return The determinant.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float determinant(int n, float[] a) {
        Objects.requireNonNull(a, "a");
        long nL = Native.dim("n", n);
        Native.length("a", a.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment work = Native.output(arena, nL * nL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_determinant_f32", "lpppp", nL, aSeg, work, out, detail);
            Native.check("determinant", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
     *
     * @param n the number of unknowns; 1 or more
     * @param a the coefficient matrix; {@code n * n} finite numbers
     * @param b the right-hand side; {@code n} finite numbers
     * @return The unknowns are written to {@code x}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] solve(int n, double[] a, double[] b) {
        Objects.requireNonNull(a, "a");
        Objects.requireNonNull(b, "b");
        long nL = Native.dim("n", n);
        Native.length("a", a.length, nL * nL);
        Native.length("b", b.length, nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment bSeg = Native.input(arena, b);
            MemorySegment out = Native.output(arena, nL, 8);
            MemorySegment work = Native.output(arena, nL * nL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_solve", "lppppp", nL, aSeg, bSeg, out, work, detail);
            Native.check("solve", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param n the number of unknowns; 1 or more
     * @param a the coefficient matrix; {@code n * n} finite numbers
     * @param b the right-hand side; {@code n} finite numbers
     * @return The unknowns are written to {@code x}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] solve(int n, float[] a, float[] b) {
        Objects.requireNonNull(a, "a");
        Objects.requireNonNull(b, "b");
        long nL = Native.dim("n", n);
        Native.length("a", a.length, nL * nL);
        Native.length("b", b.length, nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment bSeg = Native.input(arena, b);
            MemorySegment out = Native.output(arena, nL, 4);
            MemorySegment work = Native.output(arena, nL * nL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_solve_f32", "lppppp", nL, aSeg, bSeg, out, work, detail);
            Native.check("solve", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Finds the table that undoes another table.
     *
     * @param n the size; 1 or more
     * @param a the matrix; {@code n * n} finite numbers
     * @return The inverse is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] inverse(int n, double[] a) {
        Objects.requireNonNull(a, "a");
        long nL = Native.dim("n", n);
        Native.length("a", a.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment out = Native.output(arena, nL * nL, 8);
            MemorySegment work = Native.output(arena, nL * nL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_inverse", "lpppp", nL, aSeg, out, work, detail);
            Native.check("inverse", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Finds the table that undoes another table.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param n the size; 1 or more
     * @param a the matrix; {@code n * n} finite numbers
     * @return The inverse is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] inverse(int n, float[] a) {
        Objects.requireNonNull(a, "a");
        long nL = Native.dim("n", n);
        Native.length("a", a.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment aSeg = Native.input(arena, a);
            MemorySegment out = Native.output(arena, nL * nL, 4);
            MemorySegment work = Native.output(arena, nL * nL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_inverse_f32", "lpppp", nL, aSeg, out, work, detail);
            Native.check("inverse", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
     *
     * @param n the number of states; 1 or more
     * @param p the matrix; {@code n * n} finite numbers
     * @param tol the allowed error of a row sum; finite, 0 or more
     * @return {@code true} when the matrix is valid, {@code false} when it is not.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static boolean isRowStochastic(int n, double[] p, double tol) {
        Objects.requireNonNull(p, "p");
        long nL = Native.dim("n", n);
        Native.length("p", p.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment pSeg = Native.input(arena, p);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_is_row_stochastic", "lpdpp", nL, pSeg, tol, out, detail);
            Native.check("isRowStochastic", status, detail);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param n the number of states; 1 or more
     * @param p the matrix; {@code n * n} finite numbers
     * @param tol the allowed error of a row sum; finite, 0 or more
     * @return {@code true} when the matrix is valid, {@code false} when it is not.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static boolean isRowStochastic(int n, float[] p, float tol) {
        Objects.requireNonNull(p, "p");
        long nL = Native.dim("n", n);
        Native.length("p", p.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment pSeg = Native.input(arena, p);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_is_row_stochastic_f32", "lpfpp", nL, pSeg, tol, out, detail);
            Native.check("isRowStochastic", status, detail);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
     *
     * @param n the number of states; 1 or more
     * @param p the transition matrix; {@code n * n} finite numbers
     * @param start the chances at the start; {@code n} finite numbers
     * @param steps the number of steps; a whole number, 0 or more
     * @return The chances after {@code steps} are written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] distributionAfter(int n, double[] p, double[] start, long steps) {
        Objects.requireNonNull(p, "p");
        Objects.requireNonNull(start, "start");
        long nL = Native.dim("n", n);
        Native.length("p", p.length, nL * nL);
        Native.length("start", start.length, nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment pSeg = Native.input(arena, p);
            MemorySegment startSeg = Native.input(arena, start);
            MemorySegment out = Native.output(arena, nL, 8);
            MemorySegment work = Native.output(arena, nL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_distribution_after", "lppippp", nL, pSeg, startSeg, Native.u32("steps", steps), out, work, detail);
            Native.check("distributionAfter", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param n the number of states; 1 or more
     * @param p the transition matrix; {@code n * n} finite numbers
     * @param start the chances at the start; {@code n} finite numbers
     * @param steps the number of steps; a whole number, 0 or more
     * @return The chances after {@code steps} are written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] distributionAfter(int n, float[] p, float[] start, long steps) {
        Objects.requireNonNull(p, "p");
        Objects.requireNonNull(start, "start");
        long nL = Native.dim("n", n);
        Native.length("p", p.length, nL * nL);
        Native.length("start", start.length, nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment pSeg = Native.input(arena, p);
            MemorySegment startSeg = Native.input(arena, start);
            MemorySegment out = Native.output(arena, nL, 4);
            MemorySegment work = Native.output(arena, nL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_distribution_after_f32", "lppippp", nL, pSeg, startSeg, Native.u32("steps", steps), out, work, detail);
            Native.check("distributionAfter", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Tells you the long-term share of time in each state, when the chain runs for a very long time.
     *
     * @param n the number of states; 1 or more
     * @param p the transition matrix; {@code n * n} finite numbers
     * @return The long-term chances are written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] stationaryDistribution(int n, double[] p) {
        Objects.requireNonNull(p, "p");
        long nL = Native.dim("n", n);
        Native.length("p", p.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment pSeg = Native.input(arena, p);
            MemorySegment out = Native.output(arena, nL, 8);
            MemorySegment work = Native.output(arena, 2 * nL * nL + nL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_stationary_distribution", "lpppp", nL, pSeg, out, work, detail);
            Native.check("stationaryDistribution", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Tells you the long-term share of time in each state, when the chain runs for a very long time.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param n the number of states; 1 or more
     * @param p the transition matrix; {@code n * n} finite numbers
     * @return The long-term chances are written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] stationaryDistribution(int n, float[] p) {
        Objects.requireNonNull(p, "p");
        long nL = Native.dim("n", n);
        Native.length("p", p.length, nL * nL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment pSeg = Native.input(arena, p);
            MemorySegment out = Native.output(arena, nL, 4);
            MemorySegment work = Native.output(arena, 2 * nL * nL + nL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_stationary_distribution_f32", "lpppp", nL, pSeg, out, work, detail);
            Native.check("stationaryDistribution", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Tells you how often the chain visits each transient state before it stops.
     *
     * @param t the number of transient states; 1 or more
     * @param q the transient matrix; {@code t * t} finite numbers
     * @return The fundamental matrix is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] fundamentalMatrix(int t, double[] q) {
        Objects.requireNonNull(q, "q");
        long tL = Native.dim("t", t);
        Native.length("q", q.length, tL * tL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment qSeg = Native.input(arena, q);
            MemorySegment out = Native.output(arena, tL * tL, 8);
            MemorySegment work = Native.output(arena, 2 * tL * tL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_fundamental_matrix", "lpppp", tL, qSeg, out, work, detail);
            Native.check("fundamentalMatrix", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Tells you how often the chain visits each transient state before it stops.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param t the number of transient states; 1 or more
     * @param q the transient matrix; {@code t * t} finite numbers
     * @return The fundamental matrix is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] fundamentalMatrix(int t, float[] q) {
        Objects.requireNonNull(q, "q");
        long tL = Native.dim("t", t);
        Native.length("q", q.length, tL * tL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment qSeg = Native.input(arena, q);
            MemorySegment out = Native.output(arena, tL * tL, 4);
            MemorySegment work = Native.output(arena, 2 * tL * tL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_fundamental_matrix_f32", "lpppp", tL, qSeg, out, work, detail);
            Native.check("fundamentalMatrix", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Tells you how many steps the chain takes, on average, before it stops, from each transient state.
     *
     * @param t the number of transient states; 1 or more
     * @param q the transient matrix; {@code t * t} finite numbers
     * @return The expected number of steps for each start state is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] expectedSteps(int t, double[] q) {
        Objects.requireNonNull(q, "q");
        long tL = Native.dim("t", t);
        Native.length("q", q.length, tL * tL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment qSeg = Native.input(arena, q);
            MemorySegment out = Native.output(arena, tL, 8);
            MemorySegment work = Native.output(arena, 2 * tL * tL + tL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_expected_steps", "lpppp", tL, qSeg, out, work, detail);
            Native.check("expectedSteps", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Tells you how many steps the chain takes, on average, before it stops, from each transient state.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param t the number of transient states; 1 or more
     * @param q the transient matrix; {@code t * t} finite numbers
     * @return The expected number of steps for each start state is written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] expectedSteps(int t, float[] q) {
        Objects.requireNonNull(q, "q");
        long tL = Native.dim("t", t);
        Native.length("q", q.length, tL * tL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment qSeg = Native.input(arena, q);
            MemorySegment out = Native.output(arena, tL, 4);
            MemorySegment work = Native.output(arena, 2 * tL * tL + tL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_expected_steps_f32", "lpppp", tL, qSeg, out, work, detail);
            Native.check("expectedSteps", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Tells you the chance that the chain ends in each absorbing state, from each start state.
     *
     * @param t the number of transient states; 1 or more
     * @param a the number of absorbing states; 1 or more
     * @param q the transient matrix; {@code t * t} finite numbers
     * @param r the exit matrix; {@code t * a} finite numbers
     * @return The chances are written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] absorptionProbabilities(int t, int a, double[] q, double[] r) {
        Objects.requireNonNull(q, "q");
        Objects.requireNonNull(r, "r");
        long tL = Native.dim("t", t);
        long aL = Native.dim("a", a);
        Native.length("q", q.length, tL * tL);
        Native.length("r", r.length, tL * aL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment qSeg = Native.input(arena, q);
            MemorySegment rSeg = Native.input(arena, r);
            MemorySegment out = Native.output(arena, tL * aL, 8);
            MemorySegment work = Native.output(arena, 3 * tL * tL, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_absorption_probabilities", "llppppp", tL, aL, qSeg, rSeg, out, work, detail);
            Native.check("absorptionProbabilities", status, detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Tells you the chance that the chain ends in each absorbing state, from each start state.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param t the number of transient states; 1 or more
     * @param a the number of absorbing states; 1 or more
     * @param q the transient matrix; {@code t * t} finite numbers
     * @param r the exit matrix; {@code t * a} finite numbers
     * @return The chances are written to {@code out}.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] absorptionProbabilities(int t, int a, float[] q, float[] r) {
        Objects.requireNonNull(q, "q");
        Objects.requireNonNull(r, "r");
        long tL = Native.dim("t", t);
        long aL = Native.dim("a", a);
        Native.length("q", q.length, tL * tL);
        Native.length("r", r.length, tL * aL);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment qSeg = Native.input(arena, q);
            MemorySegment rSeg = Native.input(arena, r);
            MemorySegment out = Native.output(arena, tL * aL, 4);
            MemorySegment work = Native.output(arena, 3 * tL * tL, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_absorption_probabilities_f32", "llppppp", tL, aL, qSeg, rSeg, out, work, detail);
            Native.check("absorptionProbabilities", status, detail);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return one {@link Period} for each payment, in order
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Period[] schedule(double rate, long nper, double principal) {
        int count = Native.u32("nper", nper);
        long records = Integer.toUnsignedLong(count);
        if (records > MAX_SCHEDULE) {
            throw Native.rejected("schedule", "nper", "nper is too large for a Java array");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, records, 40);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_schedule", "didpp", rate, count, principal, out, detail);
            Native.check("schedule", status, detail);
            Period[] result = new Period[(int) records];
            for (int i = 0; i < result.length; i++) {
                long at = i * 40L;
                result[i] = new Period(Integer.toUnsignedLong(out.get(ValueLayout.JAVA_INT, at)),
                        out.get(ValueLayout.JAVA_DOUBLE, at + 8),
                        out.get(ValueLayout.JAVA_DOUBLE, at + 16),
                        out.get(ValueLayout.JAVA_DOUBLE, at + 24),
                        out.get(ValueLayout.JAVA_DOUBLE, at + 32));
            }
            return result;
        }
    }

    /**
     * Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return one {@link PeriodF32} for each payment, in order
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static PeriodF32[] schedule(float rate, long nper, float principal) {
        int count = Native.u32("nper", nper);
        long records = Integer.toUnsignedLong(count);
        if (records > MAX_SCHEDULE) {
            throw Native.rejected("schedule", "nper", "nper is too large for a Java array");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, records, 20);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_schedule_f32", "fifpp", rate, count, principal, out, detail);
            Native.check("schedule", status, detail);
            PeriodF32[] result = new PeriodF32[(int) records];
            for (int i = 0; i < result.length; i++) {
                long at = i * 20L;
                result[i] = new PeriodF32(Integer.toUnsignedLong(out.get(ValueLayout.JAVA_INT, at)),
                        out.get(ValueLayout.JAVA_FLOAT, at + 4),
                        out.get(ValueLayout.JAVA_FLOAT, at + 8),
                        out.get(ValueLayout.JAVA_FLOAT, at + 12),
                        out.get(ValueLayout.JAVA_FLOAT, at + 16));
            }
            return result;
        }
    }
    // BEGIN GENERATED MEASURED (tools/java/gen_measured.py)

    /**
     * Measured form of {@link #fv}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pmt measured input pmt
     * @param pv measured input pv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult fv(Measured rate, Measured nper, Measured pmt, Measured pv, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, nper, pmt, pv);
        return fvPropagate(v, Propagation.stdDevs(rate, nper, pmt, pv), null, when);
    }

    /**
     * Propagates uncertainty of {@link #fv} through {@code rm_finite_fv_propagate}.
     *
     * @param value the real input values, in the plain order (rate, nper, pmt, pv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult fvPropagate(double[] value, double[] stdDev, double[] corr, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "fv", "fv", new String[] {"rate", "nper", "pmt", "pv"},
                value, stdDev, corr, new int[] {when.value});
    }

    /**
     * Measured form of {@link #pv}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pmt measured input pmt
     * @param fv measured input fv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult pv(Measured rate, Measured nper, Measured pmt, Measured fv, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, nper, pmt, fv);
        return pvPropagate(v, Propagation.stdDevs(rate, nper, pmt, fv), null, when);
    }

    /**
     * Propagates uncertainty of {@link #pv} through {@code rm_finite_pv_propagate}.
     *
     * @param value the real input values, in the plain order (rate, nper, pmt, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult pvPropagate(double[] value, double[] stdDev, double[] corr, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "pv", "pv", new String[] {"rate", "nper", "pmt", "fv"},
                value, stdDev, corr, new int[] {when.value});
    }

    /**
     * Measured form of {@link #pmt}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pv measured input pv
     * @param fv measured input fv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult pmt(Measured rate, Measured nper, Measured pv, Measured fv, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, nper, pv, fv);
        return pmtPropagate(v, Propagation.stdDevs(rate, nper, pv, fv), null, when);
    }

    /**
     * Propagates uncertainty of {@link #pmt} through {@code rm_finite_pmt_propagate}.
     *
     * @param value the real input values, in the plain order (rate, nper, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult pmtPropagate(double[] value, double[] stdDev, double[] corr, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "pmt", "pmt", new String[] {"rate", "nper", "pv", "fv"},
                value, stdDev, corr, new int[] {when.value});
    }

    /**
     * Measured form of {@link #nper}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param pmt measured input pmt
     * @param pv measured input pv
     * @param fv measured input fv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult nper(Measured rate, Measured pmt, Measured pv, Measured fv, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, pmt, pv, fv);
        return nperPropagate(v, Propagation.stdDevs(rate, pmt, pv, fv), null, when);
    }

    /**
     * Propagates uncertainty of {@link #nper} through {@code rm_finite_nper_propagate}.
     *
     * @param value the real input values, in the plain order (rate, pmt, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult nperPropagate(double[] value, double[] stdDev, double[] corr, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "nper", "nper", new String[] {"rate", "pmt", "pv", "fv"},
                value, stdDev, corr, new int[] {when.value});
    }

    /**
     * Measured form of {@link #rate}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param nper measured input nper
     * @param pmt measured input pmt
     * @param pv measured input pv
     * @param fv measured input fv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult rate(Measured nper, Measured pmt, Measured pv, Measured fv, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(nper, pmt, pv, fv);
        return ratePropagate(v, Propagation.stdDevs(nper, pmt, pv, fv), null, when);
    }

    /**
     * Propagates uncertainty of {@link #rate} through {@code rm_finite_rate_propagate}.
     *
     * @param value the real input values, in the plain order (nper, pmt, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult ratePropagate(double[] value, double[] stdDev, double[] corr, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "rate", "rate", new String[] {"nper", "pmt", "pv", "fv"},
                value, stdDev, corr, new int[] {when.value});
    }

    /**
     * Measured form of {@link #ipmt}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pv measured input pv
     * @param fv measured input fv
     * @param per the exact selector, not measured
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult ipmt(Measured rate, long per, Measured nper, Measured pv, Measured fv, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, nper, pv, fv);
        return ipmtPropagate(v, Propagation.stdDevs(rate, nper, pv, fv), null, per, when);
    }

    /**
     * Propagates uncertainty of {@link #ipmt} through {@code rm_finite_ipmt_propagate}.
     *
     * @param value the real input values, in the plain order (rate, nper, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param per the exact selector, not measured
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult ipmtPropagate(double[] value, double[] stdDev, double[] corr, long per, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "ipmt", "ipmt", new String[] {"rate", "nper", "pv", "fv"},
                value, stdDev, corr, new int[] {Native.u32("per", per), when.value});
    }

    /**
     * Measured form of {@link #ppmt}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pv measured input pv
     * @param fv measured input fv
     * @param per the exact selector, not measured
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult ppmt(Measured rate, long per, Measured nper, Measured pv, Measured fv, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, nper, pv, fv);
        return ppmtPropagate(v, Propagation.stdDevs(rate, nper, pv, fv), null, per, when);
    }

    /**
     * Propagates uncertainty of {@link #ppmt} through {@code rm_finite_ppmt_propagate}.
     *
     * @param value the real input values, in the plain order (rate, nper, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param per the exact selector, not measured
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult ppmtPropagate(double[] value, double[] stdDev, double[] corr, long per, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "ppmt", "ppmt", new String[] {"rate", "nper", "pv", "fv"},
                value, stdDev, corr, new int[] {Native.u32("per", per), when.value});
    }

    /**
     * Measured form of {@link #simpleInterest}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param principal measured input principal
     * @param rate measured input rate
     * @param time measured input time
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult simpleInterest(Measured principal, Measured rate, Measured time) {
        Objects.requireNonNull(principal, "principal");
        double[] v = Propagation.values(principal, rate, time);
        return simpleInterestPropagate(v, Propagation.stdDevs(principal, rate, time), null);
    }

    /**
     * Propagates uncertainty of {@link #simpleInterest} through {@code rm_finite_simple_interest_propagate}.
     *
     * @param value the real input values, in the plain order (principal, rate, time)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult simpleInterestPropagate(double[] value, double[] stdDev, double[] corr) {
        return Propagation.run(
                "simpleInterest", "simple_interest", new String[] {"principal", "rate", "time"},
                value, stdDev, corr, new int[] {});
    }

    /**
     * Measured form of {@link #compoundAmount}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param principal measured input principal
     * @param annualRate measured input annualRate
     * @param years measured input years
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult compoundAmount(Measured principal, Measured annualRate, long periodsPerYear, Measured years) {
        Objects.requireNonNull(principal, "principal");
        double[] v = Propagation.values(principal, annualRate, years);
        return compoundAmountPropagate(v, Propagation.stdDevs(principal, annualRate, years), null, periodsPerYear);
    }

    /**
     * Propagates uncertainty of {@link #compoundAmount} through {@code rm_finite_compound_amount_propagate}.
     *
     * @param value the real input values, in the plain order (principal, annualRate, years)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult compoundAmountPropagate(double[] value, double[] stdDev, double[] corr, long periodsPerYear) {
        return Propagation.run(
                "compoundAmount", "compound_amount", new String[] {"principal", "annualRate", "years"},
                value, stdDev, corr, new int[] {Native.u32("periodsPerYear", periodsPerYear)});
    }

    /**
     * Measured form of {@link #continuousAmount}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param principal measured input principal
     * @param annualRate measured input annualRate
     * @param years measured input years
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult continuousAmount(Measured principal, Measured annualRate, Measured years) {
        Objects.requireNonNull(principal, "principal");
        double[] v = Propagation.values(principal, annualRate, years);
        return continuousAmountPropagate(v, Propagation.stdDevs(principal, annualRate, years), null);
    }

    /**
     * Propagates uncertainty of {@link #continuousAmount} through {@code rm_finite_continuous_amount_propagate}.
     *
     * @param value the real input values, in the plain order (principal, annualRate, years)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult continuousAmountPropagate(double[] value, double[] stdDev, double[] corr) {
        return Propagation.run(
                "continuousAmount", "continuous_amount", new String[] {"principal", "annualRate", "years"},
                value, stdDev, corr, new int[] {});
    }

    /**
     * Measured form of {@link #effectiveRate}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param nominalRate measured input nominalRate
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult effectiveRate(Measured nominalRate, long periodsPerYear) {
        Objects.requireNonNull(nominalRate, "nominalRate");
        double[] v = Propagation.values(nominalRate);
        return effectiveRatePropagate(v, Propagation.stdDevs(nominalRate), null, periodsPerYear);
    }

    /**
     * Propagates uncertainty of {@link #effectiveRate} through {@code rm_finite_effective_rate_propagate}.
     *
     * @param value the real input values, in the plain order (nominalRate)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult effectiveRatePropagate(double[] value, double[] stdDev, double[] corr, long periodsPerYear) {
        return Propagation.run(
                "effectiveRate", "effective_rate", new String[] {"nominalRate"},
                value, stdDev, corr, new int[] {Native.u32("periodsPerYear", periodsPerYear)});
    }

    /**
     * Measured form of {@link #nominalRate}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param effectiveRate measured input effectiveRate
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult nominalRate(Measured effectiveRate, long periodsPerYear) {
        Objects.requireNonNull(effectiveRate, "effectiveRate");
        double[] v = Propagation.values(effectiveRate);
        return nominalRatePropagate(v, Propagation.stdDevs(effectiveRate), null, periodsPerYear);
    }

    /**
     * Propagates uncertainty of {@link #nominalRate} through {@code rm_finite_nominal_rate_propagate}.
     *
     * @param value the real input values, in the plain order (effectiveRate)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult nominalRatePropagate(double[] value, double[] stdDev, double[] corr, long periodsPerYear) {
        return Propagation.run(
                "nominalRate", "nominal_rate", new String[] {"effectiveRate"},
                value, stdDev, corr, new int[] {Native.u32("periodsPerYear", periodsPerYear)});
    }

    /**
     * Measured form of {@link #timeToMultiple}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param multiple measured input multiple
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult timeToMultiple(Measured rate, Measured multiple) {
        Objects.requireNonNull(rate, "rate");
        double[] v = Propagation.values(rate, multiple);
        return timeToMultiplePropagate(v, Propagation.stdDevs(rate, multiple), null);
    }

    /**
     * Propagates uncertainty of {@link #timeToMultiple} through {@code rm_finite_time_to_multiple_propagate}.
     *
     * @param value the real input values, in the plain order (rate, multiple)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult timeToMultiplePropagate(double[] value, double[] stdDev, double[] corr) {
        return Propagation.run(
                "timeToMultiple", "time_to_multiple", new String[] {"rate", "multiple"},
                value, stdDev, corr, new int[] {});
    }

    /**
     * Measured form of {@link #annuityPv}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param payment measured input payment
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult annuityPv(Measured rate, Measured nper, Measured payment, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, nper, payment);
        return annuityPvPropagate(v, Propagation.stdDevs(rate, nper, payment), null, when);
    }

    /**
     * Propagates uncertainty of {@link #annuityPv} through {@code rm_finite_annuity_pv_propagate}.
     *
     * @param value the real input values, in the plain order (rate, nper, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult annuityPvPropagate(double[] value, double[] stdDev, double[] corr, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "annuityPv", "annuity_pv", new String[] {"rate", "nper", "payment"},
                value, stdDev, corr, new int[] {when.value});
    }

    /**
     * Measured form of {@link #annuityFv}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param payment measured input payment
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult annuityFv(Measured rate, Measured nper, Measured payment, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, nper, payment);
        return annuityFvPropagate(v, Propagation.stdDevs(rate, nper, payment), null, when);
    }

    /**
     * Propagates uncertainty of {@link #annuityFv} through {@code rm_finite_annuity_fv_propagate}.
     *
     * @param value the real input values, in the plain order (rate, nper, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult annuityFvPropagate(double[] value, double[] stdDev, double[] corr, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "annuityFv", "annuity_fv", new String[] {"rate", "nper", "payment"},
                value, stdDev, corr, new int[] {when.value});
    }

    /**
     * Measured form of {@link #growingAnnuityPv}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param growth measured input growth
     * @param nper measured input nper
     * @param payment measured input payment
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult growingAnnuityPv(Measured rate, Measured growth, Measured nper, Measured payment) {
        Objects.requireNonNull(rate, "rate");
        double[] v = Propagation.values(rate, growth, nper, payment);
        return growingAnnuityPvPropagate(v, Propagation.stdDevs(rate, growth, nper, payment), null);
    }

    /**
     * Propagates uncertainty of {@link #growingAnnuityPv} through {@code rm_finite_growing_annuity_pv_propagate}.
     *
     * @param value the real input values, in the plain order (rate, growth, nper, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult growingAnnuityPvPropagate(double[] value, double[] stdDev, double[] corr) {
        return Propagation.run(
                "growingAnnuityPv", "growing_annuity_pv", new String[] {"rate", "growth", "nper", "payment"},
                value, stdDev, corr, new int[] {});
    }

    /**
     * Measured form of {@link #perpetuity}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param payment measured input payment
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult perpetuity(Measured rate, Measured payment, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, payment);
        return perpetuityPropagate(v, Propagation.stdDevs(rate, payment), null, when);
    }

    /**
     * Propagates uncertainty of {@link #perpetuity} through {@code rm_finite_perpetuity_propagate}.
     *
     * @param value the real input values, in the plain order (rate, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult perpetuityPropagate(double[] value, double[] stdDev, double[] corr, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "perpetuity", "perpetuity", new String[] {"rate", "payment"},
                value, stdDev, corr, new int[] {when.value});
    }

    /**
     * Measured form of {@link #growingPerpetuity}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param growth measured input growth
     * @param payment measured input payment
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult growingPerpetuity(Measured rate, Measured growth, Measured payment) {
        Objects.requireNonNull(rate, "rate");
        double[] v = Propagation.values(rate, growth, payment);
        return growingPerpetuityPropagate(v, Propagation.stdDevs(rate, growth, payment), null);
    }

    /**
     * Propagates uncertainty of {@link #growingPerpetuity} through {@code rm_finite_growing_perpetuity_propagate}.
     *
     * @param value the real input values, in the plain order (rate, growth, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult growingPerpetuityPropagate(double[] value, double[] stdDev, double[] corr) {
        return Propagation.run(
                "growingPerpetuity", "growing_perpetuity", new String[] {"rate", "growth", "payment"},
                value, stdDev, corr, new int[] {});
    }

    /**
     * Measured form of {@link #sinkingFundPayment}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param futureValue measured input futureValue
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult sinkingFundPayment(Measured rate, Measured nper, Measured futureValue, When when) {
        Objects.requireNonNull(when, "when");
        double[] v = Propagation.values(rate, nper, futureValue);
        return sinkingFundPaymentPropagate(v, Propagation.stdDevs(rate, nper, futureValue), null, when);
    }

    /**
     * Propagates uncertainty of {@link #sinkingFundPayment} through {@code rm_finite_sinking_fund_payment_propagate}.
     *
     * @param value the real input values, in the plain order (rate, nper, futureValue)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult sinkingFundPaymentPropagate(double[] value, double[] stdDev, double[] corr, When when) {
        Objects.requireNonNull(when, "when");
        return Propagation.run(
                "sinkingFundPayment", "sinking_fund_payment", new String[] {"rate", "nper", "futureValue"},
                value, stdDev, corr, new int[] {when.value});
    }

    /**
     * Measured form of {@link #straightLine}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param cost measured input cost
     * @param salvage measured input salvage
     * @param life the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult straightLine(Measured cost, Measured salvage, long life) {
        Objects.requireNonNull(cost, "cost");
        double[] v = Propagation.values(cost, salvage);
        return straightLinePropagate(v, Propagation.stdDevs(cost, salvage), null, life);
    }

    /**
     * Propagates uncertainty of {@link #straightLine} through {@code rm_finite_straight_line_propagate}.
     *
     * @param value the real input values, in the plain order (cost, salvage)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param life the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult straightLinePropagate(double[] value, double[] stdDev, double[] corr, long life) {
        return Propagation.run(
                "straightLine", "straight_line", new String[] {"cost", "salvage"},
                value, stdDev, corr, new int[] {Native.u32("life", life)});
    }

    /**
     * Measured form of {@link #decliningBalance}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param cost measured input cost
     * @param salvage measured input salvage
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult decliningBalance(Measured cost, Measured salvage, long life, long period) {
        Objects.requireNonNull(cost, "cost");
        double[] v = Propagation.values(cost, salvage);
        return decliningBalancePropagate(v, Propagation.stdDevs(cost, salvage), null, life, period);
    }

    /**
     * Propagates uncertainty of {@link #decliningBalance} through {@code rm_finite_declining_balance_propagate}.
     *
     * @param value the real input values, in the plain order (cost, salvage)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult decliningBalancePropagate(double[] value, double[] stdDev, double[] corr, long life, long period) {
        return Propagation.run(
                "decliningBalance", "declining_balance", new String[] {"cost", "salvage"},
                value, stdDev, corr, new int[] {Native.u32("life", life), Native.u32("period", period)});
    }

    /**
     * Measured form of {@link #doubleDecliningBalance}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param cost measured input cost
     * @param salvage measured input salvage
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult doubleDecliningBalance(Measured cost, Measured salvage, long life, long period) {
        Objects.requireNonNull(cost, "cost");
        double[] v = Propagation.values(cost, salvage);
        return doubleDecliningBalancePropagate(v, Propagation.stdDevs(cost, salvage), null, life, period);
    }

    /**
     * Propagates uncertainty of {@link #doubleDecliningBalance} through {@code rm_finite_double_declining_balance_propagate}.
     *
     * @param value the real input values, in the plain order (cost, salvage)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult doubleDecliningBalancePropagate(double[] value, double[] stdDev, double[] corr, long life, long period) {
        return Propagation.run(
                "doubleDecliningBalance", "double_declining_balance", new String[] {"cost", "salvage"},
                value, stdDev, corr, new int[] {Native.u32("life", life), Native.u32("period", period)});
    }

    /**
     * Measured form of {@link #sumOfYearsDigits}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param cost measured input cost
     * @param salvage measured input salvage
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult sumOfYearsDigits(Measured cost, Measured salvage, long life, long period) {
        Objects.requireNonNull(cost, "cost");
        double[] v = Propagation.values(cost, salvage);
        return sumOfYearsDigitsPropagate(v, Propagation.stdDevs(cost, salvage), null, life, period);
    }

    /**
     * Propagates uncertainty of {@link #sumOfYearsDigits} through {@code rm_finite_sum_of_years_digits_propagate}.
     *
     * @param value the real input values, in the plain order (cost, salvage)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult sumOfYearsDigitsPropagate(double[] value, double[] stdDev, double[] corr, long life, long period) {
        return Propagation.run(
                "sumOfYearsDigits", "sum_of_years_digits", new String[] {"cost", "salvage"},
                value, stdDev, corr, new int[] {Native.u32("life", life), Native.u32("period", period)});
    }

    /**
     * Measured form of {@link #balanceAfter}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param principal measured input principal
     * @param nper the exact selector, not measured
     * @param k the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult balanceAfter(Measured rate, long nper, Measured principal, long k) {
        Objects.requireNonNull(rate, "rate");
        double[] v = Propagation.values(rate, principal);
        return balanceAfterPropagate(v, Propagation.stdDevs(rate, principal), null, nper, k);
    }

    /**
     * Propagates uncertainty of {@link #balanceAfter} through {@code rm_finite_balance_after_propagate}.
     *
     * @param value the real input values, in the plain order (rate, principal)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param nper the exact selector, not measured
     * @param k the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult balanceAfterPropagate(double[] value, double[] stdDev, double[] corr, long nper, long k) {
        return Propagation.run(
                "balanceAfter", "balance_after", new String[] {"rate", "principal"},
                value, stdDev, corr, new int[] {Native.u32("nper", nper), Native.u32("k", k)});
    }

    /**
     * Measured form of {@link #totalInterest}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param principal measured input principal
     * @param nper the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult totalInterest(Measured rate, long nper, Measured principal) {
        Objects.requireNonNull(rate, "rate");
        double[] v = Propagation.values(rate, principal);
        return totalInterestPropagate(v, Propagation.stdDevs(rate, principal), null, nper);
    }

    /**
     * Propagates uncertainty of {@link #totalInterest} through {@code rm_finite_total_interest_propagate}.
     *
     * @param value the real input values, in the plain order (rate, principal)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param nper the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult totalInterestPropagate(double[] value, double[] stdDev, double[] corr, long nper) {
        return Propagation.run(
                "totalInterest", "total_interest", new String[] {"rate", "principal"},
                value, stdDev, corr, new int[] {Native.u32("nper", nper)});
    }

    /**
     * Measured form of {@link #totalPaid}: each real input is a {@link Measured}, in plain order.
     * Use {@link Measured#exact(double)} for an exact input.
     *
     * @param rate measured input rate
     * @param principal measured input principal
     * @param nper the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult totalPaid(Measured rate, long nper, Measured principal) {
        Objects.requireNonNull(rate, "rate");
        double[] v = Propagation.values(rate, principal);
        return totalPaidPropagate(v, Propagation.stdDevs(rate, principal), null, nper);
    }

    /**
     * Propagates uncertainty of {@link #totalPaid} through {@code rm_finite_total_paid_propagate}.
     *
     * @param value the real input values, in the plain order (rate, principal)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or {@code null} for the identity
     * @param nper the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     */
    public static UncertainResult totalPaidPropagate(double[] value, double[] stdDev, double[] corr, long nper) {
        return Propagation.run(
                "totalPaid", "total_paid", new String[] {"rate", "principal"},
                value, stdDev, corr, new int[] {Native.u32("nper", nper)});
    }
    // END GENERATED MEASURED

    /**
     * Prices a bond from its yield.
     *
     * @param face the face value
     * @param couponRate the coupon rate a year
     * @param frequency the coupons a year; 1 or more
     * @param periods the coupons left; 1 or more
     * @param redemption the redemption value
     * @param nextCouponFraction the part of a period to the next coupon; above 0, at most 1
     * @param yieldRate the yield a year, compounded {@code frequency} times a year
     * @return the dirty price, accrued interest and clean price
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Bonds.Price bondPrice(double face, double couponRate, long frequency, long periods, double redemption, double nextCouponFraction, double yieldRate) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 3, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_bond_price", "ddiidddpp", face, couponRate, Native.u32("frequency", frequency), Native.u32("periods", periods), redemption, nextCouponFraction, yieldRate, out, detail);
            Native.check("bondPrice", status, detail);
            return new Bonds.Price(out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2));
        }
    }

    /**
     * Finds the yield of a bond from its dirty price.
     *
     * @param dirtyPrice the dirty price
     * @param face the face value
     * @param couponRate the coupon rate a year
     * @param frequency the coupons a year; 1 or more
     * @param periods the coupons left; 1 or more
     * @param redemption the redemption value
     * @param nextCouponFraction the part of a period to the next coupon; above 0, at most 1
     * @return the yield a year
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double bondYield(double dirtyPrice, double face, double couponRate, long frequency, long periods, double redemption, double nextCouponFraction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_bond_yield", "dddiiddpp", dirtyPrice, face, couponRate, Native.u32("frequency", frequency), Native.u32("periods", periods), redemption, nextCouponFraction, out, detail);
            Native.check("bondYield", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Gives the duration, convexity and one-basis-point price change of a bond.
     *
     * @param face the face value
     * @param couponRate the coupon rate a year
     * @param frequency the coupons a year; 1 or more
     * @param periods the coupons left; 1 or more
     * @param redemption the redemption value
     * @param nextCouponFraction the part of a period to the next coupon; above 0, at most 1
     * @param yieldRate the yield a year
     * @return Macaulay and modified duration, convexity and the price change for one basis point
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Bonds.Duration bondDuration(double face, double couponRate, long frequency, long periods, double redemption, double nextCouponFraction, double yieldRate) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 4, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_bond_duration", "ddiidddpp", face, couponRate, Native.u32("frequency", frequency), Native.u32("periods", periods), redemption, nextCouponFraction, yieldRate, out, detail);
            Native.check("bondDuration", status, detail);
            return new Bonds.Duration(out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2), out.getAtIndex(ValueLayout.JAVA_DOUBLE, 3));
        }
    }

    /**
     * Prices a zero-coupon bond.
     *
     * @param face the face value
     * @param yieldRate the yield a year, compounded {@code frequency} times a year
     * @param frequency the compounding periods a year; 1 or more
     * @param years the years to maturity; 0 or more
     * @return the price
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double zeroCouponPrice(double face, double yieldRate, long frequency, double years) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_zero_coupon_price", "ddidpp", face, yieldRate, Native.u32("frequency", frequency), years, out, detail);
            Native.check("zeroCouponPrice", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Finds the yield of a zero-coupon bond.
     *
     * @param price the price
     * @param face the face value
     * @param frequency the compounding periods a year; 1 or more
     * @param years the years to maturity; above 0
     * @return the yield a year
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double zeroCouponYield(double price, double face, long frequency, double years) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_zero_coupon_yield", "ddidpp", price, face, Native.u32("frequency", frequency), years, out, detail);
            Native.check("zeroCouponYield", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Prices a bond from its yield. This form uses {@code float}.
     *
     * @param face the face value
     * @param couponRate the coupon rate a year
     * @param frequency the coupons a year; 1 or more
     * @param periods the coupons left; 1 or more
     * @param redemption the redemption value
     * @param nextCouponFraction the part of a period to the next coupon; above 0, at most 1
     * @param yieldRate the yield a year, compounded {@code frequency} times a year
     * @return the dirty price, accrued interest and clean price
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Bonds.PriceF32 bondPrice(float face, float couponRate, long frequency, long periods, float redemption, float nextCouponFraction, float yieldRate) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 3, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_bond_price_f32", "ffiifffpp", face, couponRate, Native.u32("frequency", frequency), Native.u32("periods", periods), redemption, nextCouponFraction, yieldRate, out, detail);
            Native.check("bondPrice", status, detail);
            return new Bonds.PriceF32(out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), out.getAtIndex(ValueLayout.JAVA_FLOAT, 2));
        }
    }

    /**
     * Finds the yield of a bond from its dirty price. This form uses {@code float}.
     *
     * @param dirtyPrice the dirty price
     * @param face the face value
     * @param couponRate the coupon rate a year
     * @param frequency the coupons a year; 1 or more
     * @param periods the coupons left; 1 or more
     * @param redemption the redemption value
     * @param nextCouponFraction the part of a period to the next coupon; above 0, at most 1
     * @return the yield a year
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float bondYield(float dirtyPrice, float face, float couponRate, long frequency, long periods, float redemption, float nextCouponFraction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_bond_yield_f32", "fffiiffpp", dirtyPrice, face, couponRate, Native.u32("frequency", frequency), Native.u32("periods", periods), redemption, nextCouponFraction, out, detail);
            Native.check("bondYield", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Gives the duration, convexity and one-basis-point price change of a bond. This form uses {@code float}.
     *
     * @param face the face value
     * @param couponRate the coupon rate a year
     * @param frequency the coupons a year; 1 or more
     * @param periods the coupons left; 1 or more
     * @param redemption the redemption value
     * @param nextCouponFraction the part of a period to the next coupon; above 0, at most 1
     * @param yieldRate the yield a year
     * @return Macaulay and modified duration, convexity and the price change for one basis point
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Bonds.DurationF32 bondDuration(float face, float couponRate, long frequency, long periods, float redemption, float nextCouponFraction, float yieldRate) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 4, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_bond_duration_f32", "ffiifffpp", face, couponRate, Native.u32("frequency", frequency), Native.u32("periods", periods), redemption, nextCouponFraction, yieldRate, out, detail);
            Native.check("bondDuration", status, detail);
            return new Bonds.DurationF32(out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), out.getAtIndex(ValueLayout.JAVA_FLOAT, 2), out.getAtIndex(ValueLayout.JAVA_FLOAT, 3));
        }
    }

    /**
     * Prices a zero-coupon bond. This form uses {@code float}.
     *
     * @param face the face value
     * @param yieldRate the yield a year, compounded {@code frequency} times a year
     * @param frequency the compounding periods a year; 1 or more
     * @param years the years to maturity; 0 or more
     * @return the price
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float zeroCouponPrice(float face, float yieldRate, long frequency, float years) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_zero_coupon_price_f32", "ffifpp", face, yieldRate, Native.u32("frequency", frequency), years, out, detail);
            Native.check("zeroCouponPrice", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Finds the yield of a zero-coupon bond. This form uses {@code float}.
     *
     * @param price the price
     * @param face the face value
     * @param frequency the compounding periods a year; 1 or more
     * @param years the years to maturity; above 0
     * @return the yield a year
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float zeroCouponYield(float price, float face, long frequency, float years) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_zero_coupon_yield_f32", "ffifpp", price, face, Native.u32("frequency", frequency), years, out, detail);
            Native.check("zeroCouponYield", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Gives the part of a year between two dates.
     *
     * @param start the start date as {year, month, day}
     * @param end the end date as {year, month, day}
     * @param convention the convention
     * @param nextCoupon the next coupon date as {year, month, day}; used only by Actual/Actual ICMA, else {@code null}
     * @param frequency the coupons a year; used only by Actual/Actual ICMA
     * @return the exact fraction and its value
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Bonds.DayCount dayCountFactor(int[] start, int[] end, Bonds.Convention convention, int[] nextCoupon, long frequency) {
        int[] next = nextCoupon == null ? new int[] {0, 0, 0} : nextCoupon;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment fraction = Native.output(arena, 2, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_day_count_factor", "iiiiiiiiiiippp", date(start, "start")[0], date(start, "start")[1], date(start, "start")[2], date(end, "end")[0], date(end, "end")[1], date(end, "end")[2], convention.code(), date(next, "nextCoupon")[0], date(next, "nextCoupon")[1], date(next, "nextCoupon")[2], Native.u32("frequency", frequency), out, fraction, detail);
            Native.check("dayCountFactor", status, detail);
            return new Bonds.DayCount(fraction.getAtIndex(ValueLayout.JAVA_LONG, 0), fraction.getAtIndex(ValueLayout.JAVA_LONG, 1), out.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }

    /**
     * Gives the part of a year between two dates. This form uses {@code float} for the value.
     *
     * @param start the start date as {year, month, day}
     * @param end the end date as {year, month, day}
     * @param convention the convention
     * @param nextCoupon the next coupon date as {year, month, day}; used only by Actual/Actual ICMA, else {@code null}
     * @param frequency the coupons a year; used only by Actual/Actual ICMA
     * @return the exact fraction and its value
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Bonds.DayCountF32 dayCountFactorF32(int[] start, int[] end, Bonds.Convention convention, int[] nextCoupon, long frequency) {
        int[] next = nextCoupon == null ? new int[] {0, 0, 0} : nextCoupon;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment fraction = Native.output(arena, 2, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_day_count_factor_f32", "iiiiiiiiiiippp", date(start, "start")[0], date(start, "start")[1], date(start, "start")[2], date(end, "end")[0], date(end, "end")[1], date(end, "end")[2], convention.code(), date(next, "nextCoupon")[0], date(next, "nextCoupon")[1], date(next, "nextCoupon")[2], Native.u32("frequency", frequency), out, fraction, detail);
            Native.check("dayCountFactor", status, detail);
            return new Bonds.DayCountF32(fraction.getAtIndex(ValueLayout.JAVA_LONG, 0), fraction.getAtIndex(ValueLayout.JAVA_LONG, 1), out.get(ValueLayout.JAVA_FLOAT, 0));
        }
    }

    private static int[] date(int[] value, String name) {
        if (value == null || value.length != 3) {
            throw new IllegalArgumentException(name + " must be {year, month, day}");
        }
        return value;
    }

    /**
     * Counts the days from one date to another.
     *
     * @param start the start date as {year, month, day}
     * @param end the end date as {year, month, day}
     * @return the days from start to end; negative when end is earlier
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static long daysBetween(int[] start, int[] end) {
        int[] a = date(start, "start");
        int[] b = date(end, "end");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_days_between", "iiiiiipp", a[0], a[1], a[2], b[0], b[1], b[2], out, detail);
            Native.check("daysBetween", status, detail);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Tells whether a year is a leap year of the Gregorian calendar.
     *
     * @param year the year
     * @return {@code true} for a leap year
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static boolean isLeapYear(int year) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_is_leap_year", "ipp", year, out, detail);
            Native.check("isLeapYear", status, detail);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    // BEGIN DATED CASH FLOWS
    private static long[] days(LocalDate[] dates) {
        Objects.requireNonNull(dates, "dates");
        long[] days = new long[dates.length];
        for (int i = 0; i < dates.length; i++) {
            days[i] = Objects.requireNonNull(dates[i], "dates").toEpochDay();
        }
        return days;
    }

    /**
     * Tells you what cash flows on dates are worth today. Times are in years from the first flow.
     * 
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts; at least one, all finite
     * @param times the time of each amount in years; same length as {@code amounts}
     * @return The net present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double npvDated(double rate, double[] amounts, double[] times) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(times, "times");
        Native.length("times", times.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment t = Native.input(arena, times);
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_npv_dated", "dpplpp", rate, a, t, (long) amounts.length, out, detail);
            Native.check("npvDated", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the yearly return of cash flows whose times are given in years, the rate that makes their value 0.
     * 
     *
     * @param amounts the amounts; one positive and one negative at least
     * @param times the time of each amount in years; same length as {@code amounts}
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double irrDated(double[] amounts, double[] times) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(times, "times");
        Native.length("times", times.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment t = Native.input(arena, times);
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_irr_dated", "pplpp", a, t, (long) amounts.length, out, detail);
            Native.check("irrDated", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you what cash flows on dates are worth today (XNPV, a 365-day year).
     * The days are day numbers; only the differences to the first day count.
     * 
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts; at least one, all finite
     * @param dayNumbers the day of each amount as a whole day number; none before the first
     * @return The present value at the first day.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double xnpv(double rate, double[] amounts, long[] dayNumbers) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xnpv", "dpplpp", rate, a, d, (long) amounts.length, out, detail);
            Native.check("xnpv", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Same as {@link #xnpv(double, double[], long[])} with dates. A date has no time of day.
     * 
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts
     * @param dates the date of each amount
     * @return The present value at the first date.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double xnpv(double rate, double[] amounts, LocalDate[] dates) {
        return xnpv(rate, amounts, days(dates));
    }

    /**
     * Tells you what cash flows on dates are worth today with a year of your own length in days.
     * 
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts
     * @param dayNumbers the day of each amount as a whole day number
     * @param yearDays the number of days in a year; finite, above 0
     * @return The present value at the first day.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double xnpvWith(double rate, double[] amounts, long[] dayNumbers, double yearDays) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xnpv_with", "dppldpp", rate, a, d, (long) amounts.length, yearDays, out, detail);
            Native.check("xnpvWith", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Tells you the yearly return of cash flows on dates (XIRR), the root nearest to the guess.
     * 
     *
     * @param amounts the amounts; one positive and one negative at least
     * @param dayNumbers the day of each amount as a whole day number
     * @param guess the starting rate; 0.1 is usual
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double xirr(double[] amounts, long[] dayNumbers, double guess) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment out = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xirr", "ppldpp", a, d, (long) amounts.length, guess, out, detail);
            Native.check("xirr", status, detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Same as {@link #xirr(double[], long[], double)} with dates. A date has no time of day.
     * 
     *
     * @param amounts the amounts
     * @param dates the date of each amount
     * @param guess the starting rate
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double xirr(double[] amounts, LocalDate[] dates, double guess) {
        return xirr(amounts, days(dates), guess);
    }

    /**
     * Finds every rate between two limits at which cash flows on dates are worth 0. A double root can be missed.
     * 
     *
     * @param amounts the amounts
     * @param dayNumbers the day of each amount as a whole day number
     * @param low the lowest rate; finite
     * @param high the highest rate; above {@code low}
     * @return The rates found, from low to high; an empty array when there is none.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static double[] xirrAll(double[] amounts, long[] dayNumbers, double low, double high) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        int room = 64;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment out = Native.output(arena, room, 8);
            MemorySegment found = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xirr_all", "pplddplpp", a, d, (long) amounts.length, low, high, out, (long) room, found, detail);
            Native.check("xirrAll", status, detail);
            int n = (int) found.get(ValueLayout.JAVA_LONG, 0);
            double[] roots = new double[n];
            MemorySegment.copy(out, ValueLayout.JAVA_DOUBLE, 0, roots, 0, n);
            return roots;
        }
    }

    /**
     * Tells you the present value of cash flows on dates with its standard deviation (first order, independent inputs).
     * 
     *
     * @param rate decimal rate per year
     * @param rateStdDev standard deviation of the rate; 0 or more
     * @param amounts the amounts
     * @param amountStdDevs standard deviation of each amount; same length as {@code amounts}
     * @param dayNumbers the day of each amount as a whole day number
     * @return The value and its standard deviation.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Measured xnpvU(double rate, double rateStdDev, double[] amounts, double[] amountStdDevs, long[] dayNumbers) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(amountStdDevs, "amountStdDevs");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("amount_std_devs", amountStdDevs.length, amounts.length);
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment s = Native.input(arena, amountStdDevs);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment v = Native.output(arena, 1, 8);
            MemorySegment sd = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xnpv_u", "ddpppl" + "ppp", rate, rateStdDev, a, s, d, (long) amounts.length, v, sd, detail);
            Native.check("xnpvU", status, detail);
            return new Measured(v.get(ValueLayout.JAVA_DOUBLE, 0), sd.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }

    /**
     * Tells you the yearly return of cash flows on dates with its standard deviation (first order, independent inputs).
     * 
     *
     * @param amounts the amounts
     * @param amountStdDevs standard deviation of each amount; same length as {@code amounts}
     * @param dayNumbers the day of each amount as a whole day number
     * @param guess the starting rate
     * @return The rate and its standard deviation.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Measured xirrU(double[] amounts, double[] amountStdDevs, long[] dayNumbers, double guess) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(amountStdDevs, "amountStdDevs");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("amount_std_devs", amountStdDevs.length, amounts.length);
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment s = Native.input(arena, amountStdDevs);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment v = Native.output(arena, 1, 8);
            MemorySegment sd = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xirr_u", "pppldppp", a, s, d, (long) amounts.length, guess, v, sd, detail);
            Native.check("xirrU", status, detail);
            return new Measured(v.get(ValueLayout.JAVA_DOUBLE, 0), sd.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }

    /**
     * Tells you what cash flows on dates are worth today. Times are in years from the first flow.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts; at least one, all finite
     * @param times the time of each amount in years; same length as {@code amounts}
     * @return The net present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float npvDated(float rate, float[] amounts, float[] times) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(times, "times");
        Native.length("times", times.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment t = Native.input(arena, times);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_npv_dated_f32", "fpplpp", rate, a, t, (long) amounts.length, out, detail);
            Native.check("npvDated", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the yearly return of cash flows whose times are given in years, the rate that makes their value 0.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param amounts the amounts; one positive and one negative at least
     * @param times the time of each amount in years; same length as {@code amounts}
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float irrDated(float[] amounts, float[] times) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(times, "times");
        Native.length("times", times.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment t = Native.input(arena, times);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_irr_dated_f32", "pplpp", a, t, (long) amounts.length, out, detail);
            Native.check("irrDated", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you what cash flows on dates are worth today (XNPV, a 365-day year).
     * The days are day numbers; only the differences to the first day count.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts; at least one, all finite
     * @param dayNumbers the day of each amount as a whole day number; none before the first
     * @return The present value at the first day.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float xnpv(float rate, float[] amounts, long[] dayNumbers) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xnpv_f32", "fpplpp", rate, a, d, (long) amounts.length, out, detail);
            Native.check("xnpv", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Same as {@link #xnpv(float, float[], long[])} with dates. A date has no time of day.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts
     * @param dates the date of each amount
     * @return The present value at the first date.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float xnpv(float rate, float[] amounts, LocalDate[] dates) {
        return xnpv(rate, amounts, days(dates));
    }

    /**
     * Tells you what cash flows on dates are worth today with a year of your own length in days.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts
     * @param dayNumbers the day of each amount as a whole day number
     * @param yearDays the number of days in a year; finite, above 0
     * @return The present value at the first day.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float xnpvWith(float rate, float[] amounts, long[] dayNumbers, float yearDays) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xnpv_with_f32", "fpplfpp", rate, a, d, (long) amounts.length, yearDays, out, detail);
            Native.check("xnpvWith", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Tells you the yearly return of cash flows on dates (XIRR), the root nearest to the guess.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param amounts the amounts; one positive and one negative at least
     * @param dayNumbers the day of each amount as a whole day number
     * @param guess the starting rate; 0.1 is usual
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float xirr(float[] amounts, long[] dayNumbers, float guess) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment out = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xirr_f32", "pplfpp", a, d, (long) amounts.length, guess, out, detail);
            Native.check("xirr", status, detail);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Same as {@link #xirr(float[], long[], float)} with dates. A date has no time of day.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param amounts the amounts
     * @param dates the date of each amount
     * @param guess the starting rate
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float xirr(float[] amounts, LocalDate[] dates, float guess) {
        return xirr(amounts, days(dates), guess);
    }

    /**
     * Finds every rate between two limits at which cash flows on dates are worth 0. A double root can be missed.
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param amounts the amounts
     * @param dayNumbers the day of each amount as a whole day number
     * @param low the lowest rate; finite
     * @param high the highest rate; above {@code low}
     * @return The rates found, from low to high; an empty array when there is none.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static float[] xirrAll(float[] amounts, long[] dayNumbers, float low, float high) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        int room = 64;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment out = Native.output(arena, room, 4);
            MemorySegment found = Native.output(arena, 1, 8);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xirr_all_f32", "pplffplpp", a, d, (long) amounts.length, low, high, out, (long) room, found, detail);
            Native.check("xirrAll", status, detail);
            int n = (int) found.get(ValueLayout.JAVA_LONG, 0);
            float[] roots = new float[n];
            MemorySegment.copy(out, ValueLayout.JAVA_FLOAT, 0, roots, 0, n);
            return roots;
        }
    }

    /**
     * Tells you the present value of cash flows on dates with its standard deviation (first order, independent inputs).
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param rate decimal rate per year
     * @param rateStdDev standard deviation of the rate; 0 or more
     * @param amounts the amounts
     * @param amountStdDevs standard deviation of each amount; same length as {@code amounts}
     * @param dayNumbers the day of each amount as a whole day number
     * @return The value and its standard deviation.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Measured xnpvU(float rate, float rateStdDev, float[] amounts, float[] amountStdDevs, long[] dayNumbers) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(amountStdDevs, "amountStdDevs");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("amount_std_devs", amountStdDevs.length, amounts.length);
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment s = Native.input(arena, amountStdDevs);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment v = Native.output(arena, 1, 4);
            MemorySegment sd = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xnpv_u_f32", "ffpppl" + "ppp", rate, rateStdDev, a, s, d, (long) amounts.length, v, sd, detail);
            Native.check("xnpvU", status, detail);
            return new Measured(v.get(ValueLayout.JAVA_FLOAT, 0), sd.get(ValueLayout.JAVA_FLOAT, 0));
        }
    }

    /**
     * Tells you the yearly return of cash flows on dates with its standard deviation (first order, independent inputs).
     * <p>This form uses {@code float}; the C library calculates in single precision.</p>
     *
     * @param amounts the amounts
     * @param amountStdDevs standard deviation of each amount; same length as {@code amounts}
     * @param dayNumbers the day of each amount as a whole day number
     * @param guess the starting rate
     * @return The rate and its standard deviation.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     */
    public static Measured xirrU(float[] amounts, float[] amountStdDevs, long[] dayNumbers, float guess) {
        Objects.requireNonNull(amounts, "amounts");
        Objects.requireNonNull(amountStdDevs, "amountStdDevs");
        Objects.requireNonNull(dayNumbers, "dayNumbers");
        Native.length("amount_std_devs", amountStdDevs.length, amounts.length);
        Native.length("day_numbers", dayNumbers.length, amounts.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = Native.input(arena, amounts);
            MemorySegment s = Native.input(arena, amountStdDevs);
            MemorySegment d = Native.input(arena, dayNumbers);
            MemorySegment v = Native.output(arena, 1, 4);
            MemorySegment sd = Native.output(arena, 1, 4);
            MemorySegment detail = Native.detail(arena);
            int status = Native.call("rm_finite_xirr_u_f32", "ppplfppp", a, s, d, (long) amounts.length, guess, v, sd, detail);
            Native.check("xirrU", status, detail);
            return new Measured(v.get(ValueLayout.JAVA_FLOAT, 0), sd.get(ValueLayout.JAVA_FLOAT, 0));
        }
    }
    // END DATED CASH FLOWS
}
