// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.finitemath.kotlin

import com.ricemath.finitemath.Bonds.Convention
import com.ricemath.finitemath.Bonds.DayCount
import com.ricemath.finitemath.Bonds.DayCountF32
import com.ricemath.finitemath.Bonds.Duration
import com.ricemath.finitemath.Bonds.DurationF32
import com.ricemath.finitemath.Bonds.Price
import com.ricemath.finitemath.Bonds.PriceF32
import com.ricemath.finitemath.LinearProgramming.WholeTask.ExtraPaymentEffect
import com.ricemath.finitemath.LinearProgramming.WholeTask.LoanComparison
import com.ricemath.finitemath.LinearProgramming.WholeTask.LoanSummary
import com.ricemath.finitemath.LinearProgramming.WholeTask.LoanTerms
import com.ricemath.finitemath.LinearProgramming.WholeTask.SavingsGoal
import com.ricemath.finitemath.Measured
import com.ricemath.finitemath.Period
import com.ricemath.finitemath.PeriodF32
import com.ricemath.finitemath.UncertainResult
import com.ricemath.finitemath.When
import java.time.LocalDate

/** FiniteMath: named and default arguments over the Java class `FiniteMath`. */
object FiniteMath {
    /**
     * Returns the version of the C library.
     *
     * @return the version text, for example `0.1.2`
     * @see C function: `rm_finite_version`
     */
    fun version(): String = com.ricemath.finitemath.FiniteMath.version()

    /**
     * Returns the C name of an error kind, ignoring encoded argument bits.
     *
     * @param code C error kind or encoded error code
     * @return lower case C name, or `unknown`
     * @see C function: `rm_finite_error_kind_name`
     */
    fun errorKindName(code: Int): String = com.ricemath.finitemath.FiniteMath.errorKindName(code)

    /**
     * Returns the C name of an unencoded status.
     *
     * @param status raw C status; encoded argument codes give `unknown`
     * @return lower case C name, including `ok` for zero
     * @see C function: `rm_finite_status_name`
     */
    fun statusName(status: Int): String = com.ricemath.finitemath.FiniteMath.statusName(status)

    /**
     * Gives the payment, totals, first payment parts and last payment date of a loan.
     *
     * @param principal amount borrowed, above zero
     * @param ratePercentPerYear nominal annual rate in percent, from 0 to 1000
     * @param paymentsPerYear frequency: 1, 2, 3, 4, 6, 12, 26 or 52
     * @param payments number of payments, from 1 to 10000
     * @param firstDate date of the first payment; year from 1 to 9999
     * @return the loan summary; use [schedule] for its table
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_loan_summary`
     */
    fun loanSummary(principal: Double, ratePercentPerYear: Double, paymentsPerYear: Long, payments: Long, firstDate: LocalDate): LoanSummary = com.ricemath.finitemath.FiniteMath.loanSummary(principal, ratePercentPerYear, paymentsPerYear, payments, firstDate)

