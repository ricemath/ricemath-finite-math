// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Calls with a std dev.

import CRiceMathFiniteMath

extension FiniteMath {
    /// Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
    ///
    /// C function: `rm_finite_simple_interest_propagate`.
    public static func simpleInterestPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "simpleInterestPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "simpleInterestPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_simple_interest_propagate(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "simpleInterestPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
    ///
    /// C function: `rm_finite_simple_interest_propagate_f32`.
    public static func simpleInterestPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "simpleInterestPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "simpleInterestPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_simple_interest_propagate_f32(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "simpleInterestPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much money you have after interest is added to the amount again and again.
    ///
    /// C function: `rm_finite_compound_amount_propagate`.
    public static func compoundAmountPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, periodsPerYear: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "compoundAmountPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "compoundAmountPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_compound_amount_propagate(values, stdDevs, corr, periodsPerYear, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "compoundAmountPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much money you have after interest is added to the amount again and again.
    ///
    /// C function: `rm_finite_compound_amount_propagate_f32`.
    public static func compoundAmountPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, periodsPerYear: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "compoundAmountPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "compoundAmountPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_compound_amount_propagate_f32(values, stdDevs, corr, periodsPerYear, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "compoundAmountPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much money you have when interest is added at every moment.
    ///
    /// C function: `rm_finite_continuous_amount_propagate`.
    public static func continuousAmountPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "continuousAmountPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "continuousAmountPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_continuous_amount_propagate(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "continuousAmountPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much money you have when interest is added at every moment.
    ///
    /// C function: `rm_finite_continuous_amount_propagate_f32`.
    public static func continuousAmountPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "continuousAmountPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "continuousAmountPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_continuous_amount_propagate_f32(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "continuousAmountPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the real yearly rate that you get when interest is added several times a year.
    ///
    /// C function: `rm_finite_effective_rate_propagate`.
    public static func effectiveRatePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, periodsPerYear: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "effectiveRatePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "effectiveRatePropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_effective_rate_propagate(values, stdDevs, corr, periodsPerYear, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "effectiveRatePropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the real yearly rate that you get when interest is added several times a year.
    ///
    /// C function: `rm_finite_effective_rate_propagate_f32`.
    public static func effectiveRatePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, periodsPerYear: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "effectiveRatePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "effectiveRatePropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_effective_rate_propagate_f32(values, stdDevs, corr, periodsPerYear, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "effectiveRatePropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
    ///
    /// C function: `rm_finite_nominal_rate_propagate`.
    public static func nominalRatePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, periodsPerYear: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "nominalRatePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "nominalRatePropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_nominal_rate_propagate(values, stdDevs, corr, periodsPerYear, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nominalRatePropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
    ///
    /// C function: `rm_finite_nominal_rate_propagate_f32`.
    public static func nominalRatePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, periodsPerYear: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "nominalRatePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "nominalRatePropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_nominal_rate_propagate_f32(values, stdDevs, corr, periodsPerYear, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nominalRatePropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how long it takes for money to double, triple or grow by any other factor.
    ///
    /// C function: `rm_finite_time_to_multiple_propagate`.
    public static func timeToMultiplePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "timeToMultiplePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "timeToMultiplePropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_time_to_multiple_propagate(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "timeToMultiplePropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how long it takes for money to double, triple or grow by any other factor.
    ///
    /// C function: `rm_finite_time_to_multiple_propagate_f32`.
    public static func timeToMultiplePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "timeToMultiplePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "timeToMultiplePropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_time_to_multiple_propagate_f32(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "timeToMultiplePropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
    ///
    /// C function: `rm_finite_fv_propagate`.
    public static func fvPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "fvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "fvPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_fv_propagate(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "fvPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
    ///
    /// C function: `rm_finite_fv_propagate_f32`.
    public static func fvPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "fvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "fvPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_fv_propagate_f32(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "fvPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
    ///
    /// C function: `rm_finite_pv_propagate`.
    public static func pvPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "pvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "pvPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_pv_propagate(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pvPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
    ///
    /// C function: `rm_finite_pv_propagate_f32`.
    public static func pvPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "pvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "pvPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_pv_propagate_f32(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pvPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
    ///
    /// C function: `rm_finite_pmt_propagate`.
    public static func pmtPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "pmtPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "pmtPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_pmt_propagate(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pmtPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
    ///
    /// C function: `rm_finite_pmt_propagate_f32`.
    public static func pmtPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "pmtPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "pmtPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_pmt_propagate_f32(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pmtPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
    ///
    /// C function: `rm_finite_nper_propagate`.
    public static func nperPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "nperPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "nperPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_nper_propagate(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nperPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
    ///
    /// C function: `rm_finite_nper_propagate_f32`.
    public static func nperPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "nperPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "nperPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_nper_propagate_f32(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nperPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
    ///
    /// C function: `rm_finite_rate_propagate`.
    public static func ratePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "ratePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "ratePropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_rate_propagate(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ratePropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
    ///
    /// C function: `rm_finite_rate_propagate_f32`.
    public static func ratePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "ratePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "ratePropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_rate_propagate_f32(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ratePropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
    ///
    /// C function: `rm_finite_ipmt_propagate`.
    public static func ipmtPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, per: UInt32, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "ipmtPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "ipmtPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_ipmt_propagate(values, stdDevs, corr, per, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ipmtPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
    ///
    /// C function: `rm_finite_ipmt_propagate_f32`.
    public static func ipmtPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, per: UInt32, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "ipmtPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "ipmtPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_ipmt_propagate_f32(values, stdDevs, corr, per, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ipmtPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
    ///
    /// C function: `rm_finite_ppmt_propagate`.
    public static func ppmtPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, per: UInt32, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "ppmtPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "ppmtPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_ppmt_propagate(values, stdDevs, corr, per, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ppmtPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
    ///
    /// C function: `rm_finite_ppmt_propagate_f32`.
    public static func ppmtPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, per: UInt32, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "ppmtPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "ppmtPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_ppmt_propagate_f32(values, stdDevs, corr, per, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ppmtPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a series of equal payments is worth today.
    ///
    /// C function: `rm_finite_annuity_pv_propagate`.
    public static func annuityPvPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "annuityPvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "annuityPvPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_annuity_pv_propagate(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityPvPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a series of equal payments is worth today.
    ///
    /// C function: `rm_finite_annuity_pv_propagate_f32`.
    public static func annuityPvPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "annuityPvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "annuityPvPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_annuity_pv_propagate_f32(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityPvPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much a series of equal payments grows to by the end.
    ///
    /// C function: `rm_finite_annuity_fv_propagate`.
    public static func annuityFvPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "annuityFvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "annuityFvPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_annuity_fv_propagate(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityFvPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much a series of equal payments grows to by the end.
    ///
    /// C function: `rm_finite_annuity_fv_propagate_f32`.
    public static func annuityFvPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "annuityFvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "annuityFvPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_annuity_fv_propagate_f32(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityFvPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a series of payments is worth today when each payment is larger than the one before.
    ///
    /// C function: `rm_finite_growing_annuity_pv_propagate`.
    public static func growingAnnuityPvPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "growingAnnuityPvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "growingAnnuityPvPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_growing_annuity_pv_propagate(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingAnnuityPvPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a series of payments is worth today when each payment is larger than the one before.
    ///
    /// C function: `rm_finite_growing_annuity_pv_propagate_f32`.
    public static func growingAnnuityPvPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "growingAnnuityPvPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "growingAnnuityPvPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_growing_annuity_pv_propagate_f32(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingAnnuityPvPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
    ///
    /// C function: `rm_finite_perpetuity_propagate`.
    public static func perpetuityPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "perpetuityPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "perpetuityPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_perpetuity_propagate(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "perpetuityPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
    ///
    /// C function: `rm_finite_perpetuity_propagate_f32`.
    public static func perpetuityPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "perpetuityPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "perpetuityPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_perpetuity_propagate_f32(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "perpetuityPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a never-ending payment that grows each period is worth today.
    ///
    /// C function: `rm_finite_growing_perpetuity_propagate`.
    public static func growingPerpetuityPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "growingPerpetuityPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "growingPerpetuityPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_growing_perpetuity_propagate(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingPerpetuityPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you what a never-ending payment that grows each period is worth today.
    ///
    /// C function: `rm_finite_growing_perpetuity_propagate_f32`.
    public static func growingPerpetuityPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "growingPerpetuityPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "growingPerpetuityPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_growing_perpetuity_propagate_f32(values, stdDevs, corr, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingPerpetuityPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much to save in each period to reach a target amount.
    ///
    /// C function: `rm_finite_sinking_fund_payment_propagate`.
    public static func sinkingFundPaymentPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, when: When = .end) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "sinkingFundPaymentPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "sinkingFundPaymentPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_sinking_fund_payment_propagate(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sinkingFundPaymentPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much to save in each period to reach a target amount.
    ///
    /// C function: `rm_finite_sinking_fund_payment_propagate_f32`.
    public static func sinkingFundPaymentPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, when: When = .end) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "sinkingFundPaymentPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "sinkingFundPaymentPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_sinking_fund_payment_propagate_f32(values, stdDevs, corr, when.rawValue, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sinkingFundPaymentPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the loss of value of an asset in each period when it loses the same amount every period.
    ///
    /// C function: `rm_finite_straight_line_propagate`.
    public static func straightLinePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, life: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "straightLinePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "straightLinePropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_straight_line_propagate(values, stdDevs, corr, life, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "straightLinePropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the loss of value of an asset in each period when it loses the same amount every period.
    ///
    /// C function: `rm_finite_straight_line_propagate_f32`.
    public static func straightLinePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, life: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "straightLinePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "straightLinePropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_straight_line_propagate_f32(values, stdDevs, corr, life, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "straightLinePropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
    ///
    /// C function: `rm_finite_declining_balance_propagate`.
    public static func decliningBalancePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, life: UInt32, period: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "decliningBalancePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "decliningBalancePropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_declining_balance_propagate(values, stdDevs, corr, life, period, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "decliningBalancePropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
    ///
    /// C function: `rm_finite_declining_balance_propagate_f32`.
    public static func decliningBalancePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, life: UInt32, period: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "decliningBalancePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "decliningBalancePropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_declining_balance_propagate_f32(values, stdDevs, corr, life, period, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "decliningBalancePropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
    ///
    /// C function: `rm_finite_double_declining_balance_propagate`.
    public static func doubleDecliningBalancePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, life: UInt32, period: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "doubleDecliningBalancePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "doubleDecliningBalancePropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_double_declining_balance_propagate(values, stdDevs, corr, life, period, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "doubleDecliningBalancePropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
    ///
    /// C function: `rm_finite_double_declining_balance_propagate_f32`.
    public static func doubleDecliningBalancePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, life: UInt32, period: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "doubleDecliningBalancePropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "doubleDecliningBalancePropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_double_declining_balance_propagate_f32(values, stdDevs, corr, life, period, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "doubleDecliningBalancePropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the loss of value of an asset in one period when it loses more in the early years.
    ///
    /// C function: `rm_finite_sum_of_years_digits_propagate`.
    public static func sumOfYearsDigitsPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, life: UInt32, period: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "sumOfYearsDigitsPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "sumOfYearsDigitsPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_sum_of_years_digits_propagate(values, stdDevs, corr, life, period, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sumOfYearsDigitsPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the loss of value of an asset in one period when it loses more in the early years.
    ///
    /// C function: `rm_finite_sum_of_years_digits_propagate_f32`.
    public static func sumOfYearsDigitsPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, life: UInt32, period: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "sumOfYearsDigitsPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "sumOfYearsDigitsPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_sum_of_years_digits_propagate_f32(values, stdDevs, corr, life, period, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sumOfYearsDigitsPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much you still owe on a loan after some payments.
    ///
    /// C function: `rm_finite_balance_after_propagate`.
    public static func balanceAfterPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, nper: UInt32, k: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "balanceAfterPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "balanceAfterPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_balance_after_propagate(values, stdDevs, corr, nper, k, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "balanceAfterPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much you still owe on a loan after some payments.
    ///
    /// C function: `rm_finite_balance_after_propagate_f32`.
    public static func balanceAfterPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, nper: UInt32, k: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "balanceAfterPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "balanceAfterPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_balance_after_propagate_f32(values, stdDevs, corr, nper, k, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "balanceAfterPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much interest you pay over the whole life of a loan.
    ///
    /// C function: `rm_finite_total_interest_propagate`.
    public static func totalInterestPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, nper: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "totalInterestPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "totalInterestPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_total_interest_propagate(values, stdDevs, corr, nper, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalInterestPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much interest you pay over the whole life of a loan.
    ///
    /// C function: `rm_finite_total_interest_propagate_f32`.
    public static func totalInterestPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, nper: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "totalInterestPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "totalInterestPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_total_interest_propagate_f32(values, stdDevs, corr, nper, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalInterestPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the total of all payments of a loan.
    ///
    /// C function: `rm_finite_total_paid_propagate`.
    public static func totalPaidPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, nper: UInt32) throws -> Propagated {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "totalPaidPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "totalPaidPropagate") }
        var v: Double = 0
        var s: Double = 0
        var note: Int32 = 0
        var grad = [Double](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_total_paid_propagate(values, stdDevs, corr, nper, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalPaidPropagate")
        }
        return Propagated(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you the total of all payments of a loan.
    ///
    /// C function: `rm_finite_total_paid_propagate_f32`.
    public static func totalPaidPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, nper: UInt32) throws -> PropagatedF32 {
        guard stdDevs.count == values.count else { throw FiniteMathError.length("stdDevs", expected: values.count, found: stdDevs.count, function: "totalPaidPropagate") }
        if let corr, corr.count != values.count * values.count { throw FiniteMathError.length("corr", expected: values.count * values.count, found: corr.count, function: "totalPaidPropagate") }
        var v: Float = 0
        var s: Float = 0
        var note: Int32 = 0
        var grad = [Float](repeating: 0, count: values.count)
        var detail = rm_finite_error_detail()
        let status = rm_finite_total_paid_propagate_f32(values, stdDevs, corr, nper, &v, &s, &note, &grad, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalPaidPropagate")
        }
        return PropagatedF32(value: v, stdDev: s, note: note, gradient: grad)
    }

    /// Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
    ///
    /// C function: `rm_finite_math_fv_u`.
    public static func fv(rate: Measured, nper: Measured, pmt: Measured, pv: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_fv_u(rate.c, nper.c, pmt.c, pv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "fv")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much money you will have at the end, when you save a fixed amount each period. It also works for a loan that you pay back.
    ///
    /// C function: `rm_finite_math_fv_f32_u`.
    public static func fv(rate: MeasuredF32, nper: MeasuredF32, pmt: MeasuredF32, pv: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_fv_f32_u(rate.c, nper.c, pmt.c, pv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "fv")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
    ///
    /// C function: `rm_finite_math_pv_u`.
    public static func pv(rate: Measured, nper: Measured, pmt: Measured, fv: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_pv_u(rate.c, nper.c, pmt.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pv")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a series of future payments is worth today. Use it to ask how much you can borrow for a given payment.
    ///
    /// C function: `rm_finite_math_pv_f32_u`.
    public static func pv(rate: MeasuredF32, nper: MeasuredF32, pmt: MeasuredF32, fv: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_pv_f32_u(rate.c, nper.c, pmt.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pv")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
    ///
    /// C function: `rm_finite_math_pmt_u`.
    public static func pmt(rate: Measured, nper: Measured, pv: Measured, fv: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_pmt_u(rate.c, nper.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pmt")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the payment to make in each period to pay off a loan, or to reach a savings goal.
    ///
    /// C function: `rm_finite_math_pmt_f32_u`.
    public static func pmt(rate: MeasuredF32, nper: MeasuredF32, pv: MeasuredF32, fv: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_pmt_f32_u(rate.c, nper.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "pmt")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
    ///
    /// C function: `rm_finite_math_nper_u`.
    public static func nper(rate: Measured, pmt: Measured, pv: Measured, fv: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_nper_u(rate.c, pmt.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nper")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how many periods it takes to pay off a loan, or to reach a savings goal, with a given payment.
    ///
    /// C function: `rm_finite_math_nper_f32_u`.
    public static func nper(rate: MeasuredF32, pmt: MeasuredF32, pv: MeasuredF32, fv: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_nper_f32_u(rate.c, pmt.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nper")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
    ///
    /// C function: `rm_finite_math_rate_u`.
    public static func rate(nper: Measured, pmt: Measured, pv: Measured, fv: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_rate_u(nper.c, pmt.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "rate")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the interest rate that a loan or a savings plan has, when you know the payments and the amounts.
    ///
    /// C function: `rm_finite_math_rate_f32_u`.
    public static func rate(nper: MeasuredF32, pmt: MeasuredF32, pv: MeasuredF32, fv: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_rate_f32_u(nper.c, pmt.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "rate")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
    ///
    /// C function: `rm_finite_math_ipmt_u`.
    public static func ipmt(rate: Measured, per: UInt32, nper: Measured, pv: Measured, fv: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_ipmt_u(rate.c, per, nper.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ipmt")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much of one payment is interest. Use it to see what a loan costs you in a given month.
    ///
    /// C function: `rm_finite_math_ipmt_f32_u`.
    public static func ipmt(rate: MeasuredF32, per: UInt32, nper: MeasuredF32, pv: MeasuredF32, fv: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_ipmt_f32_u(rate.c, per, nper.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ipmt")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
    ///
    /// C function: `rm_finite_math_ppmt_u`.
    public static func ppmt(rate: Measured, per: UInt32, nper: Measured, pv: Measured, fv: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_ppmt_u(rate.c, per, nper.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ppmt")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much of one payment reduces the loan. Use it to see how fast you pay off the loan.
    ///
    /// C function: `rm_finite_math_ppmt_f32_u`.
    public static func ppmt(rate: MeasuredF32, per: UInt32, nper: MeasuredF32, pv: MeasuredF32, fv: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_ppmt_f32_u(rate.c, per, nper.c, pv.c, fv.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "ppmt")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
    ///
    /// C function: `rm_finite_math_simple_interest_u`.
    public static func simpleInterest(principal: Measured, rate: Measured, time: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_simple_interest_u(principal.c, rate.c, time.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "simpleInterest")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much interest you earn when the interest is not added to the amount. Use it for short loans.
    ///
    /// C function: `rm_finite_math_simple_interest_f32_u`.
    public static func simpleInterest(principal: MeasuredF32, rate: MeasuredF32, time: MeasuredF32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_simple_interest_f32_u(principal.c, rate.c, time.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "simpleInterest")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much money you have after interest is added to the amount again and again.
    ///
    /// C function: `rm_finite_math_compound_amount_u`.
    public static func compoundAmount(principal: Measured, annualRate: Measured, periodsPerYear: UInt32, years: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_compound_amount_u(principal.c, annualRate.c, periodsPerYear, years.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "compoundAmount")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much money you have after interest is added to the amount again and again.
    ///
    /// C function: `rm_finite_math_compound_amount_f32_u`.
    public static func compoundAmount(principal: MeasuredF32, annualRate: MeasuredF32, periodsPerYear: UInt32, years: MeasuredF32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_compound_amount_f32_u(principal.c, annualRate.c, periodsPerYear, years.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "compoundAmount")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much money you have when interest is added at every moment.
    ///
    /// C function: `rm_finite_math_continuous_amount_u`.
    public static func continuousAmount(principal: Measured, annualRate: Measured, years: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_continuous_amount_u(principal.c, annualRate.c, years.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "continuousAmount")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much money you have when interest is added at every moment.
    ///
    /// C function: `rm_finite_math_continuous_amount_f32_u`.
    public static func continuousAmount(principal: MeasuredF32, annualRate: MeasuredF32, years: MeasuredF32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_continuous_amount_f32_u(principal.c, annualRate.c, years.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "continuousAmount")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the real yearly rate that you get when interest is added several times a year.
    ///
    /// C function: `rm_finite_math_effective_rate_u`.
    public static func effectiveRate(nominalRate: Measured, periodsPerYear: UInt32) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_effective_rate_u(nominalRate.c, periodsPerYear, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "effectiveRate")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the real yearly rate that you get when interest is added several times a year.
    ///
    /// C function: `rm_finite_math_effective_rate_f32_u`.
    public static func effectiveRate(nominalRate: MeasuredF32, periodsPerYear: UInt32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_effective_rate_f32_u(nominalRate.c, periodsPerYear, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "effectiveRate")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
    ///
    /// C function: `rm_finite_math_nominal_rate_u`.
    public static func nominalRate(effectiveRate: Measured, periodsPerYear: UInt32) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_nominal_rate_u(effectiveRate.c, periodsPerYear, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nominalRate")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the quoted yearly rate that gives a known real yearly rate. It is the reverse of `effective_rate`.
    ///
    /// C function: `rm_finite_math_nominal_rate_f32_u`.
    public static func nominalRate(effectiveRate: MeasuredF32, periodsPerYear: UInt32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_nominal_rate_f32_u(effectiveRate.c, periodsPerYear, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "nominalRate")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how long it takes for money to double, triple or grow by any other factor.
    ///
    /// C function: `rm_finite_math_time_to_multiple_u`.
    public static func timeToMultiple(rate: Measured, multiple: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_time_to_multiple_u(rate.c, multiple.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "timeToMultiple")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how long it takes for money to double, triple or grow by any other factor.
    ///
    /// C function: `rm_finite_math_time_to_multiple_f32_u`.
    public static func timeToMultiple(rate: MeasuredF32, multiple: MeasuredF32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_time_to_multiple_f32_u(rate.c, multiple.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "timeToMultiple")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a series of equal payments is worth today.
    ///
    /// C function: `rm_finite_math_annuity_pv_u`.
    public static func annuityPv(rate: Measured, nper: Measured, payment: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_annuity_pv_u(rate.c, nper.c, payment.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityPv")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a series of equal payments is worth today.
    ///
    /// C function: `rm_finite_math_annuity_pv_f32_u`.
    public static func annuityPv(rate: MeasuredF32, nper: MeasuredF32, payment: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_annuity_pv_f32_u(rate.c, nper.c, payment.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityPv")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much a series of equal payments grows to by the end.
    ///
    /// C function: `rm_finite_math_annuity_fv_u`.
    public static func annuityFv(rate: Measured, nper: Measured, payment: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_annuity_fv_u(rate.c, nper.c, payment.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityFv")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much a series of equal payments grows to by the end.
    ///
    /// C function: `rm_finite_math_annuity_fv_f32_u`.
    public static func annuityFv(rate: MeasuredF32, nper: MeasuredF32, payment: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_annuity_fv_f32_u(rate.c, nper.c, payment.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "annuityFv")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a series of payments is worth today when each payment is larger than the one before.
    ///
    /// C function: `rm_finite_math_growing_annuity_pv_u`.
    public static func growingAnnuityPv(rate: Measured, growth: Measured, nper: Measured, payment: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_growing_annuity_pv_u(rate.c, growth.c, nper.c, payment.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingAnnuityPv")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a series of payments is worth today when each payment is larger than the one before.
    ///
    /// C function: `rm_finite_math_growing_annuity_pv_f32_u`.
    public static func growingAnnuityPv(rate: MeasuredF32, growth: MeasuredF32, nper: MeasuredF32, payment: MeasuredF32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_growing_annuity_pv_f32_u(rate.c, growth.c, nper.c, payment.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingAnnuityPv")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
    ///
    /// C function: `rm_finite_math_perpetuity_u`.
    public static func perpetuity(rate: Measured, payment: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_perpetuity_u(rate.c, payment.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "perpetuity")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a payment that never ends is worth today. Use it for a fixed income that lasts for ever.
    ///
    /// C function: `rm_finite_math_perpetuity_f32_u`.
    public static func perpetuity(rate: MeasuredF32, payment: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_perpetuity_f32_u(rate.c, payment.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "perpetuity")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a never-ending payment that grows each period is worth today.
    ///
    /// C function: `rm_finite_math_growing_perpetuity_u`.
    public static func growingPerpetuity(rate: Measured, growth: Measured, payment: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_growing_perpetuity_u(rate.c, growth.c, payment.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingPerpetuity")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you what a never-ending payment that grows each period is worth today.
    ///
    /// C function: `rm_finite_math_growing_perpetuity_f32_u`.
    public static func growingPerpetuity(rate: MeasuredF32, growth: MeasuredF32, payment: MeasuredF32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_growing_perpetuity_f32_u(rate.c, growth.c, payment.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "growingPerpetuity")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much to save in each period to reach a target amount.
    ///
    /// C function: `rm_finite_math_sinking_fund_payment_u`.
    public static func sinkingFundPayment(rate: Measured, nper: Measured, futureValue: Measured, when: When = .end) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_sinking_fund_payment_u(rate.c, nper.c, futureValue.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sinkingFundPayment")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much to save in each period to reach a target amount.
    ///
    /// C function: `rm_finite_math_sinking_fund_payment_f32_u`.
    public static func sinkingFundPayment(rate: MeasuredF32, nper: MeasuredF32, futureValue: MeasuredF32, when: When = .end) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_sinking_fund_payment_f32_u(rate.c, nper.c, futureValue.c, when.rawValue, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sinkingFundPayment")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the loss of value of an asset in each period when it loses the same amount every period.
    ///
    /// C function: `rm_finite_math_straight_line_u`.
    public static func straightLine(cost: Measured, salvage: Measured, life: UInt32) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_straight_line_u(cost.c, salvage.c, life, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "straightLine")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the loss of value of an asset in each period when it loses the same amount every period.
    ///
    /// C function: `rm_finite_math_straight_line_f32_u`.
    public static func straightLine(cost: MeasuredF32, salvage: MeasuredF32, life: UInt32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_straight_line_f32_u(cost.c, salvage.c, life, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "straightLine")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
    ///
    /// C function: `rm_finite_math_declining_balance_u`.
    public static func decliningBalance(cost: Measured, salvage: Measured, life: UInt32, period: UInt32) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_declining_balance_u(cost.c, salvage.c, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "decliningBalance")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the loss of value of an asset in one period when it loses a fixed share of its value each period.
    ///
    /// C function: `rm_finite_math_declining_balance_f32_u`.
    public static func decliningBalance(cost: MeasuredF32, salvage: MeasuredF32, life: UInt32, period: UInt32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_declining_balance_f32_u(cost.c, salvage.c, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "decliningBalance")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
    ///
    /// C function: `rm_finite_math_double_declining_balance_u`.
    public static func doubleDecliningBalance(cost: Measured, salvage: Measured, life: UInt32, period: UInt32) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_double_declining_balance_u(cost.c, salvage.c, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "doubleDecliningBalance")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the loss of value of an asset in one period when it loses value twice as fast as in a straight line.
    ///
    /// C function: `rm_finite_math_double_declining_balance_f32_u`.
    public static func doubleDecliningBalance(cost: MeasuredF32, salvage: MeasuredF32, life: UInt32, period: UInt32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_double_declining_balance_f32_u(cost.c, salvage.c, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "doubleDecliningBalance")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the loss of value of an asset in one period when it loses more in the early years.
    ///
    /// C function: `rm_finite_math_sum_of_years_digits_u`.
    public static func sumOfYearsDigits(cost: Measured, salvage: Measured, life: UInt32, period: UInt32) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_sum_of_years_digits_u(cost.c, salvage.c, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sumOfYearsDigits")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the loss of value of an asset in one period when it loses more in the early years.
    ///
    /// C function: `rm_finite_math_sum_of_years_digits_f32_u`.
    public static func sumOfYearsDigits(cost: MeasuredF32, salvage: MeasuredF32, life: UInt32, period: UInt32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_sum_of_years_digits_f32_u(cost.c, salvage.c, life, period, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "sumOfYearsDigits")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much you still owe on a loan after some payments.
    ///
    /// C function: `rm_finite_math_balance_after_u`.
    public static func balanceAfter(rate: Measured, nper: UInt32, principal: Measured, k: UInt32) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_balance_after_u(rate.c, nper, principal.c, k, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "balanceAfter")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much you still owe on a loan after some payments.
    ///
    /// C function: `rm_finite_math_balance_after_f32_u`.
    public static func balanceAfter(rate: MeasuredF32, nper: UInt32, principal: MeasuredF32, k: UInt32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_balance_after_f32_u(rate.c, nper, principal.c, k, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "balanceAfter")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much interest you pay over the whole life of a loan.
    ///
    /// C function: `rm_finite_math_total_interest_u`.
    public static func totalInterest(rate: Measured, nper: UInt32, principal: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_total_interest_u(rate.c, nper, principal.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalInterest")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you how much interest you pay over the whole life of a loan.
    ///
    /// C function: `rm_finite_math_total_interest_f32_u`.
    public static func totalInterest(rate: MeasuredF32, nper: UInt32, principal: MeasuredF32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_total_interest_f32_u(rate.c, nper, principal.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalInterest")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the total of all payments of a loan.
    ///
    /// C function: `rm_finite_math_total_paid_u`.
    public static func totalPaid(rate: Measured, nper: UInt32, principal: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_total_paid_u(rate.c, nper, principal.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalPaid")
        }
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Tells you the total of all payments of a loan.
    ///
    /// C function: `rm_finite_math_total_paid_f32_u`.
    public static func totalPaid(rate: MeasuredF32, nper: UInt32, principal: MeasuredF32) throws -> MeasuredResultF32 {
        var out = rm_measured_out_f32()
        var detail = rm_finite_error_detail()
        let status = rm_finite_math_total_paid_f32_u(rate.c, nper, principal.c, &out, &detail)
        if status != 0 {
            throw FiniteMathError(status: status, detail: detail, function: "totalPaid")
        }
        return MeasuredResultF32(value: out.value, stdDev: out.std_dev, note: out.note)
    }
}
