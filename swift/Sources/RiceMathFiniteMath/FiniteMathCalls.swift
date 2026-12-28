// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Plain calls.

import CRiceMathFiniteMath

extension FiniteMath {
    /// Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
    ///
    /// C function: `rm_finite_fv`.
    public static func fv(rate: Double, nper: Double, pmt: Double, pv: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_fv(rate, nper, pmt, pv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "fv")
        }
        return out
    }

    /// Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
    ///
    /// C function: `rm_finite_fv_f32`.
    @_disfavoredOverload
    public static func fv(rate: Float, nper: Float, pmt: Float, pv: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_fv_f32(rate, nper, pmt, pv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "fv")
        }
        return out
    }

    /// Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
    ///
    /// C function: `rm_finite_pv`.
    public static func pv(rate: Double, nper: Double, pmt: Double, fv: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_pv(rate, nper, pmt, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pv")
        }
        return out
    }

    /// Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
    ///
    /// C function: `rm_finite_pv_f32`.
    @_disfavoredOverload
    public static func pv(rate: Float, nper: Float, pmt: Float, fv: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_pv_f32(rate, nper, pmt, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pv")
        }
        return out
    }

    /// Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
    ///
    /// C function: `rm_finite_pmt`.
    public static func pmt(rate: Double, nper: Double, pv: Double, fv: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_pmt(rate, nper, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pmt")
        }
        return out
    }

    /// Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
    ///
    /// C function: `rm_finite_pmt_f32`.
    @_disfavoredOverload
    public static func pmt(rate: Float, nper: Float, pv: Float, fv: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_pmt_f32(rate, nper, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pmt")
        }
        return out
    }

    /// Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
    ///
    /// C function: `rm_finite_nper`.
    public static func nper(rate: Double, pmt: Double, pv: Double, fv: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_nper(rate, pmt, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nper")
        }
        return out
    }

    /// Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
    ///
    /// C function: `rm_finite_nper_f32`.
    @_disfavoredOverload
    public static func nper(rate: Float, pmt: Float, pv: Float, fv: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_nper_f32(rate, pmt, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nper")
        }
        return out
    }

    /// Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
    ///
    /// C function: `rm_finite_rate`.
    public static func rate(nper: Double, pmt: Double, pv: Double, fv: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_rate(nper, pmt, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "rate")
        }
        return out
    }

    /// Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
    ///
    /// C function: `rm_finite_rate_f32`.
    @_disfavoredOverload
    public static func rate(nper: Float, pmt: Float, pv: Float, fv: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_rate_f32(nper, pmt, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "rate")
        }
        return out
    }

    /// Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
    ///
    /// C function: `rm_finite_ipmt`.
    public static func ipmt(rate: Double, per: UInt32, nper: Double, pv: Double, fv: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_ipmt(rate, per, nper, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ipmt")
        }
        return out
    }

    /// Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
    ///
    /// C function: `rm_finite_ipmt_f32`.
    @_disfavoredOverload
    public static func ipmt(rate: Float, per: UInt32, nper: Float, pv: Float, fv: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_ipmt_f32(rate, per, nper, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ipmt")
        }
        return out
    }

    /// Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
    ///
    /// C function: `rm_finite_ppmt`.
    public static func ppmt(rate: Double, per: UInt32, nper: Double, pv: Double, fv: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_ppmt(rate, per, nper, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ppmt")
        }
        return out
    }

    /// Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
    ///
    /// C function: `rm_finite_ppmt_f32`.
    @_disfavoredOverload
    public static func ppmt(rate: Float, per: UInt32, nper: Float, pv: Float, fv: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_ppmt_f32(rate, per, nper, pv, fv, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ppmt")
        }
        return out
    }

    /// Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
    ///
    /// C function: `rm_finite_simple_interest`.
    public static func simpleInterest(principal: Double, rate: Double, time: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_simple_interest(principal, rate, time, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "simpleInterest")
        }
        return out
    }

    /// Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
    ///
    /// C function: `rm_finite_simple_interest_f32`.
    @_disfavoredOverload
    public static func simpleInterest(principal: Float, rate: Float, time: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_simple_interest_f32(principal, rate, time, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "simpleInterest")
        }
        return out
    }

    /// Tells you how much money you have after interest is added to the amount again and again.
    ///
    /// C function: `rm_finite_compound_amount`.
    public static func compoundAmount(principal: Double, annualRate: Double, periodsPerYear: UInt32, years: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_compound_amount(principal, annualRate, periodsPerYear, years, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "compoundAmount")
        }
        return out
    }

    /// Tells you how much money you have after interest is added to the amount again and again.
    ///
    /// C function: `rm_finite_compound_amount_f32`.
    @_disfavoredOverload
    public static func compoundAmount(principal: Float, annualRate: Float, periodsPerYear: UInt32, years: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_compound_amount_f32(principal, annualRate, periodsPerYear, years, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "compoundAmount")
        }
        return out
    }

    /// Tells you how much money you have when interest is added at every moment.
    ///
    /// C function: `rm_finite_continuous_amount`.
    public static func continuousAmount(principal: Double, annualRate: Double, years: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_continuous_amount(principal, annualRate, years, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "continuousAmount")
        }
        return out
    }

    /// Tells you how much money you have when interest is added at every moment.
    ///
    /// C function: `rm_finite_continuous_amount_f32`.
    @_disfavoredOverload
    public static func continuousAmount(principal: Float, annualRate: Float, years: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_continuous_amount_f32(principal, annualRate, years, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "continuousAmount")
        }
        return out
    }

    /// Tells you the real yearly rate that you get when interest is added several times a year.
    ///
    /// C function: `rm_finite_effective_rate`.
    public static func effectiveRate(nominalRate: Double, periodsPerYear: UInt32) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_effective_rate(nominalRate, periodsPerYear, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "effectiveRate")
        }
        return out
    }

    /// Tells you the real yearly rate that you get when interest is added several times a year.
    ///
    /// C function: `rm_finite_effective_rate_f32`.
    @_disfavoredOverload
    public static func effectiveRate(nominalRate: Float, periodsPerYear: UInt32) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_effective_rate_f32(nominalRate, periodsPerYear, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "effectiveRate")
        }
        return out
    }

    /// Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
    ///
    /// C function: `rm_finite_nominal_rate`.
    public static func nominalRate(effectiveRate: Double, periodsPerYear: UInt32) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_nominal_rate(effectiveRate, periodsPerYear, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nominalRate")
        }
        return out
    }

    /// Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
    ///
    /// C function: `rm_finite_nominal_rate_f32`.
    @_disfavoredOverload
    public static func nominalRate(effectiveRate: Float, periodsPerYear: UInt32) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_nominal_rate_f32(effectiveRate, periodsPerYear, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nominalRate")
        }
        return out
    }

    /// Tells you how long it takes for money to double, triple or grow by any other factor.
    ///
    /// C function: `rm_finite_time_to_multiple`.
    public static func timeToMultiple(rate: Double, multiple: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_time_to_multiple(rate, multiple, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "timeToMultiple")
        }
        return out
    }

    /// Tells you how long it takes for money to double, triple or grow by any other factor.
    ///
    /// C function: `rm_finite_time_to_multiple_f32`.
    @_disfavoredOverload
    public static func timeToMultiple(rate: Float, multiple: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_time_to_multiple_f32(rate, multiple, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "timeToMultiple")
        }
        return out
    }

    /// Tells you what a series of equal payments is worth today.
    ///
    /// C function: `rm_finite_annuity_pv`.
    public static func annuityPv(rate: Double, nper: Double, payment: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_annuity_pv(rate, nper, payment, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityPv")
        }
        return out
    }

    /// Tells you what a series of equal payments is worth today.
    ///
    /// C function: `rm_finite_annuity_pv_f32`.
    @_disfavoredOverload
    public static func annuityPv(rate: Float, nper: Float, payment: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_annuity_pv_f32(rate, nper, payment, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityPv")
        }
        return out
    }

    /// Tells you how much a series of equal payments grows to by the end.
    ///
    /// C function: `rm_finite_annuity_fv`.
    public static func annuityFv(rate: Double, nper: Double, payment: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_annuity_fv(rate, nper, payment, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityFv")
        }
        return out
    }

    /// Tells you how much a series of equal payments grows to by the end.
    ///
    /// C function: `rm_finite_annuity_fv_f32`.
    @_disfavoredOverload
    public static func annuityFv(rate: Float, nper: Float, payment: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_annuity_fv_f32(rate, nper, payment, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityFv")
        }
        return out
    }

    /// Tells you what a series of payments is worth today when each payment is larger than the one before.
    ///
    /// C function: `rm_finite_growing_annuity_pv`.
    public static func growingAnnuityPv(rate: Double, growth: Double, nper: Double, payment: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_growing_annuity_pv(rate, growth, nper, payment, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingAnnuityPv")
        }
        return out
    }

    /// Tells you what a series of payments is worth today when each payment is larger than the one before.
    ///
    /// C function: `rm_finite_growing_annuity_pv_f32`.
    @_disfavoredOverload
    public static func growingAnnuityPv(rate: Float, growth: Float, nper: Float, payment: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_growing_annuity_pv_f32(rate, growth, nper, payment, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingAnnuityPv")
        }
        return out
    }

    /// Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
    ///
    /// C function: `rm_finite_perpetuity`.
    public static func perpetuity(rate: Double, payment: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_perpetuity(rate, payment, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "perpetuity")
        }
        return out
    }

    /// Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
    ///
    /// C function: `rm_finite_perpetuity_f32`.
    @_disfavoredOverload
    public static func perpetuity(rate: Float, payment: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_perpetuity_f32(rate, payment, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "perpetuity")
        }
        return out
    }

    /// Tells you what a never-ending payment that grows each period is worth today.
    ///
    /// C function: `rm_finite_growing_perpetuity`.
    public static func growingPerpetuity(rate: Double, growth: Double, payment: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_growing_perpetuity(rate, growth, payment, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingPerpetuity")
        }
        return out
    }

    /// Tells you what a never-ending payment that grows each period is worth today.
    ///
    /// C function: `rm_finite_growing_perpetuity_f32`.
    @_disfavoredOverload
    public static func growingPerpetuity(rate: Float, growth: Float, payment: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_growing_perpetuity_f32(rate, growth, payment, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingPerpetuity")
        }
        return out
    }

    /// Tells you how much to save in each period to reach a target amount.
    ///
    /// C function: `rm_finite_sinking_fund_payment`.
    public static func sinkingFundPayment(rate: Double, nper: Double, futureValue: Double, when: When = .end) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_sinking_fund_payment(rate, nper, futureValue, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sinkingFundPayment")
        }
        return out
    }

    /// Tells you how much to save in each period to reach a target amount.
    ///
    /// C function: `rm_finite_sinking_fund_payment_f32`.
    @_disfavoredOverload
    public static func sinkingFundPayment(rate: Float, nper: Float, futureValue: Float, when: When = .end) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_sinking_fund_payment_f32(rate, nper, futureValue, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sinkingFundPayment")
        }
        return out
    }

    /// Tells you the loss of value of an asset in each period when it loses the same amount every period.
    ///
    /// C function: `rm_finite_straight_line`.
    public static func straightLine(cost: Double, salvage: Double, life: UInt32) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_straight_line(cost, salvage, life, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "straightLine")
        }
        return out
    }

    /// Tells you the loss of value of an asset in each period when it loses the same amount every period.
    ///
    /// C function: `rm_finite_straight_line_f32`.
    @_disfavoredOverload
    public static func straightLine(cost: Float, salvage: Float, life: UInt32) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_straight_line_f32(cost, salvage, life, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "straightLine")
        }
        return out
    }

    /// Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
    ///
    /// C function: `rm_finite_declining_balance`.
    public static func decliningBalance(cost: Double, salvage: Double, life: UInt32, period: UInt32) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_declining_balance(cost, salvage, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "decliningBalance")
        }
        return out
    }

    /// Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
    ///
    /// C function: `rm_finite_declining_balance_f32`.
    @_disfavoredOverload
    public static func decliningBalance(cost: Float, salvage: Float, life: UInt32, period: UInt32) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_declining_balance_f32(cost, salvage, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "decliningBalance")
        }
        return out
    }

    /// Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
    ///
    /// C function: `rm_finite_double_declining_balance`.
    public static func doubleDecliningBalance(cost: Double, salvage: Double, life: UInt32, period: UInt32) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_double_declining_balance(cost, salvage, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "doubleDecliningBalance")
        }
        return out
    }

    /// Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
    ///
    /// C function: `rm_finite_double_declining_balance_f32`.
    @_disfavoredOverload
    public static func doubleDecliningBalance(cost: Float, salvage: Float, life: UInt32, period: UInt32) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_double_declining_balance_f32(cost, salvage, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "doubleDecliningBalance")
        }
        return out
    }

    /// Tells you the loss of value of an asset in one period when it loses more in the early years.
    ///
    /// C function: `rm_finite_sum_of_years_digits`.
    public static func sumOfYearsDigits(cost: Double, salvage: Double, life: UInt32, period: UInt32) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_sum_of_years_digits(cost, salvage, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sumOfYearsDigits")
        }
        return out
    }

    /// Tells you the loss of value of an asset in one period when it loses more in the early years.
    ///
    /// C function: `rm_finite_sum_of_years_digits_f32`.
    @_disfavoredOverload
    public static func sumOfYearsDigits(cost: Float, salvage: Float, life: UInt32, period: UInt32) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_sum_of_years_digits_f32(cost, salvage, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sumOfYearsDigits")
        }
        return out
    }

    /// Tells you how much you still owe on a loan after some payments.
    ///
    /// C function: `rm_finite_balance_after`.
    public static func balanceAfter(rate: Double, nper: UInt32, principal: Double, k: UInt32) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_balance_after(rate, nper, principal, k, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "balanceAfter")
        }
        return out
    }

    /// Tells you how much you still owe on a loan after some payments.
    ///
    /// C function: `rm_finite_balance_after_f32`.
    @_disfavoredOverload
    public static func balanceAfter(rate: Float, nper: UInt32, principal: Float, k: UInt32) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_balance_after_f32(rate, nper, principal, k, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "balanceAfter")
        }
        return out
    }

    /// Tells you how much interest you pay over the whole life of a loan.
    ///
    /// C function: `rm_finite_total_interest`.
    public static func totalInterest(rate: Double, nper: UInt32, principal: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_total_interest(rate, nper, principal, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalInterest")
        }
        return out
    }

    /// Tells you how much interest you pay over the whole life of a loan.
    ///
    /// C function: `rm_finite_total_interest_f32`.
    @_disfavoredOverload
    public static func totalInterest(rate: Float, nper: UInt32, principal: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_total_interest_f32(rate, nper, principal, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalInterest")
        }
        return out
    }

    /// Tells you the total of all payments of a loan.
    ///
    /// C function: `rm_finite_total_paid`.
    public static func totalPaid(rate: Double, nper: UInt32, principal: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_total_paid(rate, nper, principal, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalPaid")
        }
        return out
    }

    /// Tells you the total of all payments of a loan.
    ///
    /// C function: `rm_finite_total_paid_f32`.
    @_disfavoredOverload
    public static func totalPaid(rate: Float, nper: UInt32, principal: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_total_paid_f32(rate, nper, principal, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalPaid")
        }
        return out
    }

    /// Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
    ///
    /// C function: `rm_finite_npv`.
    public static func npv(rate: Double, values: [Double]) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_npv(rate, values, values.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "npv")
        }
        return out
    }

    /// Tells you what a list of payments and receipts is worth today. Use it to compare two projects.
    ///
    /// C function: `rm_finite_npv_f32`.
    @_disfavoredOverload
    public static func npv(rate: Float, values: [Float]) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_npv_f32(rate, values, values.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "npv")
        }
        return out
    }

    /// Tells you the return of a project: the rate at which its payments and receipts cancel out.
    ///
    /// C function: `rm_finite_irr`.
    public static func irr(values: [Double]) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_irr(values, values.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "irr")
        }
        return out
    }

    /// Tells you the return of a project: the rate at which its payments and receipts cancel out.
    ///
    /// C function: `rm_finite_irr_f32`.
    @_disfavoredOverload
    public static func irr(values: [Float]) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_irr_f32(values, values.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "irr")
        }
        return out
    }

    /// Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
    ///
    /// C function: `rm_finite_mirr`.
    public static func mirr(values: [Double], financeRate: Double, reinvestRate: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_mirr(values, values.count, financeRate, reinvestRate, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "mirr")
        }
        return out
    }

    /// Tells you the return of a project when you borrow at one rate and invest the gains at another rate.
    ///
    /// C function: `rm_finite_mirr_f32`.
    @_disfavoredOverload
    public static func mirr(values: [Float], financeRate: Float, reinvestRate: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_mirr_f32(values, values.count, financeRate, reinvestRate, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "mirr")
        }
        return out
    }

    /// Tells you what a bond is worth at a yield: the dirty price, the accrued interest and the clean price.
    ///
    /// C function: `rm_finite_bond_price`.
    public static func bondPrice(face: Double, couponRate: Double, frequency: UInt32, periods: UInt32, redemption: Double, nextCouponFraction: Double, yieldRate: Double) throws -> BondPrice<Double> {
        var out = [Double](repeating: 0, count: 3)
        var detail = rm_finite_error_detail()
        let status = rm_finite_bond_price(face, couponRate, frequency, periods, redemption, nextCouponFraction, yieldRate, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "bondPrice")
        }
        return BondPrice<Double>(dirty: out[0], accrued: out[1], clean: out[2])
    }

    /// Tells you the yield that a given dirty price means.
    ///
    /// C function: `rm_finite_bond_yield`.
    public static func bondYield(dirtyPrice: Double, face: Double, couponRate: Double, frequency: UInt32, periods: UInt32, redemption: Double, nextCouponFraction: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_bond_yield(dirtyPrice, face, couponRate, frequency, periods, redemption, nextCouponFraction, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "bondYield")
        }
        return out
    }

    /// Tells you how much the price of a bond moves when the yield moves.
    ///
    /// C function: `rm_finite_bond_duration`.
    public static func bondDuration(face: Double, couponRate: Double, frequency: UInt32, periods: UInt32, redemption: Double, nextCouponFraction: Double, yieldRate: Double) throws -> BondDuration<Double> {
        var out = [Double](repeating: 0, count: 4)
        var detail = rm_finite_error_detail()
        let status = rm_finite_bond_duration(face, couponRate, frequency, periods, redemption, nextCouponFraction, yieldRate, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "bondDuration")
        }
        return BondDuration<Double>(macaulay: out[0], modified: out[1], convexity: out[2], priceChange: out[3])
    }

    /// Tells you what a bond without coupons is worth now.
    ///
    /// C function: `rm_finite_zero_coupon_price`.
    public static func zeroCouponPrice(face: Double, yieldRate: Double, frequency: UInt32, years: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_zero_coupon_price(face, yieldRate, frequency, years, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "zeroCouponPrice")
        }
        return out
    }

    /// Tells you the yield of a bond without coupons, from its price.
    ///
    /// C function: `rm_finite_zero_coupon_yield`.
    public static func zeroCouponYield(price: Double, face: Double, frequency: UInt32, years: Double) throws -> Double {
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_zero_coupon_yield(price, face, frequency, years, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "zeroCouponYield")
        }
        return out
    }

    /// Tells you what a bond is worth at a yield: the dirty price, the accrued interest and the clean price.
    ///
    /// C function: `rm_finite_bond_price_f32`.
    @_disfavoredOverload
    public static func bondPrice(face: Float, couponRate: Float, frequency: UInt32, periods: UInt32, redemption: Float, nextCouponFraction: Float, yieldRate: Float) throws -> BondPrice<Float> {
        var out = [Float](repeating: 0, count: 3)
        var detail = rm_finite_error_detail()
        let status = rm_finite_bond_price_f32(face, couponRate, frequency, periods, redemption, nextCouponFraction, yieldRate, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "bondPrice")
        }
        return BondPrice<Float>(dirty: out[0], accrued: out[1], clean: out[2])
    }

    /// Tells you the yield that a given dirty price means.
    ///
    /// C function: `rm_finite_bond_yield_f32`.
    @_disfavoredOverload
    public static func bondYield(dirtyPrice: Float, face: Float, couponRate: Float, frequency: UInt32, periods: UInt32, redemption: Float, nextCouponFraction: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_bond_yield_f32(dirtyPrice, face, couponRate, frequency, periods, redemption, nextCouponFraction, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "bondYield")
        }
        return out
    }

    /// Tells you how much the price of a bond moves when the yield moves.
    ///
    /// C function: `rm_finite_bond_duration_f32`.
    @_disfavoredOverload
    public static func bondDuration(face: Float, couponRate: Float, frequency: UInt32, periods: UInt32, redemption: Float, nextCouponFraction: Float, yieldRate: Float) throws -> BondDuration<Float> {
        var out = [Float](repeating: 0, count: 4)
        var detail = rm_finite_error_detail()
        let status = rm_finite_bond_duration_f32(face, couponRate, frequency, periods, redemption, nextCouponFraction, yieldRate, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "bondDuration")
        }
        return BondDuration<Float>(macaulay: out[0], modified: out[1], convexity: out[2], priceChange: out[3])
    }

    /// Tells you what a bond without coupons is worth now.
    ///
    /// C function: `rm_finite_zero_coupon_price_f32`.
    @_disfavoredOverload
    public static func zeroCouponPrice(face: Float, yieldRate: Float, frequency: UInt32, years: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_zero_coupon_price_f32(face, yieldRate, frequency, years, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "zeroCouponPrice")
        }
        return out
    }

    /// Tells you the yield of a bond without coupons, from its price.
    ///
    /// C function: `rm_finite_zero_coupon_yield_f32`.
    @_disfavoredOverload
    public static func zeroCouponYield(price: Float, face: Float, frequency: UInt32, years: Float) throws -> Float {
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_zero_coupon_yield_f32(price, face, frequency, years, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "zeroCouponYield")
        }
        return out
    }

    /// Tells you how many days there are from one date to another.
    ///
    /// C function: `rm_finite_days_between`.
    public static func daysBetween(startYear: Int32, startMonth: UInt32, startDay: UInt32, endYear: Int32, endMonth: UInt32, endDay: UInt32) throws -> Int64 {
        var out: Int64 = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_days_between(startYear, startMonth, startDay, endYear, endMonth, endDay, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "daysBetween")
        }
        return out
    }

    /// Tells you whether a year has 366 days.
    ///
    /// C function: `rm_finite_is_leap_year`.
    public static func isLeapYear(year: Int32) throws -> Bool {
        var out: Int32 = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_is_leap_year(year, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "isLeapYear")
        }
        return out != 0
    }

    /// Adds two tables of numbers, cell by cell.
    ///
    /// C function: `rm_finite_add`.
    public static func add(rows: Int, cols: Int, a: [Double], b: [Double]) throws -> [Double] {
        guard rows >= 0 && cols >= 0 else { throw FiniteMathError.invalid("dimension", function: "add") }
        guard a.count == rows*cols else { throw FiniteMathError.length("a", expected: rows*cols, found: a.count, function: "add") }
        guard b.count == rows*cols else { throw FiniteMathError.length("b", expected: rows*cols, found: b.count, function: "add") }
        var out = [Double](repeating: 0, count: rows*cols)
        var detail = rm_finite_error_detail()
        let status = rm_finite_add(rows, cols, a, b, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "add")
        }
        return out
    }

    /// Adds two tables of numbers, cell by cell.
    ///
    /// C function: `rm_finite_add_f32`.
    @_disfavoredOverload
    public static func add(rows: Int, cols: Int, a: [Float], b: [Float]) throws -> [Float] {
        guard rows >= 0 && cols >= 0 else { throw FiniteMathError.invalid("dimension", function: "add") }
        guard a.count == rows*cols else { throw FiniteMathError.length("a", expected: rows*cols, found: a.count, function: "add") }
        guard b.count == rows*cols else { throw FiniteMathError.length("b", expected: rows*cols, found: b.count, function: "add") }
        var out = [Float](repeating: 0, count: rows*cols)
        var detail = rm_finite_error_detail()
        let status = rm_finite_add_f32(rows, cols, a, b, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "add")
        }
        return out
    }

    /// Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
    ///
    /// C function: `rm_finite_multiply`.
    public static func multiply(m: Int, k: Int, p: Int, a: [Double], b: [Double]) throws -> [Double] {
        guard m >= 0 && k >= 0 && p >= 0 else { throw FiniteMathError.invalid("dimension", function: "multiply") }
        guard a.count == m*k else { throw FiniteMathError.length("a", expected: m*k, found: a.count, function: "multiply") }
        guard b.count == k*p else { throw FiniteMathError.length("b", expected: k*p, found: b.count, function: "multiply") }
        var out = [Double](repeating: 0, count: m*p)
        var detail = rm_finite_error_detail()
        let status = rm_finite_multiply(m, k, p, a, b, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "multiply")
        }
        return out
    }

    /// Combines two tables of numbers into one, for example to apply a set of prices to a set of quantities.
    ///
    /// C function: `rm_finite_multiply_f32`.
    @_disfavoredOverload
    public static func multiply(m: Int, k: Int, p: Int, a: [Float], b: [Float]) throws -> [Float] {
        guard m >= 0 && k >= 0 && p >= 0 else { throw FiniteMathError.invalid("dimension", function: "multiply") }
        guard a.count == m*k else { throw FiniteMathError.length("a", expected: m*k, found: a.count, function: "multiply") }
        guard b.count == k*p else { throw FiniteMathError.length("b", expected: k*p, found: b.count, function: "multiply") }
        var out = [Float](repeating: 0, count: m*p)
        var detail = rm_finite_error_detail()
        let status = rm_finite_multiply_f32(m, k, p, a, b, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "multiply")
        }
        return out
    }

    /// Applies a table of numbers to itself several times. Use it to look many steps ahead.
    ///
    /// C function: `rm_finite_power`.
    public static func power(n: Int, a: [Double], e: UInt32) throws -> [Double] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "power") }
        guard a.count == n*n else { throw FiniteMathError.length("a", expected: n*n, found: a.count, function: "power") }
        var work = [Double](repeating: 0, count: 2*n*n)
        var out = [Double](repeating: 0, count: n*n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_power(n, a, e, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "power")
        }
        return out
    }

    /// Applies a table of numbers to itself several times. Use it to look many steps ahead.
    ///
    /// C function: `rm_finite_power_f32`.
    @_disfavoredOverload
    public static func power(n: Int, a: [Float], e: UInt32) throws -> [Float] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "power") }
        guard a.count == n*n else { throw FiniteMathError.length("a", expected: n*n, found: a.count, function: "power") }
        var work = [Float](repeating: 0, count: 2*n*n)
        var out = [Float](repeating: 0, count: n*n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_power_f32(n, a, e, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "power")
        }
        return out
    }

    /// Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
    ///
    /// C function: `rm_finite_determinant`.
    public static func determinant(n: Int, a: [Double]) throws -> Double {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "determinant") }
        guard a.count == n*n else { throw FiniteMathError.length("a", expected: n*n, found: a.count, function: "determinant") }
        var work = [Double](repeating: 0, count: n*n)
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_determinant(n, a, &work, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "determinant")
        }
        return out
    }

    /// Tells you one number that sums up a square table. A value of 0 means that the table cannot be reversed.
    ///
    /// C function: `rm_finite_determinant_f32`.
    @_disfavoredOverload
    public static func determinant(n: Int, a: [Float]) throws -> Float {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "determinant") }
        guard a.count == n*n else { throw FiniteMathError.length("a", expected: n*n, found: a.count, function: "determinant") }
        var work = [Float](repeating: 0, count: n*n)
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_determinant_f32(n, a, &work, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "determinant")
        }
        return out
    }

    /// Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
    ///
    /// C function: `rm_finite_solve`.
    public static func solve(n: Int, a: [Double], b: [Double]) throws -> [Double] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "solve") }
        guard a.count == n*n else { throw FiniteMathError.length("a", expected: n*n, found: a.count, function: "solve") }
        guard b.count == n else { throw FiniteMathError.length("b", expected: n, found: b.count, function: "solve") }
        var work = [Double](repeating: 0, count: n*n)
        var out = [Double](repeating: 0, count: n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_solve(n, a, b, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "solve")
        }
        return out
    }

    /// Finds the unknown amounts that satisfy several linked equations at once. For example, it finds the prices when you know the totals of several baskets.
    ///
    /// C function: `rm_finite_solve_f32`.
    @_disfavoredOverload
    public static func solve(n: Int, a: [Float], b: [Float]) throws -> [Float] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "solve") }
        guard a.count == n*n else { throw FiniteMathError.length("a", expected: n*n, found: a.count, function: "solve") }
        guard b.count == n else { throw FiniteMathError.length("b", expected: n, found: b.count, function: "solve") }
        var work = [Float](repeating: 0, count: n*n)
        var out = [Float](repeating: 0, count: n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_solve_f32(n, a, b, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "solve")
        }
        return out
    }

    /// Finds the table that undoes another table.
    ///
    /// C function: `rm_finite_inverse`.
    public static func inverse(n: Int, a: [Double]) throws -> [Double] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "inverse") }
        guard a.count == n*n else { throw FiniteMathError.length("a", expected: n*n, found: a.count, function: "inverse") }
        var work = [Double](repeating: 0, count: n*n)
        var out = [Double](repeating: 0, count: n*n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_inverse(n, a, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "inverse")
        }
        return out
    }

    /// Finds the table that undoes another table.
    ///
    /// C function: `rm_finite_inverse_f32`.
    @_disfavoredOverload
    public static func inverse(n: Int, a: [Float]) throws -> [Float] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "inverse") }
        guard a.count == n*n else { throw FiniteMathError.length("a", expected: n*n, found: a.count, function: "inverse") }
        var work = [Float](repeating: 0, count: n*n)
        var out = [Float](repeating: 0, count: n*n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_inverse_f32(n, a, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "inverse")
        }
        return out
    }

    /// Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
    ///
    /// C function: `rm_finite_is_row_stochastic`.
    public static func isRowStochastic(n: Int, p: [Double], tol: Double) throws -> Bool {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "isRowStochastic") }
        guard p.count == n*n else { throw FiniteMathError.length("p", expected: n*n, found: p.count, function: "isRowStochastic") }
        var out: Int32 = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_is_row_stochastic(n, p, tol, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "isRowStochastic")
        }
        return out != 0
    }

    /// Checks that a table of chances is valid: no chance is below 0, and each row sums to 1.
    ///
    /// C function: `rm_finite_is_row_stochastic_f32`.
    @_disfavoredOverload
    public static func isRowStochastic(n: Int, p: [Float], tol: Float) throws -> Bool {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "isRowStochastic") }
        guard p.count == n*n else { throw FiniteMathError.length("p", expected: n*n, found: p.count, function: "isRowStochastic") }
        var out: Int32 = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_is_row_stochastic_f32(n, p, tol, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "isRowStochastic")
        }
        return out != 0
    }

    /// Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
    ///
    /// C function: `rm_finite_distribution_after`.
    public static func distributionAfter(n: Int, p: [Double], start: [Double], steps: UInt32) throws -> [Double] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "distributionAfter") }
        guard p.count == n*n else { throw FiniteMathError.length("p", expected: n*n, found: p.count, function: "distributionAfter") }
        guard start.count == n else { throw FiniteMathError.length("start", expected: n, found: start.count, function: "distributionAfter") }
        var work = [Double](repeating: 0, count: n)
        var out = [Double](repeating: 0, count: n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_distribution_after(n, p, start, steps, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "distributionAfter")
        }
        return out
    }

    /// Tells you how likely each state is after a number of steps. For example, it tells you the share of customers that use each shop next year.
    ///
    /// C function: `rm_finite_distribution_after_f32`.
    @_disfavoredOverload
    public static func distributionAfter(n: Int, p: [Float], start: [Float], steps: UInt32) throws -> [Float] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "distributionAfter") }
        guard p.count == n*n else { throw FiniteMathError.length("p", expected: n*n, found: p.count, function: "distributionAfter") }
        guard start.count == n else { throw FiniteMathError.length("start", expected: n, found: start.count, function: "distributionAfter") }
        var work = [Float](repeating: 0, count: n)
        var out = [Float](repeating: 0, count: n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_distribution_after_f32(n, p, start, steps, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "distributionAfter")
        }
        return out
    }

    /// Tells you the long-term share of time in each state, when the chain runs for a very long time.
    ///
    /// C function: `rm_finite_stationary_distribution`.
    public static func stationaryDistribution(n: Int, p: [Double]) throws -> [Double] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "stationaryDistribution") }
        guard p.count == n*n else { throw FiniteMathError.length("p", expected: n*n, found: p.count, function: "stationaryDistribution") }
        var work = [Double](repeating: 0, count: 2*n*n+n)
        var out = [Double](repeating: 0, count: n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_stationary_distribution(n, p, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "stationaryDistribution")
        }
        return out
    }

    /// Tells you the long-term share of time in each state, when the chain runs for a very long time.
    ///
    /// C function: `rm_finite_stationary_distribution_f32`.
    @_disfavoredOverload
    public static func stationaryDistribution(n: Int, p: [Float]) throws -> [Float] {
        guard n >= 0 else { throw FiniteMathError.invalid("dimension", function: "stationaryDistribution") }
        guard p.count == n*n else { throw FiniteMathError.length("p", expected: n*n, found: p.count, function: "stationaryDistribution") }
        var work = [Float](repeating: 0, count: 2*n*n+n)
        var out = [Float](repeating: 0, count: n)
        var detail = rm_finite_error_detail()
        let status = rm_finite_stationary_distribution_f32(n, p, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "stationaryDistribution")
        }
        return out
    }

    /// Tells you how often the chain visits each transient state before it stops.
    ///
    /// C function: `rm_finite_fundamental_matrix`.
    public static func fundamentalMatrix(t: Int, q: [Double]) throws -> [Double] {
        guard t >= 0 else { throw FiniteMathError.invalid("dimension", function: "fundamentalMatrix") }
        guard q.count == t*t else { throw FiniteMathError.length("q", expected: t*t, found: q.count, function: "fundamentalMatrix") }
        var work = [Double](repeating: 0, count: 2*t*t)
        var out = [Double](repeating: 0, count: t*t)
        var detail = rm_finite_error_detail()
        let status = rm_finite_fundamental_matrix(t, q, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "fundamentalMatrix")
        }
        return out
    }

    /// Tells you how often the chain visits each transient state before it stops.
    ///
    /// C function: `rm_finite_fundamental_matrix_f32`.
    @_disfavoredOverload
    public static func fundamentalMatrix(t: Int, q: [Float]) throws -> [Float] {
        guard t >= 0 else { throw FiniteMathError.invalid("dimension", function: "fundamentalMatrix") }
        guard q.count == t*t else { throw FiniteMathError.length("q", expected: t*t, found: q.count, function: "fundamentalMatrix") }
        var work = [Float](repeating: 0, count: 2*t*t)
        var out = [Float](repeating: 0, count: t*t)
        var detail = rm_finite_error_detail()
        let status = rm_finite_fundamental_matrix_f32(t, q, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "fundamentalMatrix")
        }
        return out
    }

    /// Tells you how many steps the chain takes, on average, before it stops, from each transient state.
    ///
    /// C function: `rm_finite_expected_steps`.
    public static func expectedSteps(t: Int, q: [Double]) throws -> [Double] {
        guard t >= 0 else { throw FiniteMathError.invalid("dimension", function: "expectedSteps") }
        guard q.count == t*t else { throw FiniteMathError.length("q", expected: t*t, found: q.count, function: "expectedSteps") }
        var work = [Double](repeating: 0, count: 2*t*t+t)
        var out = [Double](repeating: 0, count: t)
        var detail = rm_finite_error_detail()
        let status = rm_finite_expected_steps(t, q, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "expectedSteps")
        }
        return out
    }

    /// Tells you how many steps the chain takes, on average, before it stops, from each transient state.
    ///
    /// C function: `rm_finite_expected_steps_f32`.
    @_disfavoredOverload
    public static func expectedSteps(t: Int, q: [Float]) throws -> [Float] {
        guard t >= 0 else { throw FiniteMathError.invalid("dimension", function: "expectedSteps") }
        guard q.count == t*t else { throw FiniteMathError.length("q", expected: t*t, found: q.count, function: "expectedSteps") }
        var work = [Float](repeating: 0, count: 2*t*t+t)
        var out = [Float](repeating: 0, count: t)
        var detail = rm_finite_error_detail()
        let status = rm_finite_expected_steps_f32(t, q, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "expectedSteps")
        }
        return out
    }

    /// Tells you the chance that the chain ends in each absorbing state, from each start state.
    ///
    /// C function: `rm_finite_absorption_probabilities`.
    public static func absorptionProbabilities(t: Int, a: Int, q: [Double], r: [Double]) throws -> [Double] {
        guard t >= 0 && a >= 0 else { throw FiniteMathError.invalid("dimension", function: "absorptionProbabilities") }
        guard q.count == t*t else { throw FiniteMathError.length("q", expected: t*t, found: q.count, function: "absorptionProbabilities") }
        guard r.count == t*a else { throw FiniteMathError.length("r", expected: t*a, found: r.count, function: "absorptionProbabilities") }
        var work = [Double](repeating: 0, count: 3*t*t)
        var out = [Double](repeating: 0, count: t*a)
        var detail = rm_finite_error_detail()
        let status = rm_finite_absorption_probabilities(t, a, q, r, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "absorptionProbabilities")
        }
        return out
    }

    /// Tells you the chance that the chain ends in each absorbing state, from each start state.
    ///
    /// C function: `rm_finite_absorption_probabilities_f32`.
    @_disfavoredOverload
    public static func absorptionProbabilities(t: Int, a: Int, q: [Float], r: [Float]) throws -> [Float] {
        guard t >= 0 && a >= 0 else { throw FiniteMathError.invalid("dimension", function: "absorptionProbabilities") }
        guard q.count == t*t else { throw FiniteMathError.length("q", expected: t*t, found: q.count, function: "absorptionProbabilities") }
        guard r.count == t*a else { throw FiniteMathError.length("r", expected: t*a, found: r.count, function: "absorptionProbabilities") }
        var work = [Float](repeating: 0, count: 3*t*t)
        var out = [Float](repeating: 0, count: t*a)
        var detail = rm_finite_error_detail()
        let status = rm_finite_absorption_probabilities_f32(t, a, q, r, &out, &work, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "absorptionProbabilities")
        }
        return out
    }

    /// Tells you what money paid at given times is worth now, when the times are in years.
    ///
    /// C function: `rm_finite_npv_dated`.
    public static func npvDated(rate: Double, amounts: [Double], times: [Double]) throws -> Double {
        guard times.count == amounts.count else { throw FiniteMathError.length("times", expected: amounts.count, found: times.count, function: "npvDated") }
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_npv_dated(rate, amounts, times, amounts.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "npvDated")
        }
        return out
    }

    /// Tells you the yearly rate of return of money paid at given times in years.
    ///
    /// C function: `rm_finite_irr_dated`.
    public static func irrDated(amounts: [Double], times: [Double]) throws -> Double {
        guard times.count == amounts.count else { throw FiniteMathError.length("times", expected: amounts.count, found: times.count, function: "irrDated") }
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_irr_dated(amounts, times, amounts.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "irrDated")
        }
        return out
    }

    /// Tells you what money paid on given days is worth on the first day (the spreadsheet function XNPV).
    ///
    /// C function: `rm_finite_xnpv`.
    public static func xnpv(rate: Double, amounts: [Double], dayNumbers: [Int64]) throws -> Double {
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xnpv") }
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xnpv(rate, amounts, dayNumbers, amounts.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xnpv")
        }
        return out
    }

    /// Tells you the same as `xnpv`, with a year of another length.
    ///
    /// C function: `rm_finite_xnpv_with`.
    public static func xnpvWith(rate: Double, amounts: [Double], dayNumbers: [Int64], yearDays: Double) throws -> Double {
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xnpvWith") }
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xnpv_with(rate, amounts, dayNumbers, amounts.count, yearDays, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xnpvWith")
        }
        return out
    }

    /// Tells you the yearly rate of return of money paid on given days (the spreadsheet function XIRR).
    ///
    /// C function: `rm_finite_xirr`.
    public static func xirr(amounts: [Double], dayNumbers: [Int64], guess: Double) throws -> Double {
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xirr") }
        var out: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xirr(amounts, dayNumbers, amounts.count, guess, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xirr")
        }
        return out
    }

    /// Tells you `xnpv` with the uncertainty that comes from an uncertain rate and uncertain amounts.
    ///
    /// C function: `rm_finite_xnpv_u`.
    public static func xnpvU(rate: Double, rateStdDev: Double, amounts: [Double], amountStdDevs: [Double], dayNumbers: [Int64]) throws -> Measured {
        guard amountStdDevs.count == amounts.count else { throw FiniteMathError.length("amountStdDevs", expected: amounts.count, found: amountStdDevs.count, function: "xnpvU") }
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xnpvU") }
        var outValue: Double = 0
        var outStdDev: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xnpv_u(rate, rateStdDev, amounts, amountStdDevs, dayNumbers, amounts.count, &outValue, &outStdDev, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xnpvU")
        }
        return Measured(value: outValue, stdDev: outStdDev)
    }

    /// Tells you `xirr` with the uncertainty that comes from uncertain amounts.
    ///
    /// C function: `rm_finite_xirr_u`.
    public static func xirrU(amounts: [Double], amountStdDevs: [Double], dayNumbers: [Int64], guess: Double) throws -> Measured {
        guard amountStdDevs.count == amounts.count else { throw FiniteMathError.length("amountStdDevs", expected: amounts.count, found: amountStdDevs.count, function: "xirrU") }
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xirrU") }
        var outValue: Double = 0
        var outStdDev: Double = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xirr_u(amounts, amountStdDevs, dayNumbers, amounts.count, guess, &outValue, &outStdDev, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xirrU")
        }
        return Measured(value: outValue, stdDev: outStdDev)
    }

    /// Tells you what money paid at given times is worth now, when the times are in years.
    ///
    /// C function: `rm_finite_npv_dated_f32`.
    @_disfavoredOverload
    public static func npvDated(rate: Float, amounts: [Float], times: [Float]) throws -> Float {
        guard times.count == amounts.count else { throw FiniteMathError.length("times", expected: amounts.count, found: times.count, function: "npvDated") }
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_npv_dated_f32(rate, amounts, times, amounts.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "npvDated")
        }
        return out
    }

    /// Tells you the yearly rate of return of money paid at given times in years.
    ///
    /// C function: `rm_finite_irr_dated_f32`.
    @_disfavoredOverload
    public static func irrDated(amounts: [Float], times: [Float]) throws -> Float {
        guard times.count == amounts.count else { throw FiniteMathError.length("times", expected: amounts.count, found: times.count, function: "irrDated") }
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_irr_dated_f32(amounts, times, amounts.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "irrDated")
        }
        return out
    }

    /// Tells you what money paid on given days is worth on the first day (the spreadsheet function XNPV).
    ///
    /// C function: `rm_finite_xnpv_f32`.
    @_disfavoredOverload
    public static func xnpv(rate: Float, amounts: [Float], dayNumbers: [Int64]) throws -> Float {
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xnpv") }
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xnpv_f32(rate, amounts, dayNumbers, amounts.count, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xnpv")
        }
        return out
    }

    /// Tells you the same as `xnpv`, with a year of another length.
    ///
    /// C function: `rm_finite_xnpv_with_f32`.
    @_disfavoredOverload
    public static func xnpvWith(rate: Float, amounts: [Float], dayNumbers: [Int64], yearDays: Float) throws -> Float {
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xnpvWith") }
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xnpv_with_f32(rate, amounts, dayNumbers, amounts.count, yearDays, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xnpvWith")
        }
        return out
    }

    /// Tells you the yearly rate of return of money paid on given days (the spreadsheet function XIRR).
    ///
    /// C function: `rm_finite_xirr_f32`.
    @_disfavoredOverload
    public static func xirr(amounts: [Float], dayNumbers: [Int64], guess: Float) throws -> Float {
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xirr") }
        var out: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xirr_f32(amounts, dayNumbers, amounts.count, guess, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xirr")
        }
        return out
    }

    /// Tells you `xnpv` with the uncertainty that comes from an uncertain rate and uncertain amounts.
    ///
    /// C function: `rm_finite_xnpv_u_f32`.
    @_disfavoredOverload
    public static func xnpvU(rate: Float, rateStdDev: Float, amounts: [Float], amountStdDevs: [Float], dayNumbers: [Int64]) throws -> MeasuredF32 {
        guard amountStdDevs.count == amounts.count else { throw FiniteMathError.length("amountStdDevs", expected: amounts.count, found: amountStdDevs.count, function: "xnpvU") }
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xnpvU") }
        var outValue: Float = 0
        var outStdDev: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xnpv_u_f32(rate, rateStdDev, amounts, amountStdDevs, dayNumbers, amounts.count, &outValue, &outStdDev, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xnpvU")
        }
        return MeasuredF32(value: outValue, stdDev: outStdDev)
    }

    /// Tells you `xirr` with the uncertainty that comes from uncertain amounts.
    ///
    /// C function: `rm_finite_xirr_u_f32`.
    @_disfavoredOverload
    public static func xirrU(amounts: [Float], amountStdDevs: [Float], dayNumbers: [Int64], guess: Float) throws -> MeasuredF32 {
        guard amountStdDevs.count == amounts.count else { throw FiniteMathError.length("amountStdDevs", expected: amounts.count, found: amountStdDevs.count, function: "xirrU") }
        guard dayNumbers.count == amounts.count else { throw FiniteMathError.length("dayNumbers", expected: amounts.count, found: dayNumbers.count, function: "xirrU") }
        var outValue: Float = 0
        var outStdDev: Float = 0
        var detail = rm_finite_error_detail()
        let status = rm_finite_xirr_u_f32(amounts, amountStdDevs, dayNumbers, amounts.count, guess, &outValue, &outStdDev, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "xirrU")
        }
        return MeasuredF32(value: outValue, stdDev: outStdDev)
    }

    /// Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
    ///
    /// C function: `rm_finite_schedule`.
    public static func schedule(rate: Double, nper: UInt32, principal: Double) throws -> [Period] {
        var out = [rm_finite_period](repeating: rm_finite_period(), count: Int(nper))
        var detail = rm_finite_error_detail()
        let status = rm_finite_schedule(rate, nper, principal, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "schedule")
        }
        return out.map { Period($0) }
    }

    /// Gives you a table of a loan: for each payment, how much is interest, how much reduces the loan, and what you still owe.
    ///
    /// C function: `rm_finite_schedule_f32`.
    @_disfavoredOverload
    public static func schedule(rate: Float, nper: UInt32, principal: Float) throws -> [PeriodF32] {
        var out = [rm_finite_period_f32](repeating: rm_finite_period_f32(), count: Int(nper))
        var detail = rm_finite_error_detail()
        let status = rm_finite_schedule_f32(rate, nper, principal, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "schedule")
        }
        return out.map { PeriodF32($0) }
    }
}