    /**
     * Compares two loans including their fees.
     *
     * @param a terms of the first loan; fees are finite and nonnegative
     * @param b terms of the second loan; the ranges of [loanSummary] apply to both loans
     * @return payments, costs, signed differences and the cheaper loan
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_loan_compare`
     */
    fun loanCompare(a: LoanTerms, b: LoanTerms): LoanComparison = com.ricemath.finitemath.FiniteMath.loanCompare(a, b)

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
     * @see C function: `rm_finite_extra_payment_effect`
     */
    fun extraPaymentEffect(principal: Double, ratePercentPerYear: Double, paymentsPerYear: Long, payments: Long, extraPayment: Double): ExtraPaymentEffect = com.ricemath.finitemath.FiniteMath.extraPaymentEffect(principal, ratePercentPerYear, paymentsPerYear, payments, extraPayment)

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
     * @see C function: `rm_finite_savings_goal`
     */
    fun savingsGoal(target: Double, startBalance: Double, ratePercentPerYear: Double, depositsPerYear: Long, deposits: Long, `when`: When = When.END): SavingsGoal = com.ricemath.finitemath.FiniteMath.savingsGoal(target, startBalance, ratePercentPerYear, depositsPerYear, deposits, `when`)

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
     * @see C function: `rm_finite_fv`
     */
    fun fv(rate: Double, nper: Double, pmt: Double, pv: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.fv(rate, nper, pmt, pv, `when`)

    /**
     * Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of periods; finite, 0 or more
     * @param pmt payment in each period, in your currency; finite
     * @param pv amount at the start, in your currency; finite
     * @param when when the payment is made
     * @return The future value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_fv_f32`
     */
    fun fv(rate: Float, nper: Float, pmt: Float, pv: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.fv(rate, nper, pmt, pv, `when`)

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
     * @see C function: `rm_finite_pv`
     */
    fun pv(rate: Double, nper: Double, pmt: Double, fv: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.pv(rate, nper, pmt, fv, `when`)

    /**
     * Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of periods; finite, 0 or more
     * @param pmt payment in each period; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_pv_f32`
     */
    fun pv(rate: Float, nper: Float, pmt: Float, fv: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.pv(rate, nper, pmt, fv, `when`)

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
     * @see C function: `rm_finite_pmt`
     */
    fun pmt(rate: Double, nper: Double, pv: Double, fv: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.pmt(rate, nper, pv, fv, `when`)

    /**
     * Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of periods; finite, greater than 0
     * @param pv amount at the start; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The payment in each period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_pmt_f32`
     */
    fun pmt(rate: Float, nper: Float, pv: Float, fv: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.pmt(rate, nper, pv, fv, `when`)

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
     * @see C function: `rm_finite_nper`
     */
    fun nper(rate: Double, pmt: Double, pv: Double, fv: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.nper(rate, pmt, pv, fv, `when`)

    /**
     * Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param pmt payment in each period; finite
     * @param pv amount at the start; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The number of periods. It can have a fraction.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_nper_f32`
     */
    fun nper(rate: Float, pmt: Float, pv: Float, fv: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.nper(rate, pmt, pv, fv, `when`)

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
     * @see C function: `rm_finite_rate`
     */
    fun rate(nper: Double, pmt: Double, pv: Double, fv: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.rate(nper, pmt, pv, fv, `when`)

    /**
     * Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param nper number of periods; finite, greater than 0
     * @param pmt payment in each period; finite
     * @param pv amount at the start; finite
     * @param fv amount at the end; finite
     * @param when when the payment is made
     * @return The rate for one period, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_rate_f32`
     */
    fun rate(nper: Float, pmt: Float, pv: Float, fv: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.rate(nper, pmt, pv, fv, `when`)

    /**
     * Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param per the payment number; a whole number from 1 to `nper`
     * @param nper number of periods; finite, greater than 0
     * @param pv loan amount; finite
     * @param fv amount left at the end; finite
     * @param when when the payment is made
     * @return The interest part of payment number `per`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_ipmt`
     */
    fun ipmt(rate: Double, per: Long, nper: Double, pv: Double, fv: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.ipmt(rate, per, nper, pv, fv, `when`)

    /**
     * Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param per the payment number; a whole number from 1 to `nper`
     * @param nper number of periods; finite, greater than 0
     * @param pv loan amount; finite
     * @param fv amount left at the end; finite
     * @param when when the payment is made
     * @return The interest part of payment number `per`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_ipmt_f32`
     */
    fun ipmt(rate: Float, per: Long, nper: Float, pv: Float, fv: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.ipmt(rate, per, nper, pv, fv, `when`)

    /**
     * Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param per the payment number; a whole number from 1 to `nper`
     * @param nper number of periods; finite, greater than 0
     * @param pv loan amount; finite
     * @param fv amount left at the end; finite
     * @param when when the payment is made
     * @return The principal part of payment number `per`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_ppmt`
     */
    fun ppmt(rate: Double, per: Long, nper: Double, pv: Double, fv: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.ppmt(rate, per, nper, pv, fv, `when`)

    /**
     * Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param per the payment number; a whole number from 1 to `nper`
     * @param nper number of periods; finite, greater than 0
     * @param pv loan amount; finite
     * @param fv amount left at the end; finite
     * @param when when the payment is made
     * @return The principal part of payment number `per`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_ppmt_f32`
     */
    fun ppmt(rate: Float, per: Long, nper: Float, pv: Float, fv: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.ppmt(rate, per, nper, pv, fv, `when`)

    /**
     * Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
     *
     * @param principal starting amount; finite
     * @param rate decimal rate per time unit; finite
     * @param time number of time units; finite, 0 or more
     * @return The interest earned, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_simple_interest`
     */
    fun simpleInterest(principal: Double, rate: Double, time: Double): Double = com.ricemath.finitemath.FiniteMath.simpleInterest(principal, rate, time)

    /**
     * Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param principal starting amount; finite
     * @param rate decimal rate per time unit; finite
     * @param time number of time units; finite, 0 or more
     * @return The interest earned, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_simple_interest_f32`
     */
    fun simpleInterest(principal: Float, rate: Float, time: Float): Float = com.ricemath.finitemath.FiniteMath.simpleInterest(principal, rate, time)

    /**
     * Tells you how much money you have after interest is added to the amount again and again.
     *
     * @param principal starting amount; finite
     * @param annualRate the annualRate input
     * @param periodsPerYear the periodsPerYear input
     * @param years time in years; finite, 0 or more
     * @return The total amount, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_compound_amount`
     */
    fun compoundAmount(principal: Double, annualRate: Double, periodsPerYear: Long, years: Double): Double = com.ricemath.finitemath.FiniteMath.compoundAmount(principal, annualRate, periodsPerYear, years)

    /**
     * Tells you how much money you have after interest is added to the amount again and again.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param principal starting amount; finite
     * @param annualRate the annualRate input
     * @param periodsPerYear the periodsPerYear input
     * @param years time in years; finite, 0 or more
     * @return The total amount, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_compound_amount_f32`
     */
    fun compoundAmount(principal: Float, annualRate: Float, periodsPerYear: Long, years: Float): Float = com.ricemath.finitemath.FiniteMath.compoundAmount(principal, annualRate, periodsPerYear, years)

    /**
     * Tells you how much money you have when interest is added at every moment.
     *
     * @param principal starting amount; finite
     * @param annualRate the annualRate input
     * @param years time in years; finite, 0 or more
     * @return The total amount, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_continuous_amount`
     */
    fun continuousAmount(principal: Double, annualRate: Double, years: Double): Double = com.ricemath.finitemath.FiniteMath.continuousAmount(principal, annualRate, years)

    /**
     * Tells you how much money you have when interest is added at every moment.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param principal starting amount; finite
     * @param annualRate the annualRate input
     * @param years time in years; finite, 0 or more
     * @return The total amount, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_continuous_amount_f32`
     */
    fun continuousAmount(principal: Float, annualRate: Float, years: Float): Float = com.ricemath.finitemath.FiniteMath.continuousAmount(principal, annualRate, years)

    /**
     * Tells you the real yearly rate that you get when interest is added several times a year.
     *
     * @param nominalRate the nominalRate input
     * @param periodsPerYear the periodsPerYear input
     * @return The effective yearly rate, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_effective_rate`
     */
    fun effectiveRate(nominalRate: Double, periodsPerYear: Long): Double = com.ricemath.finitemath.FiniteMath.effectiveRate(nominalRate, periodsPerYear)

    /**
     * Tells you the real yearly rate that you get when interest is added several times a year.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param nominalRate the nominalRate input
     * @param periodsPerYear the periodsPerYear input
     * @return The effective yearly rate, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_effective_rate_f32`
     */
    fun effectiveRate(nominalRate: Float, periodsPerYear: Long): Float = com.ricemath.finitemath.FiniteMath.effectiveRate(nominalRate, periodsPerYear)

    /**
     * Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
     *
     * @param effectiveRate the effectiveRate input
     * @param periodsPerYear the periodsPerYear input
     * @return The quoted yearly rate, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_nominal_rate`
     */
    fun nominalRate(effectiveRate: Double, periodsPerYear: Long): Double = com.ricemath.finitemath.FiniteMath.nominalRate(effectiveRate, periodsPerYear)

    /**
     * Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param effectiveRate the effectiveRate input
     * @param periodsPerYear the periodsPerYear input
     * @return The quoted yearly rate, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_nominal_rate_f32`
     */
    fun nominalRate(effectiveRate: Float, periodsPerYear: Long): Float = com.ricemath.finitemath.FiniteMath.nominalRate(effectiveRate, periodsPerYear)

    /**
     * Tells you how long it takes for money to double, triple or grow by any other factor.
     *
     * @param rate decimal rate per time unit; finite, greater than -1
     * @param multiple the growth factor you want (2 means double); finite, greater than 0
     * @return The time, in the time unit of the rate.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_time_to_multiple`
     */
    fun timeToMultiple(rate: Double, multiple: Double): Double = com.ricemath.finitemath.FiniteMath.timeToMultiple(rate, multiple)

    /**
     * Tells you how long it takes for money to double, triple or grow by any other factor.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per time unit; finite, greater than -1
     * @param multiple the growth factor you want (2 means double); finite, greater than 0
     * @return The time, in the time unit of the rate.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_time_to_multiple_f32`
     */
    fun timeToMultiple(rate: Float, multiple: Float): Float = com.ricemath.finitemath.FiniteMath.timeToMultiple(rate, multiple)

    /**
     * Tells you what a series of equal payments is worth today.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_annuity_pv`
     */
    fun annuityPv(rate: Double, nper: Double, payment: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.annuityPv(rate, nper, payment, `when`)

    /**
     * Tells you what a series of equal payments is worth today.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_annuity_pv_f32`
     */
    fun annuityPv(rate: Float, nper: Float, payment: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.annuityPv(rate, nper, payment, `when`)

    /**
     * Tells you how much a series of equal payments grows to by the end.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The future value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_annuity_fv`
     */
    fun annuityFv(rate: Double, nper: Double, payment: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.annuityFv(rate, nper, payment, `when`)

    /**
     * Tells you how much a series of equal payments grows to by the end.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The future value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_annuity_fv_f32`
     */
    fun annuityFv(rate: Float, nper: Float, payment: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.annuityFv(rate, nper, payment, `when`)

    /**
     * Tells you what a series of payments is worth today when each payment is larger than the one before.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param growth decimal growth of the payment per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment the first payment; finite
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_growing_annuity_pv`
     */
    fun growingAnnuityPv(rate: Double, growth: Double, nper: Double, payment: Double): Double = com.ricemath.finitemath.FiniteMath.growingAnnuityPv(rate, growth, nper, payment)

    /**
     * Tells you what a series of payments is worth today when each payment is larger than the one before.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param growth decimal growth of the payment per period; finite, greater than -1
     * @param nper number of payments; finite, 0 or more
     * @param payment the first payment; finite
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_growing_annuity_pv_f32`
     */
    fun growingAnnuityPv(rate: Float, growth: Float, nper: Float, payment: Float): Float = com.ricemath.finitemath.FiniteMath.growingAnnuityPv(rate, growth, nper, payment)

    /**
     * Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
     *
     * @param rate decimal rate per period; finite, greater than 0
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_perpetuity`
     */
    fun perpetuity(rate: Double, payment: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.perpetuity(rate, payment, `when`)

    /**
     * Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than 0
     * @param payment amount of each payment; finite
     * @param when when the payment is made
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_perpetuity_f32`
     */
    fun perpetuity(rate: Float, payment: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.perpetuity(rate, payment, `when`)

    /**
     * Tells you what a never-ending payment that grows each period is worth today.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param growth decimal growth per period; finite, greater than -1; less than `rate`
     * @param payment the first payment; finite
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_growing_perpetuity`
     */
    fun growingPerpetuity(rate: Double, growth: Double, payment: Double): Double = com.ricemath.finitemath.FiniteMath.growingPerpetuity(rate, growth, payment)

    /**
     * Tells you what a never-ending payment that grows each period is worth today.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param growth decimal growth per period; finite, greater than -1; less than `rate`
     * @param payment the first payment; finite
     * @return The present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_growing_perpetuity_f32`
     */
    fun growingPerpetuity(rate: Float, growth: Float, payment: Float): Float = com.ricemath.finitemath.FiniteMath.growingPerpetuity(rate, growth, payment)

    /**
     * Tells you how much to save in each period to reach a target amount.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, greater than 0
     * @param futureValue the futureValue input
     * @param when when the payment is made
     * @return The payment in each period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_sinking_fund_payment`
     */
    fun sinkingFundPayment(rate: Double, nper: Double, futureValue: Double, `when`: When = When.END): Double = com.ricemath.finitemath.FiniteMath.sinkingFundPayment(rate, nper, futureValue, `when`)

    /**
     * Tells you how much to save in each period to reach a target amount.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; finite, greater than 0
     * @param futureValue the futureValue input
     * @param when when the payment is made
     * @return The payment in each period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_sinking_fund_payment_f32`
     */
    fun sinkingFundPayment(rate: Float, nper: Float, futureValue: Float, `when`: When = When.END): Float = com.ricemath.finitemath.FiniteMath.sinkingFundPayment(rate, nper, futureValue, `when`)

    /**
     * Tells you the loss of value of an asset in each period when it loses the same amount every period.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to `cost`
     * @param life number of periods; a whole number, 1 or more
     * @return The depreciation of one period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_straight_line`
     */
    fun straightLine(cost: Double, salvage: Double, life: Long): Double = com.ricemath.finitemath.FiniteMath.straightLine(cost, salvage, life)

    /**
     * Tells you the loss of value of an asset in each period when it loses the same amount every period.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to `cost`
     * @param life number of periods; a whole number, 1 or more
     * @return The depreciation of one period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_straight_line_f32`
     */
    fun straightLine(cost: Float, salvage: Float, life: Long): Float = com.ricemath.finitemath.FiniteMath.straightLine(cost, salvage, life)

    /**
     * Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to `cost`
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to `life`
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_declining_balance`
     */
    fun decliningBalance(cost: Double, salvage: Double, life: Long, period: Long): Double = com.ricemath.finitemath.FiniteMath.decliningBalance(cost, salvage, life, period)

    /**
     * Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to `cost`
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to `life`
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_declining_balance_f32`
     */
    fun decliningBalance(cost: Float, salvage: Float, life: Long, period: Long): Float = com.ricemath.finitemath.FiniteMath.decliningBalance(cost, salvage, life, period)

    /**
     * Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to `cost`
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to `life`
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_double_declining_balance`
     */
    fun doubleDecliningBalance(cost: Double, salvage: Double, life: Long, period: Long): Double = com.ricemath.finitemath.FiniteMath.doubleDecliningBalance(cost, salvage, life, period)

    /**
     * Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to `cost`
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to `life`
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_double_declining_balance_f32`
     */
    fun doubleDecliningBalance(cost: Float, salvage: Float, life: Long, period: Long): Float = com.ricemath.finitemath.FiniteMath.doubleDecliningBalance(cost, salvage, life, period)

    /**
     * Tells you the loss of value of an asset in one period when it loses more in the early years.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to `cost`
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to `life`
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_sum_of_years_digits`
     */
    fun sumOfYearsDigits(cost: Double, salvage: Double, life: Long, period: Long): Double = com.ricemath.finitemath.FiniteMath.sumOfYearsDigits(cost, salvage, life, period)

    /**
     * Tells you the loss of value of an asset in one period when it loses more in the early years.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param cost price of the asset; finite, greater than 0
     * @param salvage value at the end of life; finite, from 0 to `cost`
     * @param life number of periods; a whole number, 1 or more
     * @param period the period you ask about; a whole number from 1 to `life`
     * @return The depreciation of that period, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_sum_of_years_digits_f32`
     */
    fun sumOfYearsDigits(cost: Float, salvage: Float, life: Long, period: Long): Float = com.ricemath.finitemath.FiniteMath.sumOfYearsDigits(cost, salvage, life, period)

    /**
     * Tells you how much you still owe on a loan after some payments.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @param k the number of payments made; a whole number from 0 to `nper`
     * @return The balance, in your currency. It is 0 when `k` equals `nper`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_balance_after`
     */
    fun balanceAfter(rate: Double, nper: Long, principal: Double, k: Long): Double = com.ricemath.finitemath.FiniteMath.balanceAfter(rate, nper, principal, k)

    /**
     * Tells you how much you still owe on a loan after some payments.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @param k the number of payments made; a whole number from 0 to `nper`
     * @return The balance, in your currency. It is 0 when `k` equals `nper`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_balance_after_f32`
     */
    fun balanceAfter(rate: Float, nper: Long, principal: Float, k: Long): Float = com.ricemath.finitemath.FiniteMath.balanceAfter(rate, nper, principal, k)

    /**
     * Tells you how much interest you pay over the whole life of a loan.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return The total interest, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_total_interest`
     */
    fun totalInterest(rate: Double, nper: Long, principal: Double): Double = com.ricemath.finitemath.FiniteMath.totalInterest(rate, nper, principal)

    /**
     * Tells you how much interest you pay over the whole life of a loan.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return The total interest, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_total_interest_f32`
     */
    fun totalInterest(rate: Float, nper: Long, principal: Float): Float = com.ricemath.finitemath.FiniteMath.totalInterest(rate, nper, principal)

    /**
     * Tells you the total of all payments of a loan.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return The sum of all payments, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_total_paid`
     */
    fun totalPaid(rate: Double, nper: Long, principal: Double): Double = com.ricemath.finitemath.FiniteMath.totalPaid(rate, nper, principal)

    /**
     * Tells you the total of all payments of a loan.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return The sum of all payments, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_total_paid_f32`
     */
    fun totalPaid(rate: Float, nper: Long, principal: Float): Float = com.ricemath.finitemath.FiniteMath.totalPaid(rate, nper, principal)

    /**
     * Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
     *
     * @param rate decimal rate per step; finite, greater than -1
     * @param values the amounts; at least one, all finite
     * @return The net present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_npv`
     */
    fun npv(rate: Double, values: DoubleArray): Double = com.ricemath.finitemath.FiniteMath.npv(rate, values)

    /**
     * Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per step; finite, greater than -1
     * @param values the amounts; at least one, all finite
     * @return The net present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_npv_f32`
     */
    fun npv(rate: Float, values: FloatArray): Float = com.ricemath.finitemath.FiniteMath.npv(rate, values)

    /**
     * Tells you the return of a project: the rate at which its payments and receipts cancel out.
     *
     * @param values the amounts; at least two, all finite, with both a negative and a positive amount
     * @return The internal rate of return per time step, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_irr`
     */
    fun irr(values: DoubleArray): Double = com.ricemath.finitemath.FiniteMath.irr(values)

    /**
     * Tells you the return of a project: the rate at which its payments and receipts cancel out.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param values the amounts; at least two, all finite, with both a negative and a positive amount
     * @return The internal rate of return per time step, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_irr_f32`
     */
    fun irr(values: FloatArray): Float = com.ricemath.finitemath.FiniteMath.irr(values)

    /**
     * Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
     *
     * @param values the amounts; at least two, all finite, with both signs
     * @param financeRate the financeRate input
     * @param reinvestRate the reinvestRate input
     * @return The modified internal rate of return per time step.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_mirr`
     */
    fun mirr(values: DoubleArray, financeRate: Double, reinvestRate: Double): Double = com.ricemath.finitemath.FiniteMath.mirr(values, financeRate, reinvestRate)

    /**
     * Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param values the amounts; at least two, all finite, with both signs
     * @param financeRate the financeRate input
     * @param reinvestRate the reinvestRate input
     * @return The modified internal rate of return per time step.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_mirr_f32`
     */
    fun mirr(values: FloatArray, financeRate: Float, reinvestRate: Float): Float = com.ricemath.finitemath.FiniteMath.mirr(values, financeRate, reinvestRate)

    /**
     * Adds two tables of numbers, cell by cell.
     *
     * @param rows the rows input
     * @param cols the cols input
     * @param a the a input
     * @param b the b input
     * @return The sum is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_add`
     */
    fun add(rows: Int, cols: Int, a: DoubleArray, b: DoubleArray): DoubleArray = com.ricemath.finitemath.FiniteMath.add(rows, cols, a, b)

    /**
     * Adds two tables of numbers, cell by cell.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rows the rows input
     * @param cols the cols input
     * @param a the a input
     * @param b the b input
     * @return The sum is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_add_f32`
     */
    fun add(rows: Int, cols: Int, a: FloatArray, b: FloatArray): FloatArray = com.ricemath.finitemath.FiniteMath.add(rows, cols, a, b)

    /**
     * Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
     *
     * @param m the m input
     * @param k the k input
     * @param p the p input
     * @param a the a input
     * @param b the b input
     * @return The product is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_multiply`
     */
    fun multiply(m: Int, k: Int, p: Int, a: DoubleArray, b: DoubleArray): DoubleArray = com.ricemath.finitemath.FiniteMath.multiply(m, k, p, a, b)

    /**
     * Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param m the m input
     * @param k the k input
     * @param p the p input
     * @param a the a input
     * @param b the b input
     * @return The product is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_multiply_f32`
     */
    fun multiply(m: Int, k: Int, p: Int, a: FloatArray, b: FloatArray): FloatArray = com.ricemath.finitemath.FiniteMath.multiply(m, k, p, a, b)

    /**
     * Applies a table of numbers to itself several times. Use it to look many steps ahead.
     *
     * @param n the size of the square matrix; 1 or more
     * @param a the matrix; `n * n` finite numbers
     * @param e the power; a whole number, 0 or more
     * @return The matrix to the power `e` is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_power`
     */
    fun power(n: Int, a: DoubleArray, e: Long): DoubleArray = com.ricemath.finitemath.FiniteMath.power(n, a, e)

    /**
     * Applies a table of numbers to itself several times. Use it to look many steps ahead.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param n the size of the square matrix; 1 or more
     * @param a the matrix; `n * n` finite numbers
     * @param e the power; a whole number, 0 or more
     * @return The matrix to the power `e` is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_power_f32`
     */
    fun power(n: Int, a: FloatArray, e: Long): FloatArray = com.ricemath.finitemath.FiniteMath.power(n, a, e)

    /**
     * Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
     *
     * @param n the size; 1 or more
     * @param a the matrix; `n * n` finite numbers
     * @return The determinant.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_determinant`
     */
    fun determinant(n: Int, a: DoubleArray): Double = com.ricemath.finitemath.FiniteMath.determinant(n, a)

    /**
     * Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param n the size; 1 or more
     * @param a the matrix; `n * n` finite numbers
     * @return The determinant.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_determinant_f32`
     */
    fun determinant(n: Int, a: FloatArray): Float = com.ricemath.finitemath.FiniteMath.determinant(n, a)

    /**
     * Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
     *
     * @param n the number of unknowns; 1 or more
     * @param a the coefficient matrix; `n * n` finite numbers
     * @param b the right-hand side; `n` finite numbers
     * @return The unknowns are written to `x`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_solve`
     */
    fun solve(n: Int, a: DoubleArray, b: DoubleArray): DoubleArray = com.ricemath.finitemath.FiniteMath.solve(n, a, b)

    /**
     * Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param n the number of unknowns; 1 or more
     * @param a the coefficient matrix; `n * n` finite numbers
     * @param b the right-hand side; `n` finite numbers
     * @return The unknowns are written to `x`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_solve_f32`
     */
    fun solve(n: Int, a: FloatArray, b: FloatArray): FloatArray = com.ricemath.finitemath.FiniteMath.solve(n, a, b)

    /**
     * Finds the table that undoes another table.
     *
     * @param n the size; 1 or more
     * @param a the matrix; `n * n` finite numbers
     * @return The inverse is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_inverse`
     */
    fun inverse(n: Int, a: DoubleArray): DoubleArray = com.ricemath.finitemath.FiniteMath.inverse(n, a)

    /**
     * Finds the table that undoes another table.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param n the size; 1 or more
     * @param a the matrix; `n * n` finite numbers
     * @return The inverse is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_inverse_f32`
     */
    fun inverse(n: Int, a: FloatArray): FloatArray = com.ricemath.finitemath.FiniteMath.inverse(n, a)

    /**
     * Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
     *
     * @param n the number of states; 1 or more
     * @param p the matrix; `n * n` finite numbers
     * @param tol the allowed error of a row sum; finite, 0 or more
     * @return `true` when the matrix is valid, `false` when it is not.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_is_row_stochastic`
     */
    fun isRowStochastic(n: Int, p: DoubleArray, tol: Double): Boolean = com.ricemath.finitemath.FiniteMath.isRowStochastic(n, p, tol)

    /**
     * Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param n the number of states; 1 or more
     * @param p the matrix; `n * n` finite numbers
     * @param tol the allowed error of a row sum; finite, 0 or more
     * @return `true` when the matrix is valid, `false` when it is not.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_is_row_stochastic_f32`
     */
    fun isRowStochastic(n: Int, p: FloatArray, tol: Float): Boolean = com.ricemath.finitemath.FiniteMath.isRowStochastic(n, p, tol)

    /**
     * Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
     *
     * @param n the number of states; 1 or more
     * @param p the transition matrix; `n * n` finite numbers
     * @param start the chances at the start; `n` finite numbers
     * @param steps the number of steps; a whole number, 0 or more
     * @return The chances after `steps` are written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_distribution_after`
     */
    fun distributionAfter(n: Int, p: DoubleArray, start: DoubleArray, steps: Long): DoubleArray = com.ricemath.finitemath.FiniteMath.distributionAfter(n, p, start, steps)

    /**
     * Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param n the number of states; 1 or more
     * @param p the transition matrix; `n * n` finite numbers
     * @param start the chances at the start; `n` finite numbers
     * @param steps the number of steps; a whole number, 0 or more
     * @return The chances after `steps` are written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_distribution_after_f32`
     */
    fun distributionAfter(n: Int, p: FloatArray, start: FloatArray, steps: Long): FloatArray = com.ricemath.finitemath.FiniteMath.distributionAfter(n, p, start, steps)

    /**
     * Tells you the long-term share of time in each state, when the chain runs for a very long time.
     *
     * @param n the number of states; 1 or more
     * @param p the transition matrix; `n * n` finite numbers
     * @return The long-term chances are written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_stationary_distribution`
     */
    fun stationaryDistribution(n: Int, p: DoubleArray): DoubleArray = com.ricemath.finitemath.FiniteMath.stationaryDistribution(n, p)

    /**
     * Tells you the long-term share of time in each state, when the chain runs for a very long time.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param n the number of states; 1 or more
     * @param p the transition matrix; `n * n` finite numbers
     * @return The long-term chances are written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_stationary_distribution_f32`
     */
    fun stationaryDistribution(n: Int, p: FloatArray): FloatArray = com.ricemath.finitemath.FiniteMath.stationaryDistribution(n, p)

    /**
     * Tells you how often the chain visits each transient state before it stops.
     *
     * @param t the number of transient states; 1 or more
     * @param q the transient matrix; `t * t` finite numbers
     * @return The fundamental matrix is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_fundamental_matrix`
     */
    fun fundamentalMatrix(t: Int, q: DoubleArray): DoubleArray = com.ricemath.finitemath.FiniteMath.fundamentalMatrix(t, q)

    /**
     * Tells you how often the chain visits each transient state before it stops.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param t the number of transient states; 1 or more
     * @param q the transient matrix; `t * t` finite numbers
     * @return The fundamental matrix is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_fundamental_matrix_f32`
     */
    fun fundamentalMatrix(t: Int, q: FloatArray): FloatArray = com.ricemath.finitemath.FiniteMath.fundamentalMatrix(t, q)

    /**
     * Tells you how many steps the chain takes, on average, before it stops, from each transient state.
     *
     * @param t the number of transient states; 1 or more
     * @param q the transient matrix; `t * t` finite numbers
     * @return The expected number of steps for each start state is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_expected_steps`
     */
    fun expectedSteps(t: Int, q: DoubleArray): DoubleArray = com.ricemath.finitemath.FiniteMath.expectedSteps(t, q)

    /**
     * Tells you how many steps the chain takes, on average, before it stops, from each transient state.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param t the number of transient states; 1 or more
     * @param q the transient matrix; `t * t` finite numbers
     * @return The expected number of steps for each start state is written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_expected_steps_f32`
     */
    fun expectedSteps(t: Int, q: FloatArray): FloatArray = com.ricemath.finitemath.FiniteMath.expectedSteps(t, q)

    /**
     * Tells you the chance that the chain ends in each absorbing state, from each start state.
     *
     * @param t the number of transient states; 1 or more
     * @param a the number of absorbing states; 1 or more
     * @param q the transient matrix; `t * t` finite numbers
     * @param r the exit matrix; `t * a` finite numbers
     * @return The chances are written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_absorption_probabilities`
     */
    fun absorptionProbabilities(t: Int, a: Int, q: DoubleArray, r: DoubleArray): DoubleArray = com.ricemath.finitemath.FiniteMath.absorptionProbabilities(t, a, q, r)

    /**
     * Tells you the chance that the chain ends in each absorbing state, from each start state.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param t the number of transient states; 1 or more
     * @param a the number of absorbing states; 1 or more
     * @param q the transient matrix; `t * t` finite numbers
     * @param r the exit matrix; `t * a` finite numbers
     * @return The chances are written to `out`.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_absorption_probabilities_f32`
     */
    fun absorptionProbabilities(t: Int, a: Int, q: FloatArray, r: FloatArray): FloatArray = com.ricemath.finitemath.FiniteMath.absorptionProbabilities(t, a, q, r)

    /**
     * Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return one [Period] for each payment, in order
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_schedule`
     */
    fun schedule(rate: Double, nper: Long, principal: Double): Array<Period> = com.ricemath.finitemath.FiniteMath.schedule(rate, nper, principal)

    /**
     * Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per period; finite, greater than -1
     * @param nper number of payments; a whole number, 1 or more
     * @param principal loan amount; finite
     * @return one [PeriodF32] for each payment, in order
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_schedule_f32`
     */
    fun schedule(rate: Float, nper: Long, principal: Float): Array<PeriodF32> = com.ricemath.finitemath.FiniteMath.schedule(rate, nper, principal)

    /**
     * Measured form of [fv]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pmt measured input pmt
     * @param pv measured input pv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_fv_propagate`
     */
    fun fv(rate: Measured, nper: Measured, pmt: Measured, pv: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.fv(rate, nper, pmt, pv, `when`)

    /**
     * Propagates uncertainty of [fv] through `rm_finite_fv_propagate`.
     *
     * @param value the real input values, in the plain order (rate, nper, pmt, pv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_fv_propagate`
     */
    fun fvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.fvPropagate(value, stdDev, corr, `when`)

    /**
     * Measured form of [pv]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pmt measured input pmt
     * @param fv measured input fv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_pv_propagate`
     */
    fun pv(rate: Measured, nper: Measured, pmt: Measured, fv: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.pv(rate, nper, pmt, fv, `when`)

    /**
     * Propagates uncertainty of [pv] through `rm_finite_pv_propagate`.
     *
     * @param value the real input values, in the plain order (rate, nper, pmt, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_pv_propagate`
     */
    fun pvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.pvPropagate(value, stdDev, corr, `when`)

    /**
     * Measured form of [pmt]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pv measured input pv
     * @param fv measured input fv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_pmt_propagate`
     */
    fun pmt(rate: Measured, nper: Measured, pv: Measured, fv: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.pmt(rate, nper, pv, fv, `when`)

    /**
     * Propagates uncertainty of [pmt] through `rm_finite_pmt_propagate`.
     *
     * @param value the real input values, in the plain order (rate, nper, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_pmt_propagate`
     */
    fun pmtPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.pmtPropagate(value, stdDev, corr, `when`)

    /**
     * Measured form of [nper]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param pmt measured input pmt
     * @param pv measured input pv
     * @param fv measured input fv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_nper_propagate`
     */
    fun nper(rate: Measured, pmt: Measured, pv: Measured, fv: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.nper(rate, pmt, pv, fv, `when`)

    /**
     * Propagates uncertainty of [nper] through `rm_finite_nper_propagate`.
     *
     * @param value the real input values, in the plain order (rate, pmt, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_nper_propagate`
     */
    fun nperPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.nperPropagate(value, stdDev, corr, `when`)

    /**
     * Measured form of [rate]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param nper measured input nper
     * @param pmt measured input pmt
     * @param pv measured input pv
     * @param fv measured input fv
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_rate_propagate`
     */
    fun rate(nper: Measured, pmt: Measured, pv: Measured, fv: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.rate(nper, pmt, pv, fv, `when`)

    /**
     * Propagates uncertainty of [rate] through `rm_finite_rate_propagate`.
     *
     * @param value the real input values, in the plain order (nper, pmt, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_rate_propagate`
     */
    fun ratePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.ratePropagate(value, stdDev, corr, `when`)

    /**
     * Measured form of [ipmt]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pv measured input pv
     * @param fv measured input fv
     * @param per the exact selector, not measured
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_ipmt_propagate`
     */
    fun ipmt(rate: Measured, per: Long, nper: Measured, pv: Measured, fv: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.ipmt(rate, per, nper, pv, fv, `when`)

    /**
     * Propagates uncertainty of [ipmt] through `rm_finite_ipmt_propagate`.
     *
     * @param value the real input values, in the plain order (rate, nper, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param per the exact selector, not measured
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_ipmt_propagate`
     */
    fun ipmtPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, per: Long, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.ipmtPropagate(value, stdDev, corr, per, `when`)

    /**
     * Measured form of [ppmt]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param pv measured input pv
     * @param fv measured input fv
     * @param per the exact selector, not measured
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_ppmt_propagate`
     */
    fun ppmt(rate: Measured, per: Long, nper: Measured, pv: Measured, fv: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.ppmt(rate, per, nper, pv, fv, `when`)

    /**
     * Propagates uncertainty of [ppmt] through `rm_finite_ppmt_propagate`.
     *
     * @param value the real input values, in the plain order (rate, nper, pv, fv)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param per the exact selector, not measured
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_ppmt_propagate`
     */
    fun ppmtPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, per: Long, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.ppmtPropagate(value, stdDev, corr, per, `when`)

    /**
     * Measured form of [simpleInterest]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param principal measured input principal
     * @param rate measured input rate
     * @param time measured input time
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_simple_interest_propagate`
     */
    fun simpleInterest(principal: Measured, rate: Measured, time: Measured): UncertainResult = com.ricemath.finitemath.FiniteMath.simpleInterest(principal, rate, time)

    /**
     * Propagates uncertainty of [simpleInterest] through `rm_finite_simple_interest_propagate`.
     *
     * @param value the real input values, in the plain order (principal, rate, time)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_simple_interest_propagate`
     */
    fun simpleInterestPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult = com.ricemath.finitemath.FiniteMath.simpleInterestPropagate(value, stdDev, corr)

    /**
     * Measured form of [compoundAmount]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param principal measured input principal
     * @param annualRate measured input annualRate
     * @param years measured input years
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_compound_amount_propagate`
     */
    fun compoundAmount(principal: Measured, annualRate: Measured, periodsPerYear: Long, years: Measured): UncertainResult = com.ricemath.finitemath.FiniteMath.compoundAmount(principal, annualRate, periodsPerYear, years)

    /**
     * Propagates uncertainty of [compoundAmount] through `rm_finite_compound_amount_propagate`.
     *
     * @param value the real input values, in the plain order (principal, annualRate, years)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_compound_amount_propagate`
     */
    fun compoundAmountPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, periodsPerYear: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.compoundAmountPropagate(value, stdDev, corr, periodsPerYear)

    /**
     * Measured form of [continuousAmount]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param principal measured input principal
     * @param annualRate measured input annualRate
     * @param years measured input years
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_continuous_amount_propagate`
     */
    fun continuousAmount(principal: Measured, annualRate: Measured, years: Measured): UncertainResult = com.ricemath.finitemath.FiniteMath.continuousAmount(principal, annualRate, years)

    /**
     * Propagates uncertainty of [continuousAmount] through `rm_finite_continuous_amount_propagate`.
     *
     * @param value the real input values, in the plain order (principal, annualRate, years)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_continuous_amount_propagate`
     */
    fun continuousAmountPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult = com.ricemath.finitemath.FiniteMath.continuousAmountPropagate(value, stdDev, corr)

    /**
     * Measured form of [effectiveRate]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param nominalRate measured input nominalRate
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_effective_rate_propagate`
     */
    fun effectiveRate(nominalRate: Measured, periodsPerYear: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.effectiveRate(nominalRate, periodsPerYear)

    /**
     * Propagates uncertainty of [effectiveRate] through `rm_finite_effective_rate_propagate`.
     *
     * @param value the real input values, in the plain order (nominalRate)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_effective_rate_propagate`
     */
    fun effectiveRatePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, periodsPerYear: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.effectiveRatePropagate(value, stdDev, corr, periodsPerYear)

    /**
     * Measured form of [nominalRate]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param effectiveRate measured input effectiveRate
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_nominal_rate_propagate`
     */
    fun nominalRate(effectiveRate: Measured, periodsPerYear: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.nominalRate(effectiveRate, periodsPerYear)

    /**
     * Propagates uncertainty of [nominalRate] through `rm_finite_nominal_rate_propagate`.
     *
     * @param value the real input values, in the plain order (effectiveRate)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param periodsPerYear the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_nominal_rate_propagate`
     */
    fun nominalRatePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, periodsPerYear: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.nominalRatePropagate(value, stdDev, corr, periodsPerYear)

    /**
     * Measured form of [timeToMultiple]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param multiple measured input multiple
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_time_to_multiple_propagate`
     */
    fun timeToMultiple(rate: Measured, multiple: Measured): UncertainResult = com.ricemath.finitemath.FiniteMath.timeToMultiple(rate, multiple)

    /**
     * Propagates uncertainty of [timeToMultiple] through `rm_finite_time_to_multiple_propagate`.
     *
     * @param value the real input values, in the plain order (rate, multiple)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_time_to_multiple_propagate`
     */
    fun timeToMultiplePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult = com.ricemath.finitemath.FiniteMath.timeToMultiplePropagate(value, stdDev, corr)

    /**
     * Measured form of [annuityPv]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param payment measured input payment
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_annuity_pv_propagate`
     */
    fun annuityPv(rate: Measured, nper: Measured, payment: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.annuityPv(rate, nper, payment, `when`)

    /**
     * Propagates uncertainty of [annuityPv] through `rm_finite_annuity_pv_propagate`.
     *
     * @param value the real input values, in the plain order (rate, nper, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_annuity_pv_propagate`
     */
    fun annuityPvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.annuityPvPropagate(value, stdDev, corr, `when`)

    /**
     * Measured form of [annuityFv]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param payment measured input payment
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_annuity_fv_propagate`
     */
    fun annuityFv(rate: Measured, nper: Measured, payment: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.annuityFv(rate, nper, payment, `when`)

    /**
     * Propagates uncertainty of [annuityFv] through `rm_finite_annuity_fv_propagate`.
     *
     * @param value the real input values, in the plain order (rate, nper, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_annuity_fv_propagate`
     */
    fun annuityFvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.annuityFvPropagate(value, stdDev, corr, `when`)

    /**
     * Measured form of [growingAnnuityPv]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param growth measured input growth
     * @param nper measured input nper
     * @param payment measured input payment
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_growing_annuity_pv_propagate`
     */
    fun growingAnnuityPv(rate: Measured, growth: Measured, nper: Measured, payment: Measured): UncertainResult = com.ricemath.finitemath.FiniteMath.growingAnnuityPv(rate, growth, nper, payment)

    /**
     * Propagates uncertainty of [growingAnnuityPv] through `rm_finite_growing_annuity_pv_propagate`.
     *
     * @param value the real input values, in the plain order (rate, growth, nper, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_growing_annuity_pv_propagate`
     */
    fun growingAnnuityPvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult = com.ricemath.finitemath.FiniteMath.growingAnnuityPvPropagate(value, stdDev, corr)

    /**
     * Measured form of [perpetuity]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param payment measured input payment
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_perpetuity_propagate`
     */
    fun perpetuity(rate: Measured, payment: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.perpetuity(rate, payment, `when`)

    /**
     * Propagates uncertainty of [perpetuity] through `rm_finite_perpetuity_propagate`.
     *
     * @param value the real input values, in the plain order (rate, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_perpetuity_propagate`
     */
    fun perpetuityPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.perpetuityPropagate(value, stdDev, corr, `when`)

    /**
     * Measured form of [growingPerpetuity]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param growth measured input growth
     * @param payment measured input payment
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_growing_perpetuity_propagate`
     */
    fun growingPerpetuity(rate: Measured, growth: Measured, payment: Measured): UncertainResult = com.ricemath.finitemath.FiniteMath.growingPerpetuity(rate, growth, payment)

    /**
     * Propagates uncertainty of [growingPerpetuity] through `rm_finite_growing_perpetuity_propagate`.
     *
     * @param value the real input values, in the plain order (rate, growth, payment)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_growing_perpetuity_propagate`
     */
    fun growingPerpetuityPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult = com.ricemath.finitemath.FiniteMath.growingPerpetuityPropagate(value, stdDev, corr)

    /**
     * Measured form of [sinkingFundPayment]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param nper measured input nper
     * @param futureValue measured input futureValue
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_sinking_fund_payment_propagate`
     */
    fun sinkingFundPayment(rate: Measured, nper: Measured, futureValue: Measured, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.sinkingFundPayment(rate, nper, futureValue, `when`)

    /**
     * Propagates uncertainty of [sinkingFundPayment] through `rm_finite_sinking_fund_payment_propagate`.
     *
     * @param value the real input values, in the plain order (rate, nper, futureValue)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param when when the payment is made
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_sinking_fund_payment_propagate`
     */
    fun sinkingFundPaymentPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, `when`: When = When.END): UncertainResult = com.ricemath.finitemath.FiniteMath.sinkingFundPaymentPropagate(value, stdDev, corr, `when`)

    /**
     * Measured form of [straightLine]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param cost measured input cost
     * @param salvage measured input salvage
     * @param life the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_straight_line_propagate`
     */
    fun straightLine(cost: Measured, salvage: Measured, life: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.straightLine(cost, salvage, life)

    /**
     * Propagates uncertainty of [straightLine] through `rm_finite_straight_line_propagate`.
     *
     * @param value the real input values, in the plain order (cost, salvage)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param life the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_straight_line_propagate`
     */
    fun straightLinePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, life: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.straightLinePropagate(value, stdDev, corr, life)

    /**
     * Measured form of [decliningBalance]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param cost measured input cost
     * @param salvage measured input salvage
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_declining_balance_propagate`
     */
    fun decliningBalance(cost: Measured, salvage: Measured, life: Long, period: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.decliningBalance(cost, salvage, life, period)

    /**
     * Propagates uncertainty of [decliningBalance] through `rm_finite_declining_balance_propagate`.
     *
     * @param value the real input values, in the plain order (cost, salvage)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_declining_balance_propagate`
     */
    fun decliningBalancePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, life: Long, period: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.decliningBalancePropagate(value, stdDev, corr, life, period)

    /**
     * Measured form of [doubleDecliningBalance]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param cost measured input cost
     * @param salvage measured input salvage
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_double_declining_balance_propagate`
     */
    fun doubleDecliningBalance(cost: Measured, salvage: Measured, life: Long, period: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.doubleDecliningBalance(cost, salvage, life, period)

    /**
     * Propagates uncertainty of [doubleDecliningBalance] through `rm_finite_double_declining_balance_propagate`.
     *
     * @param value the real input values, in the plain order (cost, salvage)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_double_declining_balance_propagate`
     */
    fun doubleDecliningBalancePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, life: Long, period: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.doubleDecliningBalancePropagate(value, stdDev, corr, life, period)

    /**
     * Measured form of [sumOfYearsDigits]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param cost measured input cost
     * @param salvage measured input salvage
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_sum_of_years_digits_propagate`
     */
    fun sumOfYearsDigits(cost: Measured, salvage: Measured, life: Long, period: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.sumOfYearsDigits(cost, salvage, life, period)

    /**
     * Propagates uncertainty of [sumOfYearsDigits] through `rm_finite_sum_of_years_digits_propagate`.
     *
     * @param value the real input values, in the plain order (cost, salvage)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param life the exact selector, not measured
     * @param period the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_sum_of_years_digits_propagate`
     */
    fun sumOfYearsDigitsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, life: Long, period: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.sumOfYearsDigitsPropagate(value, stdDev, corr, life, period)

    /**
     * Measured form of [balanceAfter]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param principal measured input principal
     * @param nper the exact selector, not measured
     * @param k the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_balance_after_propagate`
     */
    fun balanceAfter(rate: Measured, nper: Long, principal: Measured, k: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.balanceAfter(rate, nper, principal, k)

    /**
     * Propagates uncertainty of [balanceAfter] through `rm_finite_balance_after_propagate`.
     *
     * @param value the real input values, in the plain order (rate, principal)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param nper the exact selector, not measured
     * @param k the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_balance_after_propagate`
     */
    fun balanceAfterPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, nper: Long, k: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.balanceAfterPropagate(value, stdDev, corr, nper, k)

    /**
     * Measured form of [totalInterest]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param principal measured input principal
     * @param nper the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_total_interest_propagate`
     */
    fun totalInterest(rate: Measured, nper: Long, principal: Measured): UncertainResult = com.ricemath.finitemath.FiniteMath.totalInterest(rate, nper, principal)

    /**
     * Propagates uncertainty of [totalInterest] through `rm_finite_total_interest_propagate`.
     *
     * @param value the real input values, in the plain order (rate, principal)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param nper the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_total_interest_propagate`
     */
    fun totalInterestPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, nper: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.totalInterestPropagate(value, stdDev, corr, nper)

    /**
     * Measured form of [totalPaid]: each real input is a [Measured], in plain order.
     * Use [Measuredexact] for an exact input.
     *
     * @param rate measured input rate
     * @param principal measured input principal
     * @param nper the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_total_paid_propagate`
     */
    fun totalPaid(rate: Measured, nper: Long, principal: Measured): UncertainResult = com.ricemath.finitemath.FiniteMath.totalPaid(rate, nper, principal)

    /**
     * Propagates uncertainty of [totalPaid] through `rm_finite_total_paid_propagate`.
     *
     * @param value the real input values, in the plain order (rate, principal)
     * @param stdDev the standard deviations of the real inputs
     * @param corr the row-major correlation matrix, or `null` for the identity
     * @param nper the exact selector, not measured
     * @return the value, standard deviation, gradient and warnings
     * @throws FiniteMathException when the C library rejects an input
     * @see C function: `rm_finite_total_paid_propagate`
     */
    fun totalPaidPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, nper: Long): UncertainResult = com.ricemath.finitemath.FiniteMath.totalPaidPropagate(value, stdDev, corr, nper)

    /**
     * Prices a bond from its yield.
     *
     * @param face the face value
     * @param couponRate the coupon rate a year
     * @param frequency the coupons a year; 1 or more
     * @param periods the coupons left; 1 or more
     * @param redemption the redemption value
     * @param nextCouponFraction the part of a period to the next coupon; above 0, at most 1
     * @param yieldRate the yield a year, compounded `frequency` times a year
     * @return the dirty price, accrued interest and clean price
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_bond_price`
     */
    fun bondPrice(face: Double, couponRate: Double, frequency: Long, periods: Long, redemption: Double, nextCouponFraction: Double, yieldRate: Double): Price = com.ricemath.finitemath.FiniteMath.bondPrice(face, couponRate, frequency, periods, redemption, nextCouponFraction, yieldRate)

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
     * @see C function: `rm_finite_bond_yield`
     */
    fun bondYield(dirtyPrice: Double, face: Double, couponRate: Double, frequency: Long, periods: Long, redemption: Double, nextCouponFraction: Double): Double = com.ricemath.finitemath.FiniteMath.bondYield(dirtyPrice, face, couponRate, frequency, periods, redemption, nextCouponFraction)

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
     * @see C function: `rm_finite_bond_duration`
     */
    fun bondDuration(face: Double, couponRate: Double, frequency: Long, periods: Long, redemption: Double, nextCouponFraction: Double, yieldRate: Double): Duration = com.ricemath.finitemath.FiniteMath.bondDuration(face, couponRate, frequency, periods, redemption, nextCouponFraction, yieldRate)

    /**
     * Prices a zero-coupon bond.
     *
     * @param face the face value
     * @param yieldRate the yield a year, compounded `frequency` times a year
     * @param frequency the compounding periods a year; 1 or more
     * @param years the years to maturity; 0 or more
     * @return the price
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_zero_coupon_price`
     */
    fun zeroCouponPrice(face: Double, yieldRate: Double, frequency: Long, years: Double): Double = com.ricemath.finitemath.FiniteMath.zeroCouponPrice(face, yieldRate, frequency, years)

    /**
     * Finds the yield of a zero-coupon bond.
     *
     * @param price the price
     * @param face the face value
     * @param frequency the compounding periods a year; 1 or more
     * @param years the years to maturity; above 0
     * @return the yield a year
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_zero_coupon_yield`
     */
    fun zeroCouponYield(price: Double, face: Double, frequency: Long, years: Double): Double = com.ricemath.finitemath.FiniteMath.zeroCouponYield(price, face, frequency, years)

    /**
     * Prices a bond from its yield. This form uses `float`.
     *
     * @param face the face value
     * @param couponRate the coupon rate a year
     * @param frequency the coupons a year; 1 or more
     * @param periods the coupons left; 1 or more
     * @param redemption the redemption value
     * @param nextCouponFraction the part of a period to the next coupon; above 0, at most 1
     * @param yieldRate the yield a year, compounded `frequency` times a year
     * @return the dirty price, accrued interest and clean price
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_bond_price_f32`
     */
    fun bondPrice(face: Float, couponRate: Float, frequency: Long, periods: Long, redemption: Float, nextCouponFraction: Float, yieldRate: Float): PriceF32 = com.ricemath.finitemath.FiniteMath.bondPrice(face, couponRate, frequency, periods, redemption, nextCouponFraction, yieldRate)

    /**
     * Finds the yield of a bond from its dirty price. This form uses `float`.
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
     * @see C function: `rm_finite_bond_yield_f32`
     */
    fun bondYield(dirtyPrice: Float, face: Float, couponRate: Float, frequency: Long, periods: Long, redemption: Float, nextCouponFraction: Float): Float = com.ricemath.finitemath.FiniteMath.bondYield(dirtyPrice, face, couponRate, frequency, periods, redemption, nextCouponFraction)

    /**
     * Gives the duration, convexity and one-basis-point price change of a bond. This form uses `float`.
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
     * @see C function: `rm_finite_bond_duration_f32`
     */
    fun bondDuration(face: Float, couponRate: Float, frequency: Long, periods: Long, redemption: Float, nextCouponFraction: Float, yieldRate: Float): DurationF32 = com.ricemath.finitemath.FiniteMath.bondDuration(face, couponRate, frequency, periods, redemption, nextCouponFraction, yieldRate)

    /**
     * Prices a zero-coupon bond. This form uses `float`.
     *
     * @param face the face value
     * @param yieldRate the yield a year, compounded `frequency` times a year
     * @param frequency the compounding periods a year; 1 or more
     * @param years the years to maturity; 0 or more
     * @return the price
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_zero_coupon_price_f32`
     */
    fun zeroCouponPrice(face: Float, yieldRate: Float, frequency: Long, years: Float): Float = com.ricemath.finitemath.FiniteMath.zeroCouponPrice(face, yieldRate, frequency, years)

    /**
     * Finds the yield of a zero-coupon bond. This form uses `float`.
     *
     * @param price the price
     * @param face the face value
     * @param frequency the compounding periods a year; 1 or more
     * @param years the years to maturity; above 0
     * @return the yield a year
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_zero_coupon_yield_f32`
     */
    fun zeroCouponYield(price: Float, face: Float, frequency: Long, years: Float): Float = com.ricemath.finitemath.FiniteMath.zeroCouponYield(price, face, frequency, years)

    /**
     * Gives the part of a year between two dates.
     *
     * @param start the start date as {year, month, day}
     * @param end the end date as {year, month, day}
     * @param convention the convention
     * @param nextCoupon the next coupon date as {year, month, day}; used only by Actual/Actual ICMA, else `null`
     * @param frequency the coupons a year; used only by Actual/Actual ICMA
     * @return the exact fraction and its value
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_day_count_factor`
     */
    fun dayCountFactor(start: IntArray, end: IntArray, convention: Convention, nextCoupon: IntArray? = null, frequency: Long): DayCount = com.ricemath.finitemath.FiniteMath.dayCountFactor(start, end, convention, nextCoupon, frequency)

    /**
     * Gives the part of a year between two dates. This form uses `float` for the value.
     *
     * @param start the start date as {year, month, day}
     * @param end the end date as {year, month, day}
     * @param convention the convention
     * @param nextCoupon the next coupon date as {year, month, day}; used only by Actual/Actual ICMA, else `null`
     * @param frequency the coupons a year; used only by Actual/Actual ICMA
     * @return the exact fraction and its value
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_day_count_factor_f32`
     */
    fun dayCountFactorF32(start: IntArray, end: IntArray, convention: Convention, nextCoupon: IntArray? = null, frequency: Long): DayCountF32 = com.ricemath.finitemath.FiniteMath.dayCountFactorF32(start, end, convention, nextCoupon, frequency)

    /**
     * Counts the days from one date to another.
     *
     * @param start the start date as {year, month, day}
     * @param end the end date as {year, month, day}
     * @return the days from start to end; negative when end is earlier
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_days_between`
     */
    fun daysBetween(start: IntArray, end: IntArray): Long = com.ricemath.finitemath.FiniteMath.daysBetween(start, end)

    /**
     * Tells whether a year is a leap year of the Gregorian calendar.
     *
     * @param year the year
     * @return `true` for a leap year
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_is_leap_year`
     */
    fun isLeapYear(year: Int): Boolean = com.ricemath.finitemath.FiniteMath.isLeapYear(year)

    /**
     * Tells you what cash flows on dates are worth today. Times are in years from the first flow.
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts; at least one, all finite
     * @param times the time of each amount in years; same length as `amounts`
     * @return The net present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_npv_dated`
     */
    fun npvDated(rate: Double, amounts: DoubleArray, times: DoubleArray): Double = com.ricemath.finitemath.FiniteMath.npvDated(rate, amounts, times)

    /**
     * Tells you the yearly return of cash flows whose times are given in years, the rate that makes their value 0.
     *
     * @param amounts the amounts; one positive and one negative at least
     * @param times the time of each amount in years; same length as `amounts`
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_irr_dated`
     */
    fun irrDated(amounts: DoubleArray, times: DoubleArray): Double = com.ricemath.finitemath.FiniteMath.irrDated(amounts, times)

    /**
     * Tells you what cash flows on dates are worth today (XNPV, a 365-day year).
     * The days are day numbers; only the differences to the first day count.
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts; at least one, all finite
     * @param dayNumbers the day of each amount as a whole day number; none before the first
     * @return The present value at the first day.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xnpv`
     */
    fun xnpv(rate: Double, amounts: DoubleArray, dayNumbers: LongArray): Double = com.ricemath.finitemath.FiniteMath.xnpv(rate, amounts, dayNumbers)

    /**
     * Same as [xnpv] with dates. A date has no time of day.
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts
     * @param dates the date of each amount
     * @return The present value at the first date.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: none
     */
    fun xnpv(rate: Double, amounts: DoubleArray, dates: Array<LocalDate>): Double = com.ricemath.finitemath.FiniteMath.xnpv(rate, amounts, dates)

    /**
     * Tells you what cash flows on dates are worth today with a year of your own length in days.
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts
     * @param dayNumbers the day of each amount as a whole day number
     * @param yearDays the number of days in a year; finite, above 0
     * @return The present value at the first day.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xnpv_with`
     */
    fun xnpvWith(rate: Double, amounts: DoubleArray, dayNumbers: LongArray, yearDays: Double): Double = com.ricemath.finitemath.FiniteMath.xnpvWith(rate, amounts, dayNumbers, yearDays)

    /**
     * Tells you the yearly return of cash flows on dates (XIRR), the root nearest to the guess.
     *
     * @param amounts the amounts; one positive and one negative at least
     * @param dayNumbers the day of each amount as a whole day number
     * @param guess the starting rate; 0.1 is usual
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xirr`
     */
    fun xirr(amounts: DoubleArray, dayNumbers: LongArray, guess: Double): Double = com.ricemath.finitemath.FiniteMath.xirr(amounts, dayNumbers, guess)

    /**
     * Same as [xirr] with dates. A date has no time of day.
     *
     * @param amounts the amounts
     * @param dates the date of each amount
     * @param guess the starting rate
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: none
     */
    fun xirr(amounts: DoubleArray, dates: Array<LocalDate>, guess: Double): Double = com.ricemath.finitemath.FiniteMath.xirr(amounts, dates, guess)

    /**
     * Finds every rate between two limits at which cash flows on dates are worth 0. A double root can be missed.
     *
     * @param amounts the amounts
     * @param dayNumbers the day of each amount as a whole day number
     * @param low the lowest rate; finite
     * @param high the highest rate; above `low`
     * @return The rates found, from low to high; an empty array when there is none.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xirr_all`
     */
    fun xirrAll(amounts: DoubleArray, dayNumbers: LongArray, low: Double, high: Double): DoubleArray = com.ricemath.finitemath.FiniteMath.xirrAll(amounts, dayNumbers, low, high)

    /**
     * Tells you the present value of cash flows on dates with its standard deviation (first order, independent inputs).
     *
     * @param rate decimal rate per year
     * @param rateStdDev standard deviation of the rate; 0 or more
     * @param amounts the amounts
     * @param amountStdDevs standard deviation of each amount; same length as `amounts`
     * @param dayNumbers the day of each amount as a whole day number
     * @return The value and its standard deviation.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xnpv_u`
     */
    fun xnpvU(rate: Double, rateStdDev: Double, amounts: DoubleArray, amountStdDevs: DoubleArray, dayNumbers: LongArray): Measured = com.ricemath.finitemath.FiniteMath.xnpvU(rate, rateStdDev, amounts, amountStdDevs, dayNumbers)

    /**
     * Tells you the yearly return of cash flows on dates with its standard deviation (first order, independent inputs).
     *
     * @param amounts the amounts
     * @param amountStdDevs standard deviation of each amount; same length as `amounts`
     * @param dayNumbers the day of each amount as a whole day number
     * @param guess the starting rate
     * @return The rate and its standard deviation.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xirr_u`
     */
    fun xirrU(amounts: DoubleArray, amountStdDevs: DoubleArray, dayNumbers: LongArray, guess: Double): Measured = com.ricemath.finitemath.FiniteMath.xirrU(amounts, amountStdDevs, dayNumbers, guess)

    /**
     * Tells you what cash flows on dates are worth today. Times are in years from the first flow.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts; at least one, all finite
     * @param times the time of each amount in years; same length as `amounts`
     * @return The net present value, in your currency.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_npv_dated_f32`
     */
    fun npvDated(rate: Float, amounts: FloatArray, times: FloatArray): Float = com.ricemath.finitemath.FiniteMath.npvDated(rate, amounts, times)

    /**
     * Tells you the yearly return of cash flows whose times are given in years, the rate that makes their value 0.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param amounts the amounts; one positive and one negative at least
     * @param times the time of each amount in years; same length as `amounts`
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_irr_dated_f32`
     */
    fun irrDated(amounts: FloatArray, times: FloatArray): Float = com.ricemath.finitemath.FiniteMath.irrDated(amounts, times)

    /**
     * Tells you what cash flows on dates are worth today (XNPV, a 365-day year).
     * The days are day numbers; only the differences to the first day count.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts; at least one, all finite
     * @param dayNumbers the day of each amount as a whole day number; none before the first
     * @return The present value at the first day.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xnpv_f32`
     */
    fun xnpv(rate: Float, amounts: FloatArray, dayNumbers: LongArray): Float = com.ricemath.finitemath.FiniteMath.xnpv(rate, amounts, dayNumbers)

    /**
     * Same as [xnpv] with dates. A date has no time of day.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts
     * @param dates the date of each amount
     * @return The present value at the first date.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: none
     */
    fun xnpv(rate: Float, amounts: FloatArray, dates: Array<LocalDate>): Float = com.ricemath.finitemath.FiniteMath.xnpv(rate, amounts, dates)

    /**
     * Tells you what cash flows on dates are worth today with a year of your own length in days.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per year; finite, greater than -1
     * @param amounts the amounts
     * @param dayNumbers the day of each amount as a whole day number
     * @param yearDays the number of days in a year; finite, above 0
     * @return The present value at the first day.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xnpv_with_f32`
     */
    fun xnpvWith(rate: Float, amounts: FloatArray, dayNumbers: LongArray, yearDays: Float): Float = com.ricemath.finitemath.FiniteMath.xnpvWith(rate, amounts, dayNumbers, yearDays)

    /**
     * Tells you the yearly return of cash flows on dates (XIRR), the root nearest to the guess.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param amounts the amounts; one positive and one negative at least
     * @param dayNumbers the day of each amount as a whole day number
     * @param guess the starting rate; 0.1 is usual
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xirr_f32`
     */
    fun xirr(amounts: FloatArray, dayNumbers: LongArray, guess: Float): Float = com.ricemath.finitemath.FiniteMath.xirr(amounts, dayNumbers, guess)

    /**
     * Same as [xirr] with dates. A date has no time of day.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param amounts the amounts
     * @param dates the date of each amount
     * @param guess the starting rate
     * @return The rate per year, as a decimal.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: none
     */
    fun xirr(amounts: FloatArray, dates: Array<LocalDate>, guess: Float): Float = com.ricemath.finitemath.FiniteMath.xirr(amounts, dates, guess)

    /**
     * Finds every rate between two limits at which cash flows on dates are worth 0. A double root can be missed.
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param amounts the amounts
     * @param dayNumbers the day of each amount as a whole day number
     * @param low the lowest rate; finite
     * @param high the highest rate; above `low`
     * @return The rates found, from low to high; an empty array when there is none.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xirr_all_f32`
     */
    fun xirrAll(amounts: FloatArray, dayNumbers: LongArray, low: Float, high: Float): FloatArray = com.ricemath.finitemath.FiniteMath.xirrAll(amounts, dayNumbers, low, high)

    /**
     * Tells you the present value of cash flows on dates with its standard deviation (first order, independent inputs).
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param rate decimal rate per year
     * @param rateStdDev standard deviation of the rate; 0 or more
     * @param amounts the amounts
     * @param amountStdDevs standard deviation of each amount; same length as `amounts`
     * @param dayNumbers the day of each amount as a whole day number
     * @return The value and its standard deviation.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xnpv_u_f32`
     */
    fun xnpvU(rate: Float, rateStdDev: Float, amounts: FloatArray, amountStdDevs: FloatArray, dayNumbers: LongArray): Measured = com.ricemath.finitemath.FiniteMath.xnpvU(rate, rateStdDev, amounts, amountStdDevs, dayNumbers)

    /**
     * Tells you the yearly return of cash flows on dates with its standard deviation (first order, independent inputs).
     * This form uses `float`; the C library calculates in single precision.
     *
     * @param amounts the amounts
     * @param amountStdDevs standard deviation of each amount; same length as `amounts`
     * @param dayNumbers the day of each amount as a whole day number
     * @param guess the starting rate
     * @return The rate and its standard deviation.
     * @throws FiniteMathException when the C library rejects an input; the exception names the error kind
     * @see C function: `rm_finite_xirr_u_f32`
     */
    fun xirrU(amounts: FloatArray, amountStdDevs: FloatArray, dayNumbers: LongArray, guess: Float): Measured = com.ricemath.finitemath.FiniteMath.xirrU(amounts, amountStdDevs, dayNumbers, guess)
}
