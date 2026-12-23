using System;

namespace RiceMath.FiniteMath;

/// <summary>Finite mathematics: loans, savings, interest, depreciation, matrices and Markov chains.</summary>
public static partial class Calc
{
    /// <summary>The version of the C library.</summary>
    public static unsafe string Version => System.Runtime.InteropServices.Marshal.PtrToStringUTF8((IntPtr)Native.RmFiniteVersion()) ?? string.Empty;

    private static nuint Dim(string fn, string name, int value)
    {
        if (value < 0)
        {
            throw new FiniteMathException(fn, ErrorKind.InvalidInput, name, "must not be negative");
        }

        return (nuint)value;
    }

    private static void Check(string fn, string name, long expected, int found)
    {
        if (expected != found)
        {
            throw new FiniteMathException(fn, ErrorKind.LengthMismatch, name, "wrong array length", expected: (ulong)expected, found: (ulong)found);
        }
    }

    private static unsafe FiniteMathException Failure(string fn, int code, Detail* d)
    {
        return FiniteMathException.From(fn, code, d);
    }

    /// <summary>Calls rm_finite_fv.</summary>
    public static unsafe double Fv(double rate, double nper, double pmt, double pv, When when = When.End)
    {
        const string Fn = "Fv";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.Fv(rate, nper, pmt, pv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_fv_f32.</summary>
    public static unsafe float Fv(float rate, float nper, float pmt, float pv, When when = When.End)
    {
        const string Fn = "Fv";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.FvF32(rate, nper, pmt, pv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_pv.</summary>
    public static unsafe double Pv(double rate, double nper, double pmt, double fv, When when = When.End)
    {
        const string Fn = "Pv";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.Pv(rate, nper, pmt, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_pv_f32.</summary>
    public static unsafe float Pv(float rate, float nper, float pmt, float fv, When when = When.End)
    {
        const string Fn = "Pv";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.PvF32(rate, nper, pmt, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_pmt.</summary>
    public static unsafe double Pmt(double rate, double nper, double pv, double fv, When when = When.End)
    {
        const string Fn = "Pmt";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.Pmt(rate, nper, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_pmt_f32.</summary>
    public static unsafe float Pmt(float rate, float nper, float pv, float fv, When when = When.End)
    {
        const string Fn = "Pmt";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.PmtF32(rate, nper, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_nper.</summary>
    public static unsafe double Nper(double rate, double pmt, double pv, double fv, When when = When.End)
    {
        const string Fn = "Nper";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.Nper(rate, pmt, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_nper_f32.</summary>
    public static unsafe float Nper(float rate, float pmt, float pv, float fv, When when = When.End)
    {
        const string Fn = "Nper";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.NperF32(rate, pmt, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_rate.</summary>
    public static unsafe double Rate(double nper, double pmt, double pv, double fv, When when = When.End)
    {
        const string Fn = "Rate";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.Rate(nper, pmt, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_rate_f32.</summary>
    public static unsafe float Rate(float nper, float pmt, float pv, float fv, When when = When.End)
    {
        const string Fn = "Rate";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.RateF32(nper, pmt, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_ipmt.</summary>
    public static unsafe double Ipmt(double rate, uint per, double nper, double pv, double fv, When when = When.End)
    {
        const string Fn = "Ipmt";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.Ipmt(rate, per, nper, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_ipmt_f32.</summary>
    public static unsafe float Ipmt(float rate, uint per, float nper, float pv, float fv, When when = When.End)
    {
        const string Fn = "Ipmt";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.IpmtF32(rate, per, nper, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_ppmt.</summary>
    public static unsafe double Ppmt(double rate, uint per, double nper, double pv, double fv, When when = When.End)
    {
        const string Fn = "Ppmt";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.Ppmt(rate, per, nper, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_ppmt_f32.</summary>
    public static unsafe float Ppmt(float rate, uint per, float nper, float pv, float fv, When when = When.End)
    {
        const string Fn = "Ppmt";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.PpmtF32(rate, per, nper, pv, fv, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_simple_interest.</summary>
    public static unsafe double SimpleInterest(double principal, double rate, double time)
    {
        const string Fn = "SimpleInterest";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.SimpleInterest(principal, rate, time, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_simple_interest_f32.</summary>
    public static unsafe float SimpleInterest(float principal, float rate, float time)
    {
        const string Fn = "SimpleInterest";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.SimpleInterestF32(principal, rate, time, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_compound_amount.</summary>
    public static unsafe double CompoundAmount(double principal, double annualRate, uint periodsPerYear, double years)
    {
        const string Fn = "CompoundAmount";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.CompoundAmount(principal, annualRate, periodsPerYear, years, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_compound_amount_f32.</summary>
    public static unsafe float CompoundAmount(float principal, float annualRate, uint periodsPerYear, float years)
    {
        const string Fn = "CompoundAmount";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.CompoundAmountF32(principal, annualRate, periodsPerYear, years, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_continuous_amount.</summary>
    public static unsafe double ContinuousAmount(double principal, double annualRate, double years)
    {
        const string Fn = "ContinuousAmount";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.ContinuousAmount(principal, annualRate, years, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_continuous_amount_f32.</summary>
    public static unsafe float ContinuousAmount(float principal, float annualRate, float years)
    {
        const string Fn = "ContinuousAmount";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.ContinuousAmountF32(principal, annualRate, years, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_effective_rate.</summary>
    public static unsafe double EffectiveRate(double nominalRate, uint periodsPerYear)
    {
        const string Fn = "EffectiveRate";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.EffectiveRate(nominalRate, periodsPerYear, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_effective_rate_f32.</summary>
    public static unsafe float EffectiveRate(float nominalRate, uint periodsPerYear)
    {
        const string Fn = "EffectiveRate";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.EffectiveRateF32(nominalRate, periodsPerYear, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_nominal_rate.</summary>
    public static unsafe double NominalRate(double effectiveRate, uint periodsPerYear)
    {
        const string Fn = "NominalRate";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.NominalRate(effectiveRate, periodsPerYear, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_nominal_rate_f32.</summary>
    public static unsafe float NominalRate(float effectiveRate, uint periodsPerYear)
    {
        const string Fn = "NominalRate";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.NominalRateF32(effectiveRate, periodsPerYear, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_time_to_multiple.</summary>
    public static unsafe double TimeToMultiple(double rate, double multiple)
    {
        const string Fn = "TimeToMultiple";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.TimeToMultiple(rate, multiple, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_time_to_multiple_f32.</summary>
    public static unsafe float TimeToMultiple(float rate, float multiple)
    {
        const string Fn = "TimeToMultiple";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.TimeToMultipleF32(rate, multiple, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_annuity_pv.</summary>
    public static unsafe double AnnuityPv(double rate, double nper, double payment, When when = When.End)
    {
        const string Fn = "AnnuityPv";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.AnnuityPv(rate, nper, payment, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_annuity_pv_f32.</summary>
    public static unsafe float AnnuityPv(float rate, float nper, float payment, When when = When.End)
    {
        const string Fn = "AnnuityPv";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.AnnuityPvF32(rate, nper, payment, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_annuity_fv.</summary>
    public static unsafe double AnnuityFv(double rate, double nper, double payment, When when = When.End)
    {
        const string Fn = "AnnuityFv";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.AnnuityFv(rate, nper, payment, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_annuity_fv_f32.</summary>
    public static unsafe float AnnuityFv(float rate, float nper, float payment, When when = When.End)
    {
        const string Fn = "AnnuityFv";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.AnnuityFvF32(rate, nper, payment, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_growing_annuity_pv.</summary>
    public static unsafe double GrowingAnnuityPv(double rate, double growth, double nper, double payment)
    {
        const string Fn = "GrowingAnnuityPv";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.GrowingAnnuityPv(rate, growth, nper, payment, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_growing_annuity_pv_f32.</summary>
    public static unsafe float GrowingAnnuityPv(float rate, float growth, float nper, float payment)
    {
        const string Fn = "GrowingAnnuityPv";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.GrowingAnnuityPvF32(rate, growth, nper, payment, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_perpetuity.</summary>
    public static unsafe double Perpetuity(double rate, double payment, When when = When.End)
    {
        const string Fn = "Perpetuity";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.Perpetuity(rate, payment, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_perpetuity_f32.</summary>
    public static unsafe float Perpetuity(float rate, float payment, When when = When.End)
    {
        const string Fn = "Perpetuity";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.PerpetuityF32(rate, payment, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_growing_perpetuity.</summary>
    public static unsafe double GrowingPerpetuity(double rate, double growth, double payment)
    {
        const string Fn = "GrowingPerpetuity";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.GrowingPerpetuity(rate, growth, payment, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_growing_perpetuity_f32.</summary>
    public static unsafe float GrowingPerpetuity(float rate, float growth, float payment)
    {
        const string Fn = "GrowingPerpetuity";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.GrowingPerpetuityF32(rate, growth, payment, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_sinking_fund_payment.</summary>
    public static unsafe double SinkingFundPayment(double rate, double nper, double futureValue, When when = When.End)
    {
        const string Fn = "SinkingFundPayment";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.SinkingFundPayment(rate, nper, futureValue, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_sinking_fund_payment_f32.</summary>
    public static unsafe float SinkingFundPayment(float rate, float nper, float futureValue, When when = When.End)
    {
        const string Fn = "SinkingFundPayment";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.SinkingFundPaymentF32(rate, nper, futureValue, (int)when, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_straight_line.</summary>
    public static unsafe double StraightLine(double cost, double salvage, uint life)
    {
        const string Fn = "StraightLine";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.StraightLine(cost, salvage, life, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_straight_line_f32.</summary>
    public static unsafe float StraightLine(float cost, float salvage, uint life)
    {
        const string Fn = "StraightLine";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.StraightLineF32(cost, salvage, life, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_declining_balance.</summary>
    public static unsafe double DecliningBalance(double cost, double salvage, uint life, uint period)
    {
        const string Fn = "DecliningBalance";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.DecliningBalance(cost, salvage, life, period, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_declining_balance_f32.</summary>
    public static unsafe float DecliningBalance(float cost, float salvage, uint life, uint period)
    {
        const string Fn = "DecliningBalance";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.DecliningBalanceF32(cost, salvage, life, period, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_double_declining_balance.</summary>
    public static unsafe double DoubleDecliningBalance(double cost, double salvage, uint life, uint period)
    {
        const string Fn = "DoubleDecliningBalance";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.DoubleDecliningBalance(cost, salvage, life, period, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_double_declining_balance_f32.</summary>
    public static unsafe float DoubleDecliningBalance(float cost, float salvage, uint life, uint period)
    {
        const string Fn = "DoubleDecliningBalance";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.DoubleDecliningBalanceF32(cost, salvage, life, period, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_sum_of_years_digits.</summary>
    public static unsafe double SumOfYearsDigits(double cost, double salvage, uint life, uint period)
    {
        const string Fn = "SumOfYearsDigits";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.SumOfYearsDigits(cost, salvage, life, period, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_sum_of_years_digits_f32.</summary>
    public static unsafe float SumOfYearsDigits(float cost, float salvage, uint life, uint period)
    {
        const string Fn = "SumOfYearsDigits";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.SumOfYearsDigitsF32(cost, salvage, life, period, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_balance_after.</summary>
    public static unsafe double BalanceAfter(double rate, uint nper, double principal, uint k)
    {
        const string Fn = "BalanceAfter";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.BalanceAfter(rate, nper, principal, k, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_balance_after_f32.</summary>
    public static unsafe float BalanceAfter(float rate, uint nper, float principal, uint k)
    {
        const string Fn = "BalanceAfter";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.BalanceAfterF32(rate, nper, principal, k, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_total_interest.</summary>
    public static unsafe double TotalInterest(double rate, uint nper, double principal)
    {
        const string Fn = "TotalInterest";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.TotalInterest(rate, nper, principal, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_total_interest_f32.</summary>
    public static unsafe float TotalInterest(float rate, uint nper, float principal)
    {
        const string Fn = "TotalInterest";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.TotalInterestF32(rate, nper, principal, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_total_paid.</summary>
    public static unsafe double TotalPaid(double rate, uint nper, double principal)
    {
        const string Fn = "TotalPaid";
        double value = 0;
        Detail d = default;
        int code;
        code = Native.TotalPaid(rate, nper, principal, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_total_paid_f32.</summary>
    public static unsafe float TotalPaid(float rate, uint nper, float principal)
    {
        const string Fn = "TotalPaid";
        float value = 0;
        Detail d = default;
        int code;
        code = Native.TotalPaidF32(rate, nper, principal, &value, &d);
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_npv.</summary>
    public static unsafe double Npv(double rate, ReadOnlySpan<double> values)
    {
        const string Fn = "Npv";
        double value = 0;
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pvalues = values)
        {
            double* qpvalues = pvalues == null ? &dummy : pvalues;
            code = Native.Npv(rate, qpvalues, (nuint)values.Length, &value, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_npv_f32.</summary>
    public static unsafe float Npv(float rate, ReadOnlySpan<float> values)
    {
        const string Fn = "Npv";
        float value = 0;
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pvalues = values)
        {
            float* qpvalues = pvalues == null ? &dummy : pvalues;
            code = Native.NpvF32(rate, qpvalues, (nuint)values.Length, &value, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_irr.</summary>
    public static unsafe double Irr(ReadOnlySpan<double> values)
    {
        const string Fn = "Irr";
        double value = 0;
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pvalues = values)
        {
            double* qpvalues = pvalues == null ? &dummy : pvalues;
            code = Native.Irr(qpvalues, (nuint)values.Length, &value, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_irr_f32.</summary>
    public static unsafe float Irr(ReadOnlySpan<float> values)
    {
        const string Fn = "Irr";
        float value = 0;
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pvalues = values)
        {
            float* qpvalues = pvalues == null ? &dummy : pvalues;
            code = Native.IrrF32(qpvalues, (nuint)values.Length, &value, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_mirr.</summary>
    public static unsafe double Mirr(ReadOnlySpan<double> values, double financeRate, double reinvestRate)
    {
        const string Fn = "Mirr";
        double value = 0;
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pvalues = values)
        {
            double* qpvalues = pvalues == null ? &dummy : pvalues;
            code = Native.Mirr(qpvalues, (nuint)values.Length, financeRate, reinvestRate, &value, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_mirr_f32.</summary>
    public static unsafe float Mirr(ReadOnlySpan<float> values, float financeRate, float reinvestRate)
    {
        const string Fn = "Mirr";
        float value = 0;
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pvalues = values)
        {
            float* qpvalues = pvalues == null ? &dummy : pvalues;
            code = Native.MirrF32(qpvalues, (nuint)values.Length, financeRate, reinvestRate, &value, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_add.</summary>
    public static unsafe double[] Add(int rows, int cols, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        const string Fn = "Add";
        nuint urows = Dim(Fn, "rows", rows);
        nuint ucols = Dim(Fn, "cols", cols);
        Check(Fn, "a", (long)rows*(long)cols, a.Length);
        Check(Fn, "b", (long)rows*(long)cols, b.Length);
        long outLen = (long)rows*(long)cols;
        var result = new double[outLen];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pa = a)
        {
            double* qpa = pa == null ? &dummy : pa;
            fixed (double* pb = b)
            {
                double* qpb = pb == null ? &dummy : pb;
                fixed (double* pout = result)
                {
                    double* qpout = pout == null ? &dummy : pout;
                    code = Native.Add(urows, ucols, qpa, qpb, qpout, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_add_f32.</summary>
    public static unsafe float[] Add(int rows, int cols, ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        const string Fn = "Add";
        nuint urows = Dim(Fn, "rows", rows);
        nuint ucols = Dim(Fn, "cols", cols);
        Check(Fn, "a", (long)rows*(long)cols, a.Length);
        Check(Fn, "b", (long)rows*(long)cols, b.Length);
        long outLen = (long)rows*(long)cols;
        var result = new float[outLen];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pa = a)
        {
            float* qpa = pa == null ? &dummy : pa;
            fixed (float* pb = b)
            {
                float* qpb = pb == null ? &dummy : pb;
                fixed (float* pout = result)
                {
                    float* qpout = pout == null ? &dummy : pout;
                    code = Native.AddF32(urows, ucols, qpa, qpb, qpout, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_multiply.</summary>
    public static unsafe double[] Multiply(int m, int k, int p, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        const string Fn = "Multiply";
        nuint um = Dim(Fn, "m", m);
        nuint uk = Dim(Fn, "k", k);
        nuint up = Dim(Fn, "p", p);
        Check(Fn, "a", (long)m*(long)k, a.Length);
        Check(Fn, "b", (long)k*(long)p, b.Length);
        long outLen = (long)m*(long)p;
        var result = new double[outLen];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pa = a)
        {
            double* qpa = pa == null ? &dummy : pa;
            fixed (double* pb = b)
            {
                double* qpb = pb == null ? &dummy : pb;
                fixed (double* pout = result)
                {
                    double* qpout = pout == null ? &dummy : pout;
                    code = Native.Multiply(um, uk, up, qpa, qpb, qpout, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_multiply_f32.</summary>
    public static unsafe float[] Multiply(int m, int k, int p, ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        const string Fn = "Multiply";
        nuint um = Dim(Fn, "m", m);
        nuint uk = Dim(Fn, "k", k);
        nuint up = Dim(Fn, "p", p);
        Check(Fn, "a", (long)m*(long)k, a.Length);
        Check(Fn, "b", (long)k*(long)p, b.Length);
        long outLen = (long)m*(long)p;
        var result = new float[outLen];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pa = a)
        {
            float* qpa = pa == null ? &dummy : pa;
            fixed (float* pb = b)
            {
                float* qpb = pb == null ? &dummy : pb;
                fixed (float* pout = result)
                {
                    float* qpout = pout == null ? &dummy : pout;
                    code = Native.MultiplyF32(um, uk, up, qpa, qpb, qpout, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_power.</summary>
    public static unsafe double[] Power(int n, ReadOnlySpan<double> a, uint e)
    {
        const string Fn = "Power";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "a", (long)n*(long)n, a.Length);
        long outLen = (long)n*(long)n;
        var result = new double[outLen];
        var work = new double[2*(long)n*(long)n];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pa = a)
        {
            double* qpa = pa == null ? &dummy : pa;
            fixed (double* pout = result)
            {
                double* qpout = pout == null ? &dummy : pout;
                fixed (double* pwork = work)
                {
                    double* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.Power(un, qpa, e, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_power_f32.</summary>
    public static unsafe float[] Power(int n, ReadOnlySpan<float> a, uint e)
    {
        const string Fn = "Power";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "a", (long)n*(long)n, a.Length);
        long outLen = (long)n*(long)n;
        var result = new float[outLen];
        var work = new float[2*(long)n*(long)n];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pa = a)
        {
            float* qpa = pa == null ? &dummy : pa;
            fixed (float* pout = result)
            {
                float* qpout = pout == null ? &dummy : pout;
                fixed (float* pwork = work)
                {
                    float* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.PowerF32(un, qpa, e, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_determinant.</summary>
    public static unsafe double Determinant(int n, ReadOnlySpan<double> a)
    {
        const string Fn = "Determinant";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "a", (long)n*(long)n, a.Length);
        var work = new double[(long)n*(long)n];
        double value = 0;
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pa = a)
        {
            double* qpa = pa == null ? &dummy : pa;
            fixed (double* pwork = work)
            {
                double* qpwork = pwork == null ? &dummy : pwork;
                code = Native.Determinant(un, qpa, qpwork, &value, &d);
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_determinant_f32.</summary>
    public static unsafe float Determinant(int n, ReadOnlySpan<float> a)
    {
        const string Fn = "Determinant";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "a", (long)n*(long)n, a.Length);
        var work = new float[(long)n*(long)n];
        float value = 0;
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pa = a)
        {
            float* qpa = pa == null ? &dummy : pa;
            fixed (float* pwork = work)
            {
                float* qpwork = pwork == null ? &dummy : pwork;
                code = Native.DeterminantF32(un, qpa, qpwork, &value, &d);
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return value;
    }

    /// <summary>Calls rm_finite_solve.</summary>
    public static unsafe double[] Solve(int n, ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        const string Fn = "Solve";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "a", (long)n*(long)n, a.Length);
        Check(Fn, "b", (long)n, b.Length);
        long outLen = (long)n;
        var result = new double[outLen];
        var work = new double[(long)n*(long)n];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pa = a)
        {
            double* qpa = pa == null ? &dummy : pa;
            fixed (double* pb = b)
            {
                double* qpb = pb == null ? &dummy : pb;
                fixed (double* pout = result)
                {
                    double* qpout = pout == null ? &dummy : pout;
                    fixed (double* pwork = work)
                    {
                        double* qpwork = pwork == null ? &dummy : pwork;
                        code = Native.Solve(un, qpa, qpb, qpout, qpwork, &d);
                    }
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_solve_f32.</summary>
    public static unsafe float[] Solve(int n, ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        const string Fn = "Solve";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "a", (long)n*(long)n, a.Length);
        Check(Fn, "b", (long)n, b.Length);
        long outLen = (long)n;
        var result = new float[outLen];
        var work = new float[(long)n*(long)n];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pa = a)
        {
            float* qpa = pa == null ? &dummy : pa;
            fixed (float* pb = b)
            {
                float* qpb = pb == null ? &dummy : pb;
                fixed (float* pout = result)
                {
                    float* qpout = pout == null ? &dummy : pout;
                    fixed (float* pwork = work)
                    {
                        float* qpwork = pwork == null ? &dummy : pwork;
                        code = Native.SolveF32(un, qpa, qpb, qpout, qpwork, &d);
                    }
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_inverse.</summary>
    public static unsafe double[] Inverse(int n, ReadOnlySpan<double> a)
    {
        const string Fn = "Inverse";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "a", (long)n*(long)n, a.Length);
        long outLen = (long)n*(long)n;
        var result = new double[outLen];
        var work = new double[(long)n*(long)n];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pa = a)
        {
            double* qpa = pa == null ? &dummy : pa;
            fixed (double* pout = result)
            {
                double* qpout = pout == null ? &dummy : pout;
                fixed (double* pwork = work)
                {
                    double* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.Inverse(un, qpa, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_inverse_f32.</summary>
    public static unsafe float[] Inverse(int n, ReadOnlySpan<float> a)
    {
        const string Fn = "Inverse";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "a", (long)n*(long)n, a.Length);
        long outLen = (long)n*(long)n;
        var result = new float[outLen];
        var work = new float[(long)n*(long)n];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pa = a)
        {
            float* qpa = pa == null ? &dummy : pa;
            fixed (float* pout = result)
            {
                float* qpout = pout == null ? &dummy : pout;
                fixed (float* pwork = work)
                {
                    float* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.InverseF32(un, qpa, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_is_row_stochastic.</summary>
    public static unsafe bool IsRowStochastic(int n, ReadOnlySpan<double> p, double tol)
    {
        const string Fn = "IsRowStochastic";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "p", (long)n*(long)n, p.Length);
        int flag = 0;
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pp = p)
        {
            double* qpp = pp == null ? &dummy : pp;
            code = Native.IsRowStochastic(un, qpp, tol, &flag, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return flag != 0;
    }

    /// <summary>Calls rm_finite_is_row_stochastic_f32.</summary>
    public static unsafe bool IsRowStochastic(int n, ReadOnlySpan<float> p, float tol)
    {
        const string Fn = "IsRowStochastic";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "p", (long)n*(long)n, p.Length);
        int flag = 0;
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pp = p)
        {
            float* qpp = pp == null ? &dummy : pp;
            code = Native.IsRowStochasticF32(un, qpp, tol, &flag, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return flag != 0;
    }

    /// <summary>Calls rm_finite_distribution_after.</summary>
    public static unsafe double[] DistributionAfter(int n, ReadOnlySpan<double> p, ReadOnlySpan<double> start, uint steps)
    {
        const string Fn = "DistributionAfter";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "p", (long)n*(long)n, p.Length);
        Check(Fn, "start", (long)n, start.Length);
        long outLen = (long)n;
        var result = new double[outLen];
        var work = new double[(long)n];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pp = p)
        {
            double* qpp = pp == null ? &dummy : pp;
            fixed (double* pstart = start)
            {
                double* qpstart = pstart == null ? &dummy : pstart;
                fixed (double* pout = result)
                {
                    double* qpout = pout == null ? &dummy : pout;
                    fixed (double* pwork = work)
                    {
                        double* qpwork = pwork == null ? &dummy : pwork;
                        code = Native.DistributionAfter(un, qpp, qpstart, steps, qpout, qpwork, &d);
                    }
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_distribution_after_f32.</summary>
    public static unsafe float[] DistributionAfter(int n, ReadOnlySpan<float> p, ReadOnlySpan<float> start, uint steps)
    {
        const string Fn = "DistributionAfter";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "p", (long)n*(long)n, p.Length);
        Check(Fn, "start", (long)n, start.Length);
        long outLen = (long)n;
        var result = new float[outLen];
        var work = new float[(long)n];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pp = p)
        {
            float* qpp = pp == null ? &dummy : pp;
            fixed (float* pstart = start)
            {
                float* qpstart = pstart == null ? &dummy : pstart;
                fixed (float* pout = result)
                {
                    float* qpout = pout == null ? &dummy : pout;
                    fixed (float* pwork = work)
                    {
                        float* qpwork = pwork == null ? &dummy : pwork;
                        code = Native.DistributionAfterF32(un, qpp, qpstart, steps, qpout, qpwork, &d);
                    }
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_stationary_distribution.</summary>
    public static unsafe double[] StationaryDistribution(int n, ReadOnlySpan<double> p)
    {
        const string Fn = "StationaryDistribution";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "p", (long)n*(long)n, p.Length);
        long outLen = (long)n;
        var result = new double[outLen];
        var work = new double[2*(long)n*(long)n+(long)n];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pp = p)
        {
            double* qpp = pp == null ? &dummy : pp;
            fixed (double* pout = result)
            {
                double* qpout = pout == null ? &dummy : pout;
                fixed (double* pwork = work)
                {
                    double* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.StationaryDistribution(un, qpp, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_stationary_distribution_f32.</summary>
    public static unsafe float[] StationaryDistribution(int n, ReadOnlySpan<float> p)
    {
        const string Fn = "StationaryDistribution";
        nuint un = Dim(Fn, "n", n);
        Check(Fn, "p", (long)n*(long)n, p.Length);
        long outLen = (long)n;
        var result = new float[outLen];
        var work = new float[2*(long)n*(long)n+(long)n];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pp = p)
        {
            float* qpp = pp == null ? &dummy : pp;
            fixed (float* pout = result)
            {
                float* qpout = pout == null ? &dummy : pout;
                fixed (float* pwork = work)
                {
                    float* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.StationaryDistributionF32(un, qpp, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_fundamental_matrix.</summary>
    public static unsafe double[] FundamentalMatrix(int t, ReadOnlySpan<double> q)
    {
        const string Fn = "FundamentalMatrix";
        nuint ut = Dim(Fn, "t", t);
        Check(Fn, "q", (long)t*(long)t, q.Length);
        long outLen = (long)t*(long)t;
        var result = new double[outLen];
        var work = new double[2*(long)t*(long)t];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pq = q)
        {
            double* qpq = pq == null ? &dummy : pq;
            fixed (double* pout = result)
            {
                double* qpout = pout == null ? &dummy : pout;
                fixed (double* pwork = work)
                {
                    double* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.FundamentalMatrix(ut, qpq, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_fundamental_matrix_f32.</summary>
    public static unsafe float[] FundamentalMatrix(int t, ReadOnlySpan<float> q)
    {
        const string Fn = "FundamentalMatrix";
        nuint ut = Dim(Fn, "t", t);
        Check(Fn, "q", (long)t*(long)t, q.Length);
        long outLen = (long)t*(long)t;
        var result = new float[outLen];
        var work = new float[2*(long)t*(long)t];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pq = q)
        {
            float* qpq = pq == null ? &dummy : pq;
            fixed (float* pout = result)
            {
                float* qpout = pout == null ? &dummy : pout;
                fixed (float* pwork = work)
                {
                    float* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.FundamentalMatrixF32(ut, qpq, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_expected_steps.</summary>
    public static unsafe double[] ExpectedSteps(int t, ReadOnlySpan<double> q)
    {
        const string Fn = "ExpectedSteps";
        nuint ut = Dim(Fn, "t", t);
        Check(Fn, "q", (long)t*(long)t, q.Length);
        long outLen = (long)t;
        var result = new double[outLen];
        var work = new double[2*(long)t*(long)t+(long)t];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pq = q)
        {
            double* qpq = pq == null ? &dummy : pq;
            fixed (double* pout = result)
            {
                double* qpout = pout == null ? &dummy : pout;
                fixed (double* pwork = work)
                {
                    double* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.ExpectedSteps(ut, qpq, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_expected_steps_f32.</summary>
    public static unsafe float[] ExpectedSteps(int t, ReadOnlySpan<float> q)
    {
        const string Fn = "ExpectedSteps";
        nuint ut = Dim(Fn, "t", t);
        Check(Fn, "q", (long)t*(long)t, q.Length);
        long outLen = (long)t;
        var result = new float[outLen];
        var work = new float[2*(long)t*(long)t+(long)t];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pq = q)
        {
            float* qpq = pq == null ? &dummy : pq;
            fixed (float* pout = result)
            {
                float* qpout = pout == null ? &dummy : pout;
                fixed (float* pwork = work)
                {
                    float* qpwork = pwork == null ? &dummy : pwork;
                    code = Native.ExpectedStepsF32(ut, qpq, qpout, qpwork, &d);
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_absorption_probabilities.</summary>
    public static unsafe double[] AbsorptionProbabilities(int t, int a, ReadOnlySpan<double> q, ReadOnlySpan<double> r)
    {
        const string Fn = "AbsorptionProbabilities";
        nuint ut = Dim(Fn, "t", t);
        nuint ua = Dim(Fn, "a", a);
        Check(Fn, "q", (long)t*(long)t, q.Length);
        Check(Fn, "r", (long)t*(long)a, r.Length);
        long outLen = (long)t*(long)a;
        var result = new double[outLen];
        var work = new double[3*(long)t*(long)t];
        double dummy = 0;
        Detail d = default;
        int code;
        fixed (double* pq = q)
        {
            double* qpq = pq == null ? &dummy : pq;
            fixed (double* pr = r)
            {
                double* qpr = pr == null ? &dummy : pr;
                fixed (double* pout = result)
                {
                    double* qpout = pout == null ? &dummy : pout;
                    fixed (double* pwork = work)
                    {
                        double* qpwork = pwork == null ? &dummy : pwork;
                        code = Native.AbsorptionProbabilities(ut, ua, qpq, qpr, qpout, qpwork, &d);
                    }
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_absorption_probabilities_f32.</summary>
    public static unsafe float[] AbsorptionProbabilities(int t, int a, ReadOnlySpan<float> q, ReadOnlySpan<float> r)
    {
        const string Fn = "AbsorptionProbabilities";
        nuint ut = Dim(Fn, "t", t);
        nuint ua = Dim(Fn, "a", a);
        Check(Fn, "q", (long)t*(long)t, q.Length);
        Check(Fn, "r", (long)t*(long)a, r.Length);
        long outLen = (long)t*(long)a;
        var result = new float[outLen];
        var work = new float[3*(long)t*(long)t];
        float dummy = 0;
        Detail d = default;
        int code;
        fixed (float* pq = q)
        {
            float* qpq = pq == null ? &dummy : pq;
            fixed (float* pr = r)
            {
                float* qpr = pr == null ? &dummy : pr;
                fixed (float* pout = result)
                {
                    float* qpout = pout == null ? &dummy : pout;
                    fixed (float* pwork = work)
                    {
                        float* qpwork = pwork == null ? &dummy : pwork;
                        code = Native.AbsorptionProbabilitiesF32(ut, ua, qpq, qpr, qpout, qpwork, &d);
                    }
                }
            }
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        return result;
    }

    /// <summary>Calls rm_finite_schedule.</summary>
    public static unsafe Period[] Schedule(double rate, uint nper, double principal)
    {
        const string Fn = "Schedule";
        long outLen = nper;
        var raw = new NativePeriod[Math.Max(outLen, 1)];
        Detail d = default;
        int code;
        fixed (NativePeriod* praw = raw)
        {
            code = Native.Schedule(rate, nper, principal, praw, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        var list = new Period[outLen];
        for (int i = 0; i < list.Length; i++)
        {
            list[i] = new Period(raw[i].Number, raw[i].Payment, raw[i].Interest, raw[i].Principal, raw[i].Balance);
        }

        return list;
    }

    /// <summary>Calls rm_finite_schedule_f32.</summary>
    public static unsafe PeriodF32[] Schedule(float rate, uint nper, float principal)
    {
        const string Fn = "Schedule";
        long outLen = nper;
        var raw = new NativePeriodF32[Math.Max(outLen, 1)];
        Detail d = default;
        int code;
        fixed (NativePeriodF32* praw = raw)
        {
            code = Native.ScheduleF32(rate, nper, principal, praw, &d);
        }
        if (code != 0)
        {
            throw Failure(Fn, code, &d);
        }

        var list = new PeriodF32[outLen];
        for (int i = 0; i < list.Length; i++)
        {
            list[i] = new PeriodF32(raw[i].Number, raw[i].Payment, raw[i].Interest, raw[i].Principal, raw[i].Balance);
        }

        return list;
    }
}
